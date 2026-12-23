//! Mutasi personel: pindah satker dalam Polda atau keluar Polda.
//!
//! Mutasi yang dibuat untuk hari ini (atau tanggal yang sudah tiba) langsung
//! diterapkan dalam satu transaksi. Mutasi bertanggal mendatang disimpan
//! berstatus `terjadwal` lalu diterapkan otomatis oleh penjadwal latar belakang
//! ketika tanggalnya tiba. Bila validasi gagal saat penerapan, seluruh batch
//! dibatalkan dan ditandai `gagal` beserta alasannya.

use std::collections::HashSet;
use std::time::Duration;

use chrono::NaiveDate;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::domain::enums::{JenisAkun, JenisMutasi, StatusMutasi};
use crate::error::{AppError, AppResult};
use crate::repo::mutasi::{self, MutasiItemBaru, MutasiItemRow, MutasiRow, PersonelMutasiState};
use crate::repo::notifikasi;
use crate::service::{akses, waktu};
use crate::state::AppState;

const INTERVAL_DETIK: u64 = 60;
const TUNDA_AWAL_DETIK: u64 = 5;
const MAKS_PERSONEL_PER_BATCH: usize = 500;

#[derive(Debug, Clone)]
pub struct BarisMutasiInput {
    pub personel_id: Uuid,
    pub jenis: JenisMutasi,
    pub satker_tujuan_id: Option<Uuid>,
    pub instansi_tujuan: Option<String>,
    pub unit_tujuan: Option<String>,
    pub jabatan_tujuan: Option<String>,
    pub atasan_tujuan_id: Option<Uuid>,
}

#[derive(Debug, Clone)]
pub struct BuatMutasiInput {
    pub nomor_sk: Option<String>,
    pub tanggal_sk: Option<NaiveDate>,
    pub tanggal_mutasi: NaiveDate,
    pub keterangan: Option<String>,
    pub personel: Vec<BarisMutasiInput>,
}

#[derive(Debug)]
struct HeaderBersih {
    nomor_sk: Option<String>,
    tanggal_sk: Option<NaiveDate>,
    tanggal_mutasi: NaiveDate,
    keterangan: Option<String>,
}

fn bersihkan(nilai: Option<String>) -> Option<String> {
    nilai
        .map(|teks| teks.trim().to_string())
        .filter(|teks| !teks.is_empty())
}

fn normalisasi(input: BuatMutasiInput) -> AppResult<(HeaderBersih, Vec<BarisMutasiInput>)> {
    if input.personel.is_empty() {
        return Err(AppError::Unprocessable(
            "Pilih minimal satu personel untuk dimutasi".into(),
        ));
    }
    if input.personel.len() > MAKS_PERSONEL_PER_BATCH {
        return Err(AppError::Unprocessable(format!(
            "Maksimal {MAKS_PERSONEL_PER_BATCH} personel dalam satu mutasi"
        )));
    }

    let header = HeaderBersih {
        nomor_sk: bersihkan(input.nomor_sk),
        tanggal_sk: input.tanggal_sk,
        tanggal_mutasi: input.tanggal_mutasi,
        keterangan: bersihkan(input.keterangan),
    };

    let mut dilihat = HashSet::with_capacity(input.personel.len());
    let mut baris = Vec::with_capacity(input.personel.len());
    for item in input.personel {
        if !dilihat.insert(item.personel_id) {
            return Err(AppError::Unprocessable(
                "Personel yang sama dipilih lebih dari sekali dalam satu mutasi".into(),
            ));
        }

        let unit_tujuan = bersihkan(item.unit_tujuan);
        let jabatan_tujuan = bersihkan(item.jabatan_tujuan);
        let (satker_tujuan_id, instansi_tujuan, atasan_tujuan_id) = match item.jenis {
            JenisMutasi::DalamPolda => {
                let target = item.satker_tujuan_id.ok_or_else(|| {
                    AppError::Unprocessable(
                        "Satker tujuan wajib dipilih untuk mutasi dalam Polda".into(),
                    )
                })?;
                (Some(target), None, item.atasan_tujuan_id)
            }
            JenisMutasi::KeluarPolda => {
                let instansi = bersihkan(item.instansi_tujuan).ok_or_else(|| {
                    AppError::Unprocessable(
                        "Instansi tujuan wajib diisi untuk mutasi keluar Polda".into(),
                    )
                })?;
                (None, Some(instansi), None)
            }
        };

        baris.push(BarisMutasiInput {
            personel_id: item.personel_id,
            jenis: item.jenis,
            satker_tujuan_id,
            instansi_tujuan,
            unit_tujuan,
            jabatan_tujuan,
            atasan_tujuan_id,
        });
    }

    Ok((header, baris))
}

fn pastikan_bisa_dipindah(p: &PersonelMutasiState) -> AppResult<()> {
    if p.deleted_at.is_some() {
        return Err(AppError::Unprocessable(format!(
            "Personel {} sudah dihapus",
            p.nama
        )));
    }
    if p.jenis_akun != JenisAkun::Personel {
        return Err(AppError::Unprocessable(format!(
            "{} bukan akun personel",
            p.nama
        )));
    }
    if !p.is_active {
        return Err(AppError::Unprocessable(format!(
            "Personel {} sudah nonaktif",
            p.nama
        )));
    }
    Ok(())
}

async fn pastikan_atasan_tujuan(
    conn: &mut PgConnection,
    atasan_id: Uuid,
    satker_tujuan_id: Uuid,
    personel_id: Uuid,
) -> AppResult<()> {
    if atasan_id == personel_id {
        return Err(AppError::Unprocessable(
            "Personel tidak boleh menjadi atasan dirinya sendiri".into(),
        ));
    }
    let atasan = mutasi::personel_state(conn, atasan_id)
        .await?
        .ok_or_else(|| AppError::Unprocessable("Atasan tujuan tidak ditemukan".into()))?;
    if atasan.deleted_at.is_some() || !atasan.is_active || atasan.jenis_akun != JenisAkun::Personel
    {
        return Err(AppError::Unprocessable("Atasan tujuan tidak aktif".into()));
    }
    if atasan.satker_id != satker_tujuan_id {
        return Err(AppError::Unprocessable(
            "Atasan tujuan harus berada di satker tujuan".into(),
        ));
    }
    let peran = mutasi::roles_personel(conn, atasan_id).await?;
    if !akses::boleh_jadi_atasan(&peran) {
        return Err(AppError::Unprocessable(
            "Atasan tujuan harus memiliki peran atasan atau pimpinan".into(),
        ));
    }
    Ok(())
}

// ------------------------------------------------------------------- buat

pub async fn buat_mutasi(
    state: &AppState,
    user: &AuthUser,
    input: BuatMutasiInput,
) -> AppResult<Uuid> {
    let hari_ini = waktu::hari_ini_wita();
    if input.tanggal_mutasi < hari_ini {
        return Err(AppError::Unprocessable(
            "Tanggal mutasi tidak boleh sebelum hari ini".into(),
        ));
    }
    let (header, baris) = normalisasi(input)?;

    let id = Uuid::now_v7();
    let mut tx = state.pool.begin().await?;

    mutasi::insert_header(
        &mut tx,
        id,
        header.nomor_sk.as_deref(),
        header.tanggal_sk,
        header.tanggal_mutasi,
        header.keterangan.as_deref(),
        user.id(),
    )
    .await?;

    for row in &baris {
        let p = mutasi::personel_state(&mut tx, row.personel_id)
            .await?
            .ok_or_else(|| {
                AppError::Unprocessable(format!("Personel tidak ditemukan ({})", row.personel_id))
            })?;
        pastikan_bisa_dipindah(&p)?;
        if !user.satker_akses().contains(&p.satker_id) {
            return Err(AppError::Forbidden(format!(
                "Personel {} berada di luar cakupan admin",
                p.nama
            )));
        }
        if mutasi::ada_terjadwal_untuk_personel(&mut tx, row.personel_id).await? {
            return Err(AppError::Unprocessable(format!(
                "Personel {} masih memiliki mutasi terjadwal lain",
                p.nama
            )));
        }

        match row.jenis {
            JenisMutasi::DalamPolda => {
                let target_id = row.satker_tujuan_id.ok_or_else(|| {
                    AppError::Unprocessable(format!(
                        "Satker tujuan wajib dipilih untuk personel {}",
                        p.nama
                    ))
                })?;
                if target_id == p.satker_id {
                    return Err(AppError::Unprocessable(format!(
                        "Satker tujuan personel {} sama dengan satker asal",
                        p.nama
                    )));
                }
                let target = mutasi::satker_state(&mut tx, target_id)
                    .await?
                    .ok_or_else(|| {
                        AppError::Unprocessable("Satker tujuan tidak ditemukan".into())
                    })?;
                if target.deleted_at.is_some() || !target.is_active {
                    return Err(AppError::Unprocessable("Satker tujuan tidak aktif".into()));
                }
                if !user.satker_akses().contains(&target_id) {
                    return Err(AppError::Forbidden(
                        "Satker tujuan berada di luar cakupan admin".into(),
                    ));
                }
                if let Some(atasan_id) = row.atasan_tujuan_id {
                    pastikan_atasan_tujuan(&mut tx, atasan_id, target_id, row.personel_id).await?;
                }
            }
            JenisMutasi::KeluarPolda => {
                if row
                    .instansi_tujuan
                    .as_deref()
                    .map(str::trim)
                    .unwrap_or("")
                    .is_empty()
                {
                    return Err(AppError::Unprocessable(format!(
                        "Instansi tujuan wajib diisi untuk personel {}",
                        p.nama
                    )));
                }
            }
        }

        let (unit_tujuan, jabatan_tujuan, atasan_tujuan_id) = match row.jenis {
            JenisMutasi::DalamPolda => (
                row.unit_tujuan.as_deref(),
                row.jabatan_tujuan.as_deref(),
                row.atasan_tujuan_id,
            ),
            JenisMutasi::KeluarPolda => (None, None, None),
        };

        mutasi::insert_item(
            &mut tx,
            &MutasiItemBaru {
                id: Uuid::now_v7(),
                mutasi_id: id,
                personel_id: row.personel_id,
                jenis: row.jenis,
                satker_asal_id: Some(p.satker_id),
                unit_asal: p.unit.as_deref(),
                jabatan_asal: Some(p.jabatan.as_str()),
                atasan_asal_id: p.atasan_id,
                satker_tujuan_id: row.satker_tujuan_id,
                instansi_tujuan: row.instansi_tujuan.as_deref(),
                unit_tujuan,
                jabatan_tujuan,
                atasan_tujuan_id,
            },
        )
        .await?;
    }

    if header.tanggal_mutasi <= hari_ini {
        let tersimpan = mutasi::lock_header_tx(&mut tx, id)
            .await?
            .ok_or_else(|| AppError::Internal("mutasi baru tidak ditemukan".into()))?;
        let items = mutasi::items_tx(&mut tx, id).await?;
        terapkan_tx(&mut tx, &tersimpan, &items).await?;
        mutasi::tandai_diterapkan(&mut tx, id).await?;
    }

    tx.commit().await?;
    Ok(id)
}

pub async fn batalkan(state: &AppState, id: Uuid) -> AppResult<()> {
    mutasi::batalkan(&state.pool, id).await
}

// ----------------------------------------------------------------- terapkan

async fn terapkan_tx(
    conn: &mut PgConnection,
    header: &MutasiRow,
    items: &[MutasiItemRow],
) -> AppResult<()> {
    if items.is_empty() {
        return Err(AppError::Unprocessable(
            "Mutasi tidak memiliki daftar personel".into(),
        ));
    }

    let mut antrean_notifikasi: Vec<(Uuid, &'static str, &'static str, String)> = Vec::new();

    for item in items {
        let p = mutasi::personel_state(conn, item.personel_id)
            .await?
            .ok_or_else(|| {
                AppError::Unprocessable(format!("Personel {} tidak ditemukan", item.personel_nama))
            })?;
        pastikan_bisa_dipindah(&p)?;

        if Some(p.satker_id) != item.satker_asal_id {
            return Err(AppError::Unprocessable(format!(
                "Satker asal {} sudah berubah sejak mutasi dibuat; batalkan dan buat ulang mutasi",
                p.nama
            )));
        }
        if mutasi::ada_terjadwal_lebih_awal(
            conn,
            item.personel_id,
            header.id,
            header.tanggal_mutasi,
            header.dibuat_at,
        )
        .await?
        {
            return Err(AppError::Unprocessable(format!(
                "Personel {} masih memiliki mutasi terjadwal lain yang lebih awal",
                p.nama
            )));
        }

        match item.jenis {
            JenisMutasi::DalamPolda => {
                let target_id = item.satker_tujuan_id.ok_or_else(|| {
                    AppError::Unprocessable(format!(
                        "Satker tujuan personel {} tidak ditemukan",
                        p.nama
                    ))
                })?;
                if target_id == p.satker_id {
                    return Err(AppError::Unprocessable(format!(
                        "Satker tujuan personel {} sama dengan satker asal",
                        p.nama
                    )));
                }
                let target = mutasi::satker_state(conn, target_id)
                    .await?
                    .ok_or_else(|| {
                        AppError::Unprocessable("Satker tujuan tidak ditemukan".into())
                    })?;
                if target.deleted_at.is_some() || !target.is_active {
                    return Err(AppError::Unprocessable(format!(
                        "Satker tujuan {} tidak aktif",
                        target.nama
                    )));
                }
                if let Some(atasan_id) = item.atasan_tujuan_id {
                    pastikan_atasan_tujuan(conn, atasan_id, target_id, item.personel_id).await?;
                }

                mutasi::pindahkan_personel(
                    conn,
                    item.personel_id,
                    target_id,
                    p.satker_id,
                    item.unit_tujuan.as_deref(),
                    item.jabatan_tujuan.as_deref(),
                    item.atasan_tujuan_id,
                )
                .await?;
                mutasi::lepas_bawahan_di_satker(conn, item.personel_id, p.satker_id).await?;
                mutasi::hapus_penempatan_ph(conn, item.personel_id).await?;
                mutasi::hapus_jadwal_ph_mulai(conn, item.personel_id, header.tanggal_mutasi)
                    .await?;
                mutasi::hapus_role_scope(conn, item.personel_id, p.satker_id).await?;

                let mut body = format!(
                    "Anda dimutasi dari {} ke {} per {}.",
                    p.satker_nama,
                    target.nama,
                    header.tanggal_mutasi.format("%d-%m-%Y")
                );
                if let Some(nomor_sk) = &header.nomor_sk {
                    body.push_str(&format!(" Nomor SK: {nomor_sk}."));
                }
                antrean_notifikasi.push((item.personel_id, "mutasi", "Mutasi Personel", body));
            }
            JenisMutasi::KeluarPolda => {
                let instansi = item
                    .instansi_tujuan
                    .as_deref()
                    .map(str::trim)
                    .filter(|teks| !teks.is_empty())
                    .ok_or_else(|| {
                        AppError::Unprocessable(format!(
                            "Instansi tujuan personel {} kosong",
                            p.nama
                        ))
                    })?;

                mutasi::nonaktifkan_personel(conn, item.personel_id).await?;
                mutasi::lepas_bawahan_semua(conn, item.personel_id).await?;
                mutasi::cabut_refresh_token(conn, item.personel_id).await?;
                mutasi::hapus_penempatan_ph(conn, item.personel_id).await?;
                mutasi::hapus_jadwal_ph_mulai(conn, item.personel_id, header.tanggal_mutasi)
                    .await?;
                mutasi::hapus_semua_role(conn, item.personel_id).await?;

                let mut body = format!(
                    "Anda dinyatakan mutasi keluar Polda ke {} per {}.",
                    instansi,
                    header.tanggal_mutasi.format("%d-%m-%Y")
                );
                if let Some(nomor_sk) = &header.nomor_sk {
                    body.push_str(&format!(" Nomor SK: {nomor_sk}."));
                }
                antrean_notifikasi.push((
                    item.personel_id,
                    "mutasi_keluar",
                    "Mutasi Keluar Polda",
                    body,
                ));
            }
        }
    }

    for (personel_id, tipe, judul, body) in antrean_notifikasi {
        notifikasi::kirim_tx(
            conn,
            personel_id,
            tipe,
            judul,
            &body,
            Some("mutasi"),
            Some(header.id),
        )
        .await?;
    }

    Ok(())
}

fn boleh_ditandai_gagal(err: &AppError) -> bool {
    matches!(
        err,
        AppError::Unprocessable(_)
            | AppError::NotFound(_)
            | AppError::Conflict(_)
            | AppError::Forbidden(_)
    )
}

async fn terapkan_satu(state: &AppState, id: Uuid) -> AppResult<bool> {
    let mut tx = state.pool.begin().await?;
    let Some(header) = mutasi::lock_header_tx(&mut tx, id).await? else {
        tx.rollback().await?;
        return Ok(false);
    };
    if header.status != StatusMutasi::Terjadwal {
        tx.rollback().await?;
        return Ok(false);
    }

    let items = mutasi::items_tx(&mut tx, id).await?;
    match terapkan_tx(&mut tx, &header, &items).await {
        Ok(()) => {
            mutasi::tandai_diterapkan(&mut tx, id).await?;
            tx.commit().await?;
            Ok(true)
        }
        Err(err) if boleh_ditandai_gagal(&err) => {
            let alasan = err.to_string();
            tx.rollback().await?;
            mutasi::tandai_gagal(&state.pool, id, &alasan).await?;
            tracing::warn!(mutasi_id = %id, alasan = %alasan, "mutasi terjadwal ditandai gagal");
            Ok(false)
        }
        Err(err) => {
            tx.rollback().await?;
            Err(err)
        }
    }
}

/// Terapkan semua mutasi `terjadwal` yang tanggalnya sudah tiba. Mengembalikan
/// jumlah batch yang berhasil diterapkan.
pub async fn terapkan_terjadwal(state: &AppState) -> AppResult<usize> {
    let kandidat = mutasi::kandidat_terjadwal(&state.pool, waktu::hari_ini_wita()).await?;
    let mut berhasil = 0usize;
    for id in kandidat {
        match terapkan_satu(state, id).await {
            Ok(true) => {
                berhasil += 1;
                tracing::info!(mutasi_id = %id, "mutasi terjadwal diterapkan");
            }
            Ok(false) => {}
            Err(err) => {
                tracing::warn!(mutasi_id = %id, error = %err, "mutasi terjadwal gagal diproses");
            }
        }
    }
    Ok(berhasil)
}

/// Penjadwal latar belakang: tick pertama beberapa detik setelah server
/// menyala, selanjutnya tiap `INTERVAL_DETIK`.
pub fn mulai_scheduler(state: AppState) {
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(TUNDA_AWAL_DETIK)).await;
        let mut ticker = tokio::time::interval(Duration::from_secs(INTERVAL_DETIK));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            match terapkan_terjadwal(&state).await {
                Ok(jumlah) if jumlah > 0 => {
                    tracing::info!(jumlah, "penjadwal mutasi selesai");
                }
                Ok(_) => {}
                Err(err) => {
                    tracing::warn!(error = %err, "penjadwal mutasi gagal dijalankan");
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn baris(jenis: JenisMutasi, personel_id: Uuid) -> BarisMutasiInput {
        BarisMutasiInput {
            personel_id,
            jenis,
            satker_tujuan_id: None,
            instansi_tujuan: None,
            unit_tujuan: None,
            jabatan_tujuan: None,
            atasan_tujuan_id: None,
        }
    }

    fn input(personel: Vec<BarisMutasiInput>) -> BuatMutasiInput {
        BuatMutasiInput {
            nomor_sk: Some("  SK/1/2026 ".into()),
            tanggal_sk: None,
            tanggal_mutasi: NaiveDate::from_ymd_opt(2026, 12, 23).expect("tanggal valid"),
            keterangan: Some("   ".into()),
            personel,
        }
    }

    #[test]
    fn normalisasi_mewajibkan_minimal_satu_personel() {
        let err = normalisasi(input(Vec::new())).expect_err("harus ditolak");
        assert!(err.to_string().contains("minimal satu personel"));
    }

    #[test]
    fn normalisasi_menolak_personel_ganda() {
        let id = Uuid::now_v7();
        let mut pertama = baris(JenisMutasi::KeluarPolda, id);
        pertama.instansi_tujuan = Some("Polda Jawa Timur".into());
        let mut kedua = baris(JenisMutasi::KeluarPolda, id);
        kedua.instansi_tujuan = Some("Polda Jawa Tengah".into());
        let err = normalisasi(input(vec![pertama, kedua])).expect_err("duplikat harus ditolak");
        assert!(err.to_string().contains("lebih dari sekali"));
    }

    #[test]
    fn dalam_polda_wajib_satker_tujuan() {
        let err = normalisasi(input(vec![baris(JenisMutasi::DalamPolda, Uuid::now_v7())]))
            .expect_err("tanpa satker tujuan harus ditolak");
        assert!(err.to_string().contains("Satker tujuan wajib dipilih"));
    }

    #[test]
    fn keluar_polda_wajib_instansi_dan_mengosongkan_tujuan_satker() {
        let id = Uuid::now_v7();
        let err = normalisasi(input(vec![baris(JenisMutasi::KeluarPolda, id)]))
            .expect_err("tanpa instansi harus ditolak");
        assert!(err.to_string().contains("Instansi tujuan wajib diisi"));

        let mut row = baris(JenisMutasi::KeluarPolda, id);
        row.instansi_tujuan = Some("  Polda Jawa Timur ".into());
        row.satker_tujuan_id = Some(Uuid::now_v7());
        row.atasan_tujuan_id = Some(Uuid::now_v7());
        let (header, baris_bersih) = normalisasi(input(vec![row])).expect("valid");
        assert_eq!(header.nomor_sk.as_deref(), Some("SK/1/2026"));
        assert_eq!(header.keterangan, None);
        assert_eq!(baris_bersih.len(), 1);
        assert_eq!(baris_bersih[0].satker_tujuan_id, None);
        assert_eq!(baris_bersih[0].atasan_tujuan_id, None);
        assert_eq!(
            baris_bersih[0].instansi_tujuan.as_deref(),
            Some("Polda Jawa Timur")
        );
    }
}
