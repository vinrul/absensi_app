//! Penjadwal & mesin Robot Absensi.
//!
//! Setiap anggota robot memiliki pengaturan Dinas Kantor (rentang jam masuk
//! dan jam pulang). Bila tidak ada jadwal status lain pada suatu tanggal,
//! robot membuat rencana check-in/check-out Dinas Kantor pada jam acak di
//! dalam rentang tersebut. Bila ada jadwal (PH, Operasi, Dinas Luar,
//! Izin/Cuti/Sakit), jadwal itulah yang dijalankan dan menggantikan Dinas Kantor.
//!
//! Rencana disimpan di `robot_aksi` agar tidak berubah antar-tick penjadwal,
//! lalu dieksekusi saat waktunya tiba. Foto diambil dari foto wajah referensi
//! robot, dipotong/diberi variasi ringan, dan metadata liveness/face match
//! diisi acak yang wajar.

use std::collections::HashSet;
use std::time::Duration;

use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, NaiveTime, TimeZone, Timelike, Utc};
use rand_core::{OsRng, RngCore};
use serde_json::{Value as JsonValue, json};
use uuid::Uuid;

use crate::domain::enums::{AbsensiJenis, PiketJenis, StatusKehadiran};
use crate::error::{AppError, AppResult};
use crate::repo::absensi::{self, NewAbsensi};
use crate::repo::operasi;
use crate::repo::ph::{self, JadwalBaru, JadwalPhRow, NewAbsensiPh, StrongPointRow};
use crate::repo::robot::{
    self, NewRobotAksi, RobotAksiRow, RobotFotoRow, RobotJadwalRow, RobotPersonelRow,
};
use crate::repo::satker;
use crate::repo::titik_dinas;
use crate::service::{geofence, storage, waktu};
use crate::state::AppState;

const MIN_OFFSET_PH_MENIT: i64 = 10;
const MAX_OFFSET_PH_MENIT: i64 = 15;
const MAKS_SISI_FOTO: u32 = 640;
const KUALITAS_JPEG: u8 = 86;

#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct RingkasanRobot {
    pub rencana_dibuat: usize,
    pub terlewat: usize,
    pub dijalankan: usize,
    pub berhasil: usize,
    pub dilewati: usize,
    pub gagal: usize,
}

struct HasilAksi {
    hasil: &'static str,
    pesan: Option<String>,
    absensi_id: Option<Uuid>,
    absensi_ph_id: Option<Uuid>,
}

impl HasilAksi {
    fn berhasil(absensi_id: Option<Uuid>, absensi_ph_id: Option<Uuid>) -> Self {
        Self {
            hasil: "berhasil",
            pesan: None,
            absensi_id,
            absensi_ph_id,
        }
    }

    fn dilewati(pesan: impl Into<String>) -> Self {
        Self {
            hasil: "dilewati",
            pesan: Some(pesan.into()),
            absensi_id: None,
            absensi_ph_id: None,
        }
    }
}

// ------------------------------------------------------------------ penjadwal

pub fn mulai_scheduler(state: AppState) {
    let interval = state.settings.robot_interval_detik.max(5);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(5)).await;
        if let Err(err) = robot::reset_rencana_berjalan(&state.pool).await {
            tracing::warn!(error = %err, "gagal memulihkan rencana robot yang tertunda");
        }
        let mut ticker = tokio::time::interval(Duration::from_secs(interval));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            match jalankan_sekali(&state).await {
                Ok(ringkasan) if ringkasan.rencana_dibuat > 0 || ringkasan.dijalankan > 0 => {
                    tracing::info!(
                        rencana_dibuat = ringkasan.rencana_dibuat,
                        dijalankan = ringkasan.dijalankan,
                        berhasil = ringkasan.berhasil,
                        dilewati = ringkasan.dilewati,
                        gagal = ringkasan.gagal,
                        "penjadwal robot absensi selesai"
                    );
                }
                Ok(_) => {}
                Err(err) => tracing::warn!(error = %err, "penjadwal robot absensi gagal"),
            }
        }
    });
}

/// Satu putaran penjadwal: siapkan rencana hari ini lalu jalankan yang sudah due.
pub async fn jalankan_sekali(state: &AppState) -> AppResult<RingkasanRobot> {
    let sekarang = waktu::sekarang_utc();
    let hari_ini = waktu::ke_wita(sekarang).date_naive();
    let mut ringkasan = RingkasanRobot {
        terlewat: robot::tandai_rencana_terlewat(&state.pool, hari_ini, sekarang).await? as usize,
        ..Default::default()
    };

    let anggota = robot::list_aktif_scheduler(&state.pool).await?;
    for orang in &anggota {
        match pastikan_rencana_hari(state, orang, hari_ini).await {
            Ok(jumlah) => ringkasan.rencana_dibuat += jumlah,
            Err(err) => {
                tracing::warn!(
                    personel = %orang.nama,
                    error = %err,
                    "gagal menyiapkan rencana robot"
                );
            }
        }
    }

    let due = robot::list_rencana_due(&state.pool, hari_ini, sekarang).await?;
    for rencana in due {
        if !robot::klaim_rencana(&state.pool, rencana.id, sekarang).await? {
            continue;
        }
        ringkasan.dijalankan += 1;
        match jalankan_rencana(state, &rencana).await {
            Ok(hasil) => {
                match hasil.hasil {
                    "berhasil" => ringkasan.berhasil += 1,
                    "dilewati" => ringkasan.dilewati += 1,
                    _ => ringkasan.gagal += 1,
                }
                robot::selesai_rencana(
                    &state.pool,
                    rencana.id,
                    hasil.hasil,
                    hasil.pesan.as_deref(),
                    hasil.absensi_id,
                    hasil.absensi_ph_id,
                )
                .await?;
            }
            Err(err) => {
                ringkasan.gagal += 1;
                let pesan = pesan_error(&err);
                tracing::warn!(
                    personel_id = %rencana.personel_id,
                    sesi = %rencana.sesi_key,
                    error = %pesan,
                    "eksekusi rencana robot gagal"
                );
                robot::selesai_rencana(&state.pool, rencana.id, "gagal", Some(&pesan), None, None)
                    .await?;
            }
        }
    }

    Ok(ringkasan)
}

fn pesan_error(err: &AppError) -> String {
    let teks = err.to_string();
    teks.chars().take(500).collect()
}

// ---------------------------------------------------------------- acak & jam

fn acak_u64() -> u64 {
    let mut rng = OsRng;
    rng.next_u64()
}

fn acak_f64() -> f64 {
    (acak_u64() >> 11) as f64 / (1u64 << 53) as f64
}

fn acak_indeks(len: usize) -> usize {
    if len == 0 {
        0
    } else {
        (acak_u64() % len as u64) as usize
    }
}

fn acak_bulat(min: i64, max: i64) -> i64 {
    if max <= min {
        min
    } else {
        min + (acak_u64() % (max - min + 1) as u64) as i64
    }
}

fn bulat7(nilai: f64) -> f64 {
    (nilai * 10_000_000.0).round() / 10_000_000.0
}

fn bulat3(nilai: f64) -> f64 {
    (nilai * 1000.0).round() / 1000.0
}

fn bulat2(nilai: f64) -> f64 {
    (nilai * 100.0).round() / 100.0
}

fn geser_menit(jam: NaiveTime, menit: i64) -> NaiveTime {
    let detik = (jam.num_seconds_from_midnight() as i64 + menit * 60).clamp(0, 86_399) as u32;
    NaiveTime::from_num_seconds_from_midnight_opt(detik, 0).unwrap_or(jam)
}

pub fn waktu_lokal_ke_utc(tanggal: NaiveDate, jam: NaiveTime) -> DateTime<Utc> {
    let offset = FixedOffset::east_opt(waktu::WITA_OFFSET_SECS).expect("offset WITA valid");
    offset
        .from_local_datetime(&tanggal.and_time(jam))
        .single()
        .map(|lokal| lokal.with_timezone(&Utc))
        .unwrap_or_else(|| DateTime::<Utc>::UNIX_EPOCH)
}

fn sama_menit(a: NaiveTime, b: NaiveTime) -> bool {
    a.num_seconds_from_midnight() / 60 == b.num_seconds_from_midnight() / 60
}

fn acak_jam_rentang(mulai: NaiveTime, selesai: NaiveTime, hindari: Option<NaiveTime>) -> NaiveTime {
    if selesai < mulai {
        return mulai;
    }
    let total = (selesai - mulai).num_minutes();
    if total <= 0 {
        return mulai;
    }
    for _ in 0..12 {
        let pilihan = mulai + chrono::Duration::minutes(acak_bulat(0, total));
        if !hindari.is_some_and(|lama| sama_menit(pilihan, lama)) {
            return pilihan;
        }
    }
    // Bila rentang hanya beberapa menit dan semuanya sama dengan kemarin,
    // geser satu menit ke samping selama masih dalam rentang.
    let cadangan = mulai + chrono::Duration::minutes(1);
    if cadangan <= selesai { cadangan } else { mulai }
}

fn acak_jam_offset(jam_acuan: NaiveTime, tambah: bool, hindari: Option<NaiveTime>) -> NaiveTime {
    for _ in 0..12 {
        let menit = acak_bulat(MIN_OFFSET_PH_MENIT, MAX_OFFSET_PH_MENIT);
        let hasil = geser_menit(jam_acuan, if tambah { menit } else { -menit });
        if !hindari.is_some_and(|lama| sama_menit(hasil, lama)) {
            return hasil;
        }
    }
    geser_menit(
        jam_acuan,
        if tambah {
            MAX_OFFSET_PH_MENIT + 1
        } else {
            -(MAX_OFFSET_PH_MENIT + 1)
        },
    )
}

pub fn akurasi_acak() -> f64 {
    bulat2(3.0 + acak_f64() * 11.0)
}

pub fn bulat_dua(nilai: f64) -> f64 {
    bulat2(nilai)
}

/// Titik acak di dalam radius (meter) dari koordinat pusat.
pub fn acak_lokasi_dalam_radius(lat: f64, lng: f64, radius_m: i32) -> (f64, f64) {
    let sudut = acak_f64() * std::f64::consts::TAU;
    let fraksi = acak_f64().sqrt() * 0.90;
    let jarak = f64::from(radius_m.max(1)) * fraksi;
    let dlat = jarak * sudut.cos() / 111_320.0;
    let cos_lat = lat.to_radians().cos().abs().max(0.1);
    let dlng = jarak * sudut.sin() / (111_320.0 * cos_lat);
    (bulat7(lat + dlat), bulat7(lng + dlng))
}

fn acak_lokasi_menghindari(
    lat: f64,
    lng: f64,
    radius_m: i32,
    hindari: Option<(f64, f64)>,
) -> (f64, f64) {
    let mut kandidat = acak_lokasi_dalam_radius(lat, lng, radius_m);
    if let Some((hlat, hlng)) = hindari {
        for _ in 0..12 {
            if geofence::haversine_m(kandidat.0, kandidat.1, hlat, hlng) > 0.5 {
                break;
            }
            kandidat = acak_lokasi_dalam_radius(lat, lng, radius_m);
        }
    }
    kandidat
}

fn pilih_foto(fotos: &[RobotFotoRow], hindari: &[Uuid]) -> Option<Uuid> {
    if fotos.is_empty() {
        return None;
    }
    let kandidat: Vec<&RobotFotoRow> = fotos
        .iter()
        .filter(|foto| !hindari.contains(&foto.id))
        .collect();
    if kandidat.is_empty() {
        Some(fotos[acak_indeks(fotos.len())].id)
    } else {
        Some(kandidat[acak_indeks(kandidat.len())].id)
    }
}

fn hindari_foto(sebelumnya: Option<Uuid>, terpakai: &[Uuid]) -> Vec<Uuid> {
    let mut daftar = terpakai.to_vec();
    if let Some(id) = sebelumnya {
        daftar.push(id);
    }
    daftar
}

// ----------------------------------------------------------- metadata foto

pub fn metadata_foto_acak(ambang: f64) -> (f64, f64) {
    let liveness = bulat3(0.86 + acak_f64() * 0.125);
    let ambang = if ambang.is_finite() && (0.0..=1.0).contains(&ambang) {
        ambang
    } else {
        0.45
    };
    let batas_bawah = (ambang + 0.12).clamp(0.55, 0.95);
    let face = bulat3(batas_bawah + acak_f64() * (0.985 - batas_bawah));
    (liveness, face)
}

// --------------------------------------------------------------- foto gambar

/// Normalisasi foto wajah referensi robot menjadi JPEG persegi maks. 640 px.
pub fn normalisasi_foto_wajah(bytes: &[u8]) -> AppResult<Vec<u8>> {
    let gambar = image::load_from_memory(bytes)
        .map_err(|_| AppError::Unprocessable("Berkas foto wajah bukan gambar yang valid".into()))?;
    let rgb = gambar.to_rgb8();
    let (lebar, tinggi) = rgb.dimensions();
    if lebar < 64 || tinggi < 64 {
        return Err(AppError::Unprocessable(
            "Foto wajah terlalu kecil (minimal 64 piksel)".into(),
        ));
    }
    let sisi = lebar.min(tinggi);
    let kiri = (lebar - sisi) / 2;
    let atas = (tinggi - sisi) / 2;
    let potong = image::imageops::crop_imm(&rgb, kiri, atas, sisi, sisi).to_image();
    let target = sisi.min(MAKS_SISI_FOTO);
    let hasil = if sisi != target {
        image::imageops::resize(
            &potong,
            target,
            target,
            image::imageops::FilterType::CatmullRom,
        )
    } else {
        potong
    };
    encode_jpeg(&hasil)
}

fn encode_jpeg(rgb: &image::RgbImage) -> AppResult<Vec<u8>> {
    let mut keluaran = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut keluaran);
    let mut encoder =
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut cursor, KUALITAS_JPEG);
    encoder
        .encode_image(rgb)
        .map_err(|err| AppError::Internal(format!("gagal menyimpan foto JPEG: {err}")))?;
    if keluaran.len() > storage::MAX_FOTO_BYTES {
        return Err(AppError::Unprocessable("Ukuran foto melebihi 5 MB".into()));
    }
    Ok(keluaran)
}

/// Buat variasi ringan dari foto referensi agar foto absensi tiap hari berbeda.
pub fn buat_foto_absensi(base: &[u8]) -> AppResult<Vec<u8>> {
    let gambar = image::load_from_memory(base)
        .map_err(|_| AppError::Unprocessable("Foto referensi robot tidak dapat dibaca".into()))?;
    let rgb = gambar.to_rgb8();
    let (lebar, tinggi) = rgb.dimensions();
    let sisi = lebar.min(tinggi).max(1);
    let zoom = 0.90 + acak_f64() * 0.08; // potong 90–98% sisi tengah
    let ukuran_potong = ((f64::from(sisi) * zoom).round() as u32).clamp(16, sisi);
    let sisa = sisi.saturating_sub(ukuran_potong);
    let kiri = if sisa > 0 {
        acak_bulat(0, i64::from(sisa)) as u32
    } else {
        0
    };
    let atas = if sisa > 0 {
        acak_bulat(0, i64::from(sisa)) as u32
    } else {
        0
    };
    let potong =
        image::imageops::crop_imm(&rgb, kiri, atas, ukuran_potong, ukuran_potong).to_image();
    let target = sisi.clamp(64, MAKS_SISI_FOTO);
    let mut hasil = if ukuran_potong != target {
        image::imageops::resize(
            &potong,
            target,
            target,
            image::imageops::FilterType::Triangle,
        )
    } else {
        potong
    };

    let kecerahan = 0.95_f32 + (acak_f64() as f32) * 0.10;
    let kontras = 0.95_f32 + (acak_f64() as f32) * 0.10;
    let hangat = ((acak_f64() as f32) - 0.5_f32) * 0.06;
    for piksel in hasil.pixels_mut() {
        for kanal in 0..3 {
            let mut nilai = f32::from(piksel[kanal]) / 255.0_f32;
            nilai = (nilai - 0.5_f32) * kontras + 0.5_f32;
            nilai *= kecerahan;
            if kanal == 0 {
                nilai += hangat;
            } else if kanal == 2 {
                nilai -= hangat;
            }
            piksel[kanal] = (nilai.clamp(0.0_f32, 1.0_f32) * 255.0_f32).round() as u8;
        }
    }
    encode_jpeg(&hasil)
}

// ------------------------------------------------------- perencanaan harian

async fn pastikan_rencana_hari(
    state: &AppState,
    orang: &RobotPersonelRow,
    tanggal: NaiveDate,
) -> AppResult<usize> {
    let fotos = robot::list_foto(&state.pool, orang.personel_id).await?;
    // Belum ada foto referensi: jangan buat rencana agar tidak gagal permanen.
    if fotos.is_empty() {
        return Ok(0);
    }
    // Sudah ada absensi manual / dari Kelola Absensi Robot pada tanggal ini:
    // jangan siapkan rencana baru agar tidak double absen.
    if robot::ada_absensi_manual_tanggal(&state.pool, orang.personel_id, tanggal).await? {
        return Ok(0);
    }
    // Pulihkan rencana yang dulu gagal karena foto/titik belum tersedia.
    robot::hapus_rencana_gagal_prasyarat(&state.pool, orang.personel_id, tanggal).await?;

    let ada = robot::list_rencana_tanggal(&state.pool, orang.personel_id, tanggal).await?;
    let mut existing: HashSet<String> = ada.iter().map(|row| row.sesi_key.clone()).collect();
    let mut terpakai_foto: Vec<Uuid> = ada
        .iter()
        .filter_map(|row| {
            row.data
                .get("foto_id")
                .and_then(|nilai| nilai.as_str())
                .and_then(|teks| Uuid::parse_str(teks).ok())
        })
        .collect();

    let jadwal = robot::list_jadwal_tanggal(&state.pool, orang.personel_id, tanggal).await?;
    let mut dibuat = 0usize;

    if !jadwal.is_empty() {
        for item in &jadwal {
            dibuat += rencana_untuk_jadwal(
                state,
                orang,
                item,
                &fotos,
                &mut existing,
                &mut terpakai_foto,
            )
            .await?;
        }
        return Ok(dibuat);
    }

    dibuat += rencana_dinas_kantor(
        state,
        orang,
        tanggal,
        &fotos,
        &mut existing,
        &mut terpakai_foto,
    )
    .await?;
    Ok(dibuat)
}

#[allow(clippy::too_many_arguments)]
async fn simpan_rencana(
    pool: &sqlx::PgPool,
    orang: &RobotPersonelRow,
    tanggal: NaiveDate,
    sesi_key: String,
    jadwal_id: Option<Uuid>,
    sumber: &str,
    status: StatusKehadiran,
    jenis: AbsensiJenis,
    jam: NaiveTime,
    data: JsonValue,
    existing: &mut HashSet<String>,
) -> AppResult<bool> {
    if existing.contains(&sesi_key) {
        return Ok(false);
    }
    let id = Uuid::now_v7();
    let inserted = robot::tambah_rencana(
        pool,
        &NewRobotAksi {
            id,
            personel_id: orang.personel_id,
            tanggal,
            sesi_key: &sesi_key,
            jadwal_id,
            sumber,
            status,
            jenis,
            rencana_at: waktu_lokal_ke_utc(tanggal, jam),
            data,
        },
    )
    .await?;
    if inserted {
        existing.insert(sesi_key);
    }
    Ok(inserted)
}

async fn rencana_dinas_kantor(
    state: &AppState,
    orang: &RobotPersonelRow,
    tanggal: NaiveDate,
    fotos: &[RobotFotoRow],
    existing: &mut HashSet<String>,
    terpakai_foto: &mut Vec<Uuid>,
) -> AppResult<usize> {
    let Some(satker_row) = satker::find(&state.pool, orang.satker_id).await? else {
        return Ok(0);
    };
    let hari_iso = tanggal.weekday().number_from_monday() as i16;
    if !satker_row.hari_kerja.contains(&hari_iso) {
        return Ok(0);
    }
    if robot::hari_libur_aktif(&state.pool, tanggal, orang.satker_id).await? {
        return Ok(0);
    }

    let prev_masuk = robot::waktu_absensi_terakhir(
        &state.pool,
        orang.personel_id,
        tanggal,
        StatusKehadiran::DinasKantor,
        AbsensiJenis::Masuk,
    )
    .await?;
    let prev_pulang = robot::waktu_absensi_terakhir(
        &state.pool,
        orang.personel_id,
        tanggal,
        StatusKehadiran::DinasKantor,
        AbsensiJenis::Pulang,
    )
    .await?;

    let jam_masuk = acak_jam_rentang(orang.jam_masuk_mulai, orang.jam_masuk_selesai, prev_masuk);
    let jam_pulang = acak_jam_rentang(
        orang.jam_pulang_mulai,
        orang.jam_pulang_selesai,
        prev_pulang,
    );

    let titik = titik_dinas::list_aktif_for_satker(&state.pool, orang.satker_id).await?;
    let Some(titik_terpilih) = titik
        .iter()
        .find(|t| t.jenis == crate::domain::enums::TitikDinasJenis::Kantor)
        .or_else(|| titik.first())
    else {
        return Ok(0);
    };

    let mut dibuat = 0usize;
    for (jenis, jam, sesi_key) in [
        (AbsensiJenis::Masuk, jam_masuk, "dk-masuk".to_string()),
        (AbsensiJenis::Pulang, jam_pulang, "dk-pulang".to_string()),
    ] {
        if existing.contains(&sesi_key) {
            continue;
        }

        let prev_foto = robot::foto_rencana_terakhir(
            &state.pool,
            orang.personel_id,
            tanggal,
            StatusKehadiran::DinasKantor,
            jenis,
        )
        .await?;
        let hindari = hindari_foto(prev_foto, terpakai_foto);
        let foto_id = pilih_foto(fotos, &hindari);
        if let Some(id) = foto_id {
            terpakai_foto.push(id);
        }

        let mut data = serde_json::Map::new();
        data.insert(
            "foto_id".into(),
            foto_id.map_or(JsonValue::Null, |id| json!(id)),
        );
        let prev_lokasi = robot::lokasi_absensi_terakhir(
            &state.pool,
            orang.personel_id,
            tanggal,
            StatusKehadiran::DinasKantor,
            jenis,
        )
        .await?;
        let (lat, lng) = acak_lokasi_menghindari(
            titik_terpilih.latitude,
            titik_terpilih.longitude,
            titik_terpilih.radius_m,
            prev_lokasi,
        );
        let jarak = bulat2(geofence::haversine_m(
            lat,
            lng,
            titik_terpilih.latitude,
            titik_terpilih.longitude,
        ));
        data.insert("titik_dinas_id".into(), json!(titik_terpilih.id));
        data.insert("lat".into(), json!(lat));
        data.insert("lng".into(), json!(lng));
        data.insert("akurasi_m".into(), json!(akurasi_acak()));
        data.insert("jarak_m".into(), json!(jarak));
        data.insert(
            "dalam_radius".into(),
            json!(jarak <= f64::from(titik_terpilih.radius_m)),
        );

        let inserted = simpan_rencana(
            &state.pool,
            orang,
            tanggal,
            sesi_key,
            None,
            "dinas_kantor",
            StatusKehadiran::DinasKantor,
            jenis,
            jam,
            JsonValue::Object(data),
            existing,
        )
        .await?;
        if inserted {
            dibuat += 1;
        }
    }
    Ok(dibuat)
}

async fn rencana_untuk_jadwal(
    state: &AppState,
    orang: &RobotPersonelRow,
    jadwal: &RobotJadwalRow,
    fotos: &[RobotFotoRow],
    existing: &mut HashSet<String>,
    terpakai_foto: &mut Vec<Uuid>,
) -> AppResult<usize> {
    match jadwal.status {
        StatusKehadiran::Ph => {
            let (jadwal_ph_id, jadwal_ph) = pastikan_jadwal_ph_robot(
                state,
                orang,
                jadwal,
                jadwal.dibuat_oleh.unwrap_or(orang.personel_id),
            )
            .await?;
            let strong = ph::find_strong_point(&state.pool, jadwal_ph.strong_point_id)
                .await?
                .ok_or_else(|| {
                    AppError::Unprocessable("Titik strong point jadwal PH tidak ditemukan".into())
                })?;

            let prev_masuk = robot::waktu_absensi_terakhir(
                &state.pool,
                orang.personel_id,
                jadwal.tanggal,
                StatusKehadiran::Ph,
                AbsensiJenis::Masuk,
            )
            .await?;
            let prev_pulang = robot::waktu_absensi_terakhir(
                &state.pool,
                orang.personel_id,
                jadwal.tanggal,
                StatusKehadiran::Ph,
                AbsensiJenis::Pulang,
            )
            .await?;
            let jam_masuk = acak_jam_offset(jadwal_ph.jam_mulai, false, prev_masuk);
            let jam_pulang = acak_jam_offset(jadwal_ph.jam_selesai, true, prev_pulang);

            let mut dibuat = 0usize;
            for (jenis, jam) in [
                (AbsensiJenis::Masuk, jam_masuk),
                (AbsensiJenis::Pulang, jam_pulang),
            ] {
                let sesi_key = format!("jadwal-{jadwal_ph_id}-{}", jenis.as_str());
                if existing.contains(&sesi_key) {
                    continue;
                }
                let prev_foto = robot::foto_rencana_terakhir(
                    &state.pool,
                    orang.personel_id,
                    jadwal.tanggal,
                    StatusKehadiran::Ph,
                    jenis,
                )
                .await?;
                let hindari = hindari_foto(prev_foto, terpakai_foto);
                let foto_id = pilih_foto(fotos, &hindari);
                if let Some(id) = foto_id {
                    terpakai_foto.push(id);
                }

                let prev_lokasi = robot::lokasi_absensi_terakhir(
                    &state.pool,
                    orang.personel_id,
                    jadwal.tanggal,
                    StatusKehadiran::Ph,
                    jenis,
                )
                .await?;
                let (lat, lng) = acak_lokasi_menghindari(
                    strong.latitude,
                    strong.longitude,
                    strong.radius_m,
                    prev_lokasi,
                );
                let jarak = bulat2(geofence::haversine_m(
                    lat,
                    lng,
                    strong.latitude,
                    strong.longitude,
                ));
                let data = json!({
                    "jadwal_ph_id": jadwal_ph_id,
                    "strong_point_id": strong.id,
                    "foto_id": foto_id,
                    "lat": lat,
                    "lng": lng,
                    "akurasi_m": akurasi_acak(),
                    "jarak_m": jarak,
                    "dalam_radius": jarak <= f64::from(strong.radius_m),
                });
                let inserted = simpan_rencana(
                    &state.pool,
                    orang,
                    jadwal.tanggal,
                    sesi_key,
                    Some(jadwal.id),
                    "jadwal",
                    StatusKehadiran::Ph,
                    jenis,
                    jam,
                    data,
                    existing,
                )
                .await?;
                if inserted {
                    dibuat += 1;
                }
            }
            Ok(dibuat)
        }
        StatusKehadiran::Operasi | StatusKehadiran::DinasLuar => {
            let nama = if jadwal.status == StatusKehadiran::DinasLuar {
                "dinas luar"
            } else {
                "operasi"
            };
            let jam_masuk = jadwal.jam_mulai.ok_or_else(|| {
                AppError::Unprocessable(format!("Jadwal {nama} belum memiliki jam check-in"))
            })?;
            let jam_pulang = jadwal.jam_selesai.ok_or_else(|| {
                AppError::Unprocessable(format!("Jadwal {nama} belum memiliki jam check-out"))
            })?;
            let lat = jadwal.latitude.ok_or_else(|| {
                AppError::Unprocessable(format!("Jadwal {nama} belum memiliki lokasi"))
            })?;
            let lng = jadwal.longitude.ok_or_else(|| {
                AppError::Unprocessable(format!("Jadwal {nama} belum memiliki lokasi"))
            })?;

            let mut dibuat = 0usize;
            for (jenis, jam) in [
                (AbsensiJenis::Masuk, jam_masuk),
                (AbsensiJenis::Pulang, jam_pulang),
            ] {
                let sesi_key = format!("jadwal-{}-{}", jadwal.id, jenis.as_str());
                if existing.contains(&sesi_key) {
                    continue;
                }
                let prev_foto = robot::foto_rencana_terakhir(
                    &state.pool,
                    orang.personel_id,
                    jadwal.tanggal,
                    jadwal.status,
                    jenis,
                )
                .await?;
                let hindari = hindari_foto(prev_foto, terpakai_foto);
                let foto_id = pilih_foto(fotos, &hindari);
                if let Some(id) = foto_id {
                    terpakai_foto.push(id);
                }
                let data = json!({
                    "foto_id": foto_id,
                    "lat": lat,
                    "lng": lng,
                    "akurasi_m": akurasi_acak(),
                    "titik_operasi_id": jadwal.titik_operasi_id,
                });
                let inserted = simpan_rencana(
                    &state.pool,
                    orang,
                    jadwal.tanggal,
                    sesi_key,
                    Some(jadwal.id),
                    "jadwal",
                    jadwal.status,
                    jenis,
                    jam,
                    data,
                    existing,
                )
                .await?;
                if inserted {
                    dibuat += 1;
                }
            }
            Ok(dibuat)
        }
        StatusKehadiran::Izin | StatusKehadiran::Cuti | StatusKehadiran::Sakit => {
            let sesi_key = format!("jadwal-{}-masuk", jadwal.id);
            if existing.contains(&sesi_key) {
                return Ok(0);
            }
            let prev_jam = robot::waktu_absensi_terakhir(
                &state.pool,
                orang.personel_id,
                jadwal.tanggal,
                jadwal.status,
                AbsensiJenis::Masuk,
            )
            .await?;
            let jam = jadwal.jam_mulai.unwrap_or_else(|| {
                acak_jam_rentang(orang.jam_masuk_mulai, orang.jam_masuk_selesai, prev_jam)
            });
            let prev_foto = robot::foto_rencana_terakhir(
                &state.pool,
                orang.personel_id,
                jadwal.tanggal,
                jadwal.status,
                AbsensiJenis::Masuk,
            )
            .await?;
            let hindari = hindari_foto(prev_foto, terpakai_foto);
            let foto_id = pilih_foto(fotos, &hindari);
            if let Some(id) = foto_id {
                terpakai_foto.push(id);
            }
            let data = json!({ "foto_id": foto_id });
            let inserted = simpan_rencana(
                &state.pool,
                orang,
                jadwal.tanggal,
                sesi_key,
                Some(jadwal.id),
                "jadwal",
                jadwal.status,
                AbsensiJenis::Masuk,
                jam,
                data,
                existing,
            )
            .await?;
            Ok(usize::from(inserted))
        }
        _ => Ok(0),
    }
}

/// Pastikan jadwal PH pada modul Strong Point tersedia untuk jadwal robot.
pub async fn pastikan_jadwal_ph_robot(
    state: &AppState,
    orang: &RobotPersonelRow,
    jadwal: &RobotJadwalRow,
    dibuat_oleh: Uuid,
) -> AppResult<(Uuid, JadwalPhRow)> {
    if let Some(id) = jadwal.jadwal_ph_id
        && let Some(row) = robot::find_jadwal_ph(&state.pool, id).await?
    {
        if !robot::ada_personel_jadwal_ph(&state.pool, id, orang.personel_id).await? {
            robot::tambah_personel_jadwal_ph(&state.pool, id, orang.personel_id).await?;
        }
        return Ok((id, row));
    }

    let strong_point_id = jadwal.strong_point_id.ok_or_else(|| {
        AppError::Unprocessable("Titik strong point jadwal PH belum dipilih".into())
    })?;
    let jam_mulai = jadwal
        .jam_mulai
        .ok_or_else(|| AppError::Unprocessable("Jam mulai PH wajib diisi".into()))?;
    let jam_selesai = jadwal
        .jam_selesai
        .ok_or_else(|| AppError::Unprocessable("Jam selesai PH wajib diisi".into()))?;
    if jam_selesai <= jam_mulai {
        return Err(AppError::Unprocessable(
            "Jam selesai PH harus setelah jam mulai".into(),
        ));
    }
    let sesi = if jam_mulai < NaiveTime::from_hms_opt(12, 0, 0).expect("jam valid") {
        "pagi"
    } else {
        "sore"
    };
    let jadwal_ph_id = Uuid::now_v7();
    let anggota = [(orang.personel_id, None::<String>)];
    ph::create_jadwal(
        &state.pool,
        &JadwalBaru {
            id: jadwal_ph_id,
            satker_id: orang.satker_id,
            strong_point_id,
            tanggal: jadwal.tanggal,
            jam_mulai,
            jam_selesai,
            sesi,
            regu: None,
            catatan: jadwal
                .catatan
                .as_deref()
                .or(Some("Dibuat otomatis oleh Robot Absensi")),
            disalin_dari_bulan: None,
            created_by: dibuat_oleh,
            personel: &anggota,
        },
    )
    .await?;
    robot::set_jadwal_ph_id(&state.pool, jadwal.id, Some(jadwal_ph_id)).await?;
    let row = robot::find_jadwal_ph(&state.pool, jadwal_ph_id)
        .await?
        .ok_or_else(|| AppError::Internal("Jadwal PH robot gagal dibaca".into()))?;
    Ok((jadwal_ph_id, row))
}

// ---------------------------------------------------------------- eksekusi

async fn jalankan_rencana(state: &AppState, rencana: &RobotAksiRow) -> AppResult<HasilAksi> {
    let orang = robot::find_personel(&state.pool, rencana.personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Anggota robot tidak ditemukan".into()))?;
    if !orang.aktif || !orang.personel_aktif {
        return Ok(HasilAksi::dilewati("Anggota robot/nonaktif"));
    }
    if robot::ada_absensi_manual_tanggal(&state.pool, orang.personel_id, rencana.tanggal).await? {
        return Ok(HasilAksi::dilewati(
            "Sudah ada absensi manual atau dari Kelola Absensi pada tanggal ini; robot tidak mencatat absensi lagi",
        ));
    }
    if let Some(pesan) = rencana
        .data
        .get("gagal_prasyarat")
        .and_then(|nilai| nilai.as_str())
    {
        return Ok(HasilAksi {
            hasil: "gagal",
            pesan: Some(pesan.to_string()),
            absensi_id: None,
            absensi_ph_id: None,
        });
    }

    let foto_id = rencana
        .data
        .get("foto_id")
        .and_then(|nilai| nilai.as_str())
        .and_then(|teks| Uuid::parse_str(teks).ok());
    let (bytes_foto, foto_terpilih) = siapkan_foto(state, rencana.personel_id, foto_id).await?;
    let _ = foto_terpilih;

    let captured_at = rencana.rencana_at;
    let lokal = waktu::ke_wita(captured_at);
    let tanggal = lokal.date_naive();
    let jam = lokal.time();
    let (liveness_skor, face_skor) = metadata_foto_acak(state.settings.face_match_threshold);
    let face_model = state.settings.face_model.clone();
    let akurasi = rencana
        .data
        .get("akurasi_m")
        .and_then(|nilai| nilai.as_f64())
        .unwrap_or_else(akurasi_acak);

    match rencana.status {
        StatusKehadiran::DinasKantor => {
            jalankan_dinas_kantor(
                state,
                &orang,
                rencana,
                tanggal,
                jam,
                captured_at,
                akurasi,
                &bytes_foto,
                liveness_skor,
                face_skor,
                &face_model,
            )
            .await
        }
        StatusKehadiran::Operasi => {
            jalankan_operasi(
                state,
                &orang,
                rencana,
                tanggal,
                jam,
                captured_at,
                akurasi,
                &bytes_foto,
                liveness_skor,
                face_skor,
                &face_model,
            )
            .await
        }
        StatusKehadiran::DinasLuar => {
            jalankan_dinas_luar(
                state,
                &orang,
                rencana,
                tanggal,
                jam,
                captured_at,
                akurasi,
                &bytes_foto,
                liveness_skor,
                face_skor,
                &face_model,
            )
            .await
        }
        StatusKehadiran::Ph => {
            jalankan_ph(
                state,
                &orang,
                rencana,
                tanggal,
                jam,
                captured_at,
                akurasi,
                &bytes_foto,
                liveness_skor,
                face_skor,
                &face_model,
            )
            .await
        }
        StatusKehadiran::Izin | StatusKehadiran::Cuti | StatusKehadiran::Sakit => {
            jalankan_administratif(
                state,
                &orang,
                rencana,
                tanggal,
                jam,
                captured_at,
                &bytes_foto,
                liveness_skor,
                face_skor,
                &face_model,
            )
            .await
        }
        lain => Err(AppError::Unprocessable(format!(
            "Status {lain:?} tidak didukung robot"
        ))),
    }
}

async fn siapkan_foto(
    state: &AppState,
    personel_id: Uuid,
    foto_id: Option<Uuid>,
) -> AppResult<(Vec<u8>, Uuid)> {
    let foto = match foto_id {
        Some(id) => robot::find_foto(&state.pool, id).await?,
        None => None,
    };
    let foto = match foto {
        Some(row) => row,
        None => {
            let semua = robot::list_foto(&state.pool, personel_id).await?;
            if semua.is_empty() {
                return Err(AppError::Unprocessable(
                    "Foto wajah robot belum diunggah untuk anggota ini".into(),
                ));
            }
            semua[acak_indeks(semua.len())].clone()
        }
    };
    let asli = state.storage.read(&foto.foto_path).await?;
    let variasi = buat_foto_absensi(&asli)?;
    Ok((variasi, foto.id))
}

struct DataAbsensi {
    id: Uuid,
    grup_id: Uuid,
    tanggal: NaiveDate,
    jenis: AbsensiJenis,
    status: StatusKehadiran,
    piket_jenis: Option<PiketJenis>,
    captured_at: DateTime<Utc>,
    jam: NaiveTime,
    latitude: Option<f64>,
    longitude: Option<f64>,
    akurasi_m: Option<f64>,
    jarak_m: Option<f64>,
    dalam_radius: bool,
    foto_path: Option<String>,
    liveness_skor: f64,
    face_skor: f64,
    face_model: String,
}

impl DataAbsensi {
    fn ke_new<'a>(&'a self, orang: &'a RobotPersonelRow) -> NewAbsensi<'a> {
        NewAbsensi {
            id: self.id,
            grup_id: self.grup_id,
            jadwal_ph_id: None,
            titik_apel_id: None,
            client_uuid: Uuid::now_v7(),
            personel_id: orang.personel_id,
            satker_id: orang.satker_id,
            tanggal: self.tanggal,
            jenis: self.jenis,
            status_kehadiran: self.status,
            piket_jenis: self.piket_jenis,
            captured_at: self.captured_at,
            jam: self.jam,
            latitude: self.latitude,
            longitude: self.longitude,
            akurasi_m: self.akurasi_m,
            jarak_m: self.jarak_m,
            dalam_radius: self.dalam_radius,
            tugas_luar: false,
            lanjut_dari_ph: false,
            kanal: Some(orang.kanal_absensi.as_str()),
            is_mock_suspect: false,
            is_offline: false,
            foto_path: self.foto_path.as_deref(),
            device_id: Some("robot"),
            perlu_verifikasi: false,
            liveness_passed: Some(true),
            liveness_challenge: Some("kedip_tengok"),
            liveness_skor: Some(self.liveness_skor),
            face_match_skor: Some(self.face_skor),
            face_match_lulus: Some(true),
            face_match_model: Some(&self.face_model),
            face_match_foto_id: None,
        }
    }
}

fn json_f64(data: &JsonValue, kunci: &str) -> Option<f64> {
    data.get(kunci).and_then(|nilai| nilai.as_f64())
}

#[allow(clippy::too_many_arguments)]
async fn jalankan_dinas_kantor(
    state: &AppState,
    orang: &RobotPersonelRow,
    rencana: &RobotAksiRow,
    tanggal: NaiveDate,
    jam: NaiveTime,
    captured_at: DateTime<Utc>,
    akurasi: f64,
    bytes_foto: &[u8],
    liveness_skor: f64,
    face_skor: f64,
    face_model: &str,
) -> AppResult<HasilAksi> {
    let rows =
        robot::list_absensi_personel_tanggal(&state.pool, orang.personel_id, tanggal).await?;
    let checkin = rows
        .iter()
        .filter(|row| {
            row.status_kehadiran == StatusKehadiran::DinasKantor && row.jenis == AbsensiJenis::Masuk
        })
        .max_by_key(|row| row.captured_at);

    let grup_id = match rencana.jenis {
        AbsensiJenis::Masuk => {
            if checkin.is_some() {
                return Ok(HasilAksi::dilewati(
                    "Absensi Dinas Kantor hari ini sudah tercatat",
                ));
            }
            Uuid::now_v7()
        }
        AbsensiJenis::Pulang => {
            let Some(masuk) = checkin else {
                return Ok(HasilAksi::dilewati("Check-in Dinas Kantor belum tercatat"));
            };
            if !robot::absensi_dibuat_robot(&state.pool, masuk.id).await? {
                return Ok(HasilAksi::dilewati(
                    "Sudah ada absensi Dinas Kantor manual; check-out robot dilewati",
                ));
            }
            if rows.iter().any(|row| {
                row.status_kehadiran == StatusKehadiran::DinasKantor
                    && row.jenis == AbsensiJenis::Pulang
                    && row.grup_id == masuk.grup_id
            }) {
                return Ok(HasilAksi::dilewati("Check-out Dinas Kantor sudah tercatat"));
            }
            masuk.grup_id
        }
    };

    let (lat, lng) = match (
        json_f64(&rencana.data, "lat"),
        json_f64(&rencana.data, "lng"),
    ) {
        (Some(lat), Some(lng)) => (Some(lat), Some(lng)),
        _ => {
            let (lat, lng) = titik_dinas_terpilih(state, orang.satker_id).await?;
            if let Some(t) = lat.zip(lng) {
                (Some(t.0), Some(t.1))
            } else {
                return Ok(HasilAksi {
                    hasil: "gagal",
                    pesan: Some("Titik dinas kantor satker belum tersedia".into()),
                    absensi_id: None,
                    absensi_ph_id: None,
                });
            }
        }
    };
    let (jarak_m, dalam_radius) =
        jarak_titik_dinas(state, orang.satker_id, lat, lng, akurasi).await?;

    let id = Uuid::now_v7();
    let key = storage::kunci_absensi(orang.satker_id, tanggal, id, "jpg");
    state.storage.save(&key, bytes_foto).await?;

    let data = DataAbsensi {
        id,
        grup_id,
        tanggal,
        jenis: rencana.jenis,
        status: StatusKehadiran::DinasKantor,
        piket_jenis: None,
        captured_at,
        jam,
        latitude: lat,
        longitude: lng,
        akurasi_m: lat.map(|_| akurasi),
        jarak_m,
        dalam_radius,
        foto_path: Some(key.clone()),
        liveness_skor,
        face_skor,
        face_model: face_model.to_string(),
    };
    if let Err(err) = absensi::insert(&state.pool, &data.ke_new(orang)).await {
        state.storage.remove(&key).await.ok();
        return Err(err);
    }
    Ok(HasilAksi::berhasil(Some(id), None))
}

#[allow(clippy::too_many_arguments)]
async fn jalankan_operasi(
    state: &AppState,
    orang: &RobotPersonelRow,
    rencana: &RobotAksiRow,
    tanggal: NaiveDate,
    jam: NaiveTime,
    captured_at: DateTime<Utc>,
    akurasi: f64,
    bytes_foto: &[u8],
    liveness_skor: f64,
    face_skor: f64,
    face_model: &str,
) -> AppResult<HasilAksi> {
    jalankan_jadwal_lokasi(
        state,
        orang,
        rencana,
        tanggal,
        jam,
        captured_at,
        akurasi,
        bytes_foto,
        liveness_skor,
        face_skor,
        face_model,
        StatusKehadiran::Operasi,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn jalankan_dinas_luar(
    state: &AppState,
    orang: &RobotPersonelRow,
    rencana: &RobotAksiRow,
    tanggal: NaiveDate,
    jam: NaiveTime,
    captured_at: DateTime<Utc>,
    akurasi: f64,
    bytes_foto: &[u8],
    liveness_skor: f64,
    face_skor: f64,
    face_model: &str,
) -> AppResult<HasilAksi> {
    jalankan_jadwal_lokasi(
        state,
        orang,
        rencana,
        tanggal,
        jam,
        captured_at,
        akurasi,
        bytes_foto,
        liveness_skor,
        face_skor,
        face_model,
        StatusKehadiran::DinasLuar,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn jalankan_jadwal_lokasi(
    state: &AppState,
    orang: &RobotPersonelRow,
    rencana: &RobotAksiRow,
    tanggal: NaiveDate,
    jam: NaiveTime,
    captured_at: DateTime<Utc>,
    akurasi: f64,
    bytes_foto: &[u8],
    liveness_skor: f64,
    face_skor: f64,
    face_model: &str,
    status: StatusKehadiran,
) -> AppResult<HasilAksi> {
    let nama = if status == StatusKehadiran::DinasLuar {
        "dinas luar"
    } else {
        "operasi"
    };
    let (lat, lng) = match (
        json_f64(&rencana.data, "lat"),
        json_f64(&rencana.data, "lng"),
    ) {
        (Some(lat), Some(lng)) => (lat, lng),
        _ => {
            return Ok(HasilAksi {
                hasil: "gagal",
                pesan: Some(format!("Jadwal {nama} belum memiliki koordinat lokasi")),
                absensi_id: None,
                absensi_ph_id: None,
            });
        }
    };
    let titik_operasi_id = if status == StatusKehadiran::Operasi {
        rencana
            .data
            .get("titik_operasi_id")
            .and_then(|nilai| nilai.as_str())
            .and_then(|teks| Uuid::parse_str(teks).ok())
    } else {
        None
    };

    let grup_id = match rencana.jenis {
        AbsensiJenis::Masuk => Uuid::now_v7(),
        AbsensiJenis::Pulang => {
            let sesi_masuk = rencana.sesi_key.replace("-pulang", "-masuk");
            let plan_masuk =
                robot::cari_rencana_berhasil(&state.pool, orang.personel_id, tanggal, &sesi_masuk)
                    .await?;
            let Some(plan_masuk) = plan_masuk else {
                return Ok(HasilAksi {
                    hasil: "gagal",
                    pesan: Some(format!("Check-in {nama} belum tercatat")),
                    absensi_id: None,
                    absensi_ph_id: None,
                });
            };
            let Some(absensi_id) = plan_masuk.absensi_id else {
                return Ok(HasilAksi {
                    hasil: "gagal",
                    pesan: Some(format!("Check-in {nama} tidak ditemukan")),
                    absensi_id: None,
                    absensi_ph_id: None,
                });
            };
            match absensi::find(&state.pool, absensi_id).await? {
                Some(row) => row.grup_id,
                None => {
                    return Ok(HasilAksi {
                        hasil: "gagal",
                        pesan: Some(format!("Check-in {nama} tidak ditemukan")),
                        absensi_id: None,
                        absensi_ph_id: None,
                    });
                }
            }
        }
    };

    let (jarak_m, dalam_radius) =
        jarak_operasi(state, titik_operasi_id, orang.satker_id, lat, lng, akurasi).await?;

    let id = Uuid::now_v7();
    let key = storage::kunci_absensi(orang.satker_id, tanggal, id, "jpg");
    state.storage.save(&key, bytes_foto).await?;
    let data = DataAbsensi {
        id,
        grup_id,
        tanggal,
        jenis: rencana.jenis,
        status,
        piket_jenis: None,
        captured_at,
        jam,
        latitude: Some(lat),
        longitude: Some(lng),
        akurasi_m: Some(akurasi),
        jarak_m,
        dalam_radius,
        foto_path: Some(key.clone()),
        liveness_skor,
        face_skor,
        face_model: face_model.to_string(),
    };
    if let Err(err) = absensi::insert(&state.pool, &data.ke_new(orang)).await {
        state.storage.remove(&key).await.ok();
        return Err(err);
    }
    Ok(HasilAksi::berhasil(Some(id), None))
}

#[allow(clippy::too_many_arguments)]
async fn jalankan_ph(
    state: &AppState,
    orang: &RobotPersonelRow,
    rencana: &RobotAksiRow,
    tanggal: NaiveDate,
    jam: NaiveTime,
    captured_at: DateTime<Utc>,
    akurasi: f64,
    bytes_foto: &[u8],
    liveness_skor: f64,
    face_skor: f64,
    face_model: &str,
) -> AppResult<HasilAksi> {
    let jadwal_ph_id = rencana
        .data
        .get("jadwal_ph_id")
        .and_then(|nilai| nilai.as_str())
        .and_then(|teks| Uuid::parse_str(teks).ok())
        .or_else(|| {
            rencana
                .data
                .get("jadwal_id")
                .and_then(|nilai| nilai.as_str())
                .and_then(|teks| Uuid::parse_str(teks).ok())
        });
    let jadwal_ph_id = match jadwal_ph_id {
        Some(id) => id,
        None => match rencana.jadwal_id {
            Some(robot_jadwal_id) => {
                let jadwal = robot::find_jadwal(&state.pool, robot_jadwal_id).await?;
                match jadwal.and_then(|row| row.jadwal_ph_id) {
                    Some(id) => id,
                    None => {
                        return Ok(HasilAksi {
                            hasil: "gagal",
                            pesan: Some("Jadwal PH strong point belum tersedia".into()),
                            absensi_id: None,
                            absensi_ph_id: None,
                        });
                    }
                }
            }
            None => {
                return Ok(HasilAksi {
                    hasil: "gagal",
                    pesan: Some("Jadwal PH strong point tidak ditemukan".into()),
                    absensi_id: None,
                    absensi_ph_id: None,
                });
            }
        },
    };
    let jadwal_ph = robot::find_jadwal_ph(&state.pool, jadwal_ph_id).await?;
    let Some(jadwal_ph) = jadwal_ph else {
        return Ok(HasilAksi {
            hasil: "gagal",
            pesan: Some("Jadwal PH strong point tidak ditemukan".into()),
            absensi_id: None,
            absensi_ph_id: None,
        });
    };
    let strong_id = rencana
        .data
        .get("strong_point_id")
        .and_then(|nilai| nilai.as_str())
        .and_then(|teks| Uuid::parse_str(teks).ok())
        .unwrap_or(jadwal_ph.strong_point_id);
    let StrongPointRow {
        id: strong_point_id,
        satker_id: strong_satker_id,
        latitude: strong_lat,
        longitude: strong_lng,
        radius_m: strong_radius,
        ..
    } = match ph::find_strong_point(&state.pool, strong_id).await? {
        Some(row) => row,
        None => {
            return Ok(HasilAksi {
                hasil: "gagal",
                pesan: Some("Titik strong point tidak ditemukan".into()),
                absensi_id: None,
                absensi_ph_id: None,
            });
        }
    };

    let (lat, lng) = match (
        json_f64(&rencana.data, "lat"),
        json_f64(&rencana.data, "lng"),
    ) {
        (Some(lat), Some(lng)) => (lat, lng),
        _ => {
            return Ok(HasilAksi {
                hasil: "gagal",
                pesan: Some("Lokasi absensi PH belum tersedia".into()),
                absensi_id: None,
                absensi_ph_id: None,
            });
        }
    };

    if ph::exists_absensi_ph(&state.pool, jadwal_ph.id, orang.personel_id, rencana.jenis).await? {
        return Ok(HasilAksi::dilewati(format!(
            "Absensi PH {} sudah tercatat",
            rencana.jenis.as_str()
        )));
    }
    if rencana.jenis == AbsensiJenis::Pulang
        && !ph::exists_absensi_ph(
            &state.pool,
            jadwal_ph.id,
            orang.personel_id,
            AbsensiJenis::Masuk,
        )
        .await?
    {
        return Ok(HasilAksi {
            hasil: "gagal",
            pesan: Some("Check-in PH belum tercatat".into()),
            absensi_id: None,
            absensi_ph_id: None,
        });
    }

    let jarak = bulat2(geofence::haversine_m(lat, lng, strong_lat, strong_lng));
    let dalam_radius = jarak <= f64::from(strong_radius);
    let menit_telat = if rencana.jenis == AbsensiJenis::Masuk && jam > jadwal_ph.jam_mulai {
        (jam - jadwal_ph.jam_mulai).num_minutes().max(0) as i32
    } else {
        0
    };
    let menit_pulang_cepat = if rencana.jenis == AbsensiJenis::Pulang && jam < jadwal_ph.jam_selesai
    {
        (jadwal_ph.jam_selesai - jam).num_minutes().max(0) as i32
    } else {
        0
    };

    let id = Uuid::now_v7();
    let key = storage::kunci_ph(strong_satker_id, tanggal, id, "jpg");
    state.storage.save(&key, bytes_foto).await?;
    let new_ph = NewAbsensiPh {
        id,
        client_uuid: Uuid::now_v7(),
        jadwal_ph_id: jadwal_ph.id,
        personel_id: orang.personel_id,
        strong_point_id,
        satker_id: jadwal_ph.satker_id,
        jenis: rencana.jenis,
        captured_at,
        jam,
        latitude: Some(lat),
        longitude: Some(lng),
        akurasi_m: Some(akurasi),
        jarak_m: Some(jarak),
        dalam_radius,
        foto_path: Some(key.clone()),
        is_offline: false,
        is_mock_suspect: false,
        perlu_verifikasi: false,
        menit_telat,
        menit_pulang_cepat,
        lanjut_status: None,
        liveness_passed: Some(true),
        liveness_challenge: Some("kedip_tengok".into()),
        liveness_skor: Some(liveness_skor),
        kanal: Some(orang.kanal_absensi.clone()),
        face_match_skor: Some(face_skor),
        face_match_lulus: Some(true),
        face_match_model: Some(face_model.to_string()),
        face_match_foto_id: None,
    };
    let inserted = match ph::insert_absensi_ph(&state.pool, &new_ph).await {
        Ok(jumlah) => jumlah,
        Err(err) => {
            state.storage.remove(&key).await.ok();
            return Err(err);
        }
    };
    if inserted == 0 {
        state.storage.remove(&key).await.ok();
        return Ok(HasilAksi::dilewati("Absensi PH sudah tercatat"));
    }

    let mirror_id = Uuid::new_v5(&Uuid::NAMESPACE_OID, format!("absensi-ph-{id}").as_bytes());
    let mirror = NewAbsensi {
        id: mirror_id,
        grup_id: jadwal_ph.id,
        jadwal_ph_id: Some(jadwal_ph.id),
        titik_apel_id: None,
        client_uuid: Uuid::new_v5(
            &Uuid::NAMESPACE_OID,
            format!("absensi-ph-client-{id}").as_bytes(),
        ),
        personel_id: orang.personel_id,
        satker_id: jadwal_ph.satker_id,
        tanggal: jadwal_ph.tanggal,
        jenis: rencana.jenis,
        status_kehadiran: StatusKehadiran::Ph,
        piket_jenis: None,
        captured_at,
        jam,
        latitude: Some(lat),
        longitude: Some(lng),
        akurasi_m: Some(akurasi),
        jarak_m: Some(jarak),
        dalam_radius,
        tugas_luar: false,
        lanjut_dari_ph: false,
        kanal: Some(orang.kanal_absensi.as_str()),
        is_mock_suspect: false,
        is_offline: false,
        foto_path: Some(&key),
        device_id: Some("robot"),
        perlu_verifikasi: false,
        liveness_passed: Some(true),
        liveness_challenge: Some("kedip_tengok"),
        liveness_skor: Some(liveness_skor),
        face_match_skor: Some(face_skor),
        face_match_lulus: Some(true),
        face_match_model: Some(face_model),
        face_match_foto_id: None,
    };
    if let Err(err) = absensi::insert(&state.pool, &mirror).await {
        tracing::warn!(error = %err, "gagal menulis cermin absensi PH robot");
    }

    Ok(HasilAksi::berhasil(Some(mirror_id), Some(id)))
}

#[allow(clippy::too_many_arguments)]
async fn jalankan_administratif(
    state: &AppState,
    orang: &RobotPersonelRow,
    rencana: &RobotAksiRow,
    tanggal: NaiveDate,
    jam: NaiveTime,
    captured_at: DateTime<Utc>,
    bytes_foto: &[u8],
    liveness_skor: f64,
    face_skor: f64,
    face_model: &str,
) -> AppResult<HasilAksi> {
    let rows =
        robot::list_absensi_personel_tanggal(&state.pool, orang.personel_id, tanggal).await?;
    if rows
        .iter()
        .any(|row| row.status_kehadiran == rencana.status && row.jenis == AbsensiJenis::Masuk)
    {
        return Ok(HasilAksi::dilewati(format!(
            "Absensi {} hari ini sudah tercatat",
            rencana.status.as_str()
        )));
    }

    let id = Uuid::now_v7();
    let key = storage::kunci_absensi(orang.satker_id, tanggal, id, "jpg");
    state.storage.save(&key, bytes_foto).await?;
    let data = DataAbsensi {
        id,
        grup_id: id,
        tanggal,
        jenis: AbsensiJenis::Masuk,
        status: rencana.status,
        piket_jenis: None,
        captured_at,
        jam,
        latitude: None,
        longitude: None,
        akurasi_m: None,
        jarak_m: None,
        dalam_radius: false,
        foto_path: Some(key.clone()),
        liveness_skor,
        face_skor,
        face_model: face_model.to_string(),
    };
    if let Err(err) = absensi::insert(&state.pool, &data.ke_new(orang)).await {
        state.storage.remove(&key).await.ok();
        return Err(err);
    }
    Ok(HasilAksi::berhasil(Some(id), None))
}

// ----------------------------------------------------------- bantu geofence

async fn titik_dinas_terpilih(
    state: &AppState,
    satker_id: Uuid,
) -> AppResult<(Option<f64>, Option<f64>)> {
    let titik = titik_dinas::list_aktif_for_satker(&state.pool, satker_id).await?;
    let terpilih = titik
        .iter()
        .find(|t| t.jenis == crate::domain::enums::TitikDinasJenis::Kantor)
        .or_else(|| titik.first());
    Ok(match terpilih {
        Some(t) => (Some(t.latitude), Some(t.longitude)),
        None => (None, None),
    })
}

async fn jarak_titik_dinas(
    state: &AppState,
    satker_id: Uuid,
    lat: Option<f64>,
    lng: Option<f64>,
    akurasi: f64,
) -> AppResult<(Option<f64>, bool)> {
    let (Some(lat), Some(lng)) = (lat, lng) else {
        return Ok((None, false));
    };
    let rows = titik_dinas::list_aktif_for_satker(&state.pool, satker_id).await?;
    let titik: Vec<geofence::Titik> = rows
        .iter()
        .map(|row| geofence::Titik {
            id: row.id,
            nama: row.nama.clone(),
            latitude: row.latitude,
            longitude: row.longitude,
            radius_m: row.radius_m,
            jenis: row.jenis,
        })
        .collect();
    if titik.is_empty() {
        return Ok((None, false));
    }
    let hasil = geofence::evaluasi(&titik, lat, lng, akurasi);
    Ok((hasil.jarak_m, hasil.dalam_radius))
}

async fn jarak_operasi(
    state: &AppState,
    titik_operasi_id: Option<Uuid>,
    satker_id: Uuid,
    lat: f64,
    lng: f64,
    akurasi: f64,
) -> AppResult<(Option<f64>, bool)> {
    if let Some(id) = titik_operasi_id
        && let Some(titik) = operasi::find_titik_operasi(&state.pool, id).await?
        && titik.is_active
    {
        let jarak = bulat2(geofence::haversine_m(
            lat,
            lng,
            titik.latitude,
            titik.longitude,
        ));
        return Ok((Some(jarak), jarak <= f64::from(titik.radius_m)));
    }
    jarak_titik_dinas(state, satker_id, Some(lat), Some(lng), akurasi).await
}

// --------------------------------------------------------------- util publik

/// Ambil satu foto absensi acak (sudah divariasikan) milik personel robot.
pub async fn foto_absensi_acak(state: &AppState, personel_id: Uuid) -> AppResult<Vec<u8>> {
    let (bytes, _) = siapkan_foto(state, personel_id, None).await?;
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jam(j: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(j, m, 0).expect("jam valid")
    }

    #[test]
    fn lokasi_acak_selalu_di_dalam_radius() {
        let lat = -8.6676734;
        let lng = 114.09348;
        let radius = 20;
        for _ in 0..100 {
            let (hlat, hlng) = acak_lokasi_dalam_radius(lat, lng, radius);
            let jarak = geofence::haversine_m(lat, lng, hlat, hlng);
            assert!(jarak <= f64::from(radius) + 0.5, "jarak = {jarak}");
        }
    }

    #[test]
    fn jam_acak_dalam_rentang_dan_menghindari_jam_lama() {
        let mulai = jam(7, 0);
        let selesai = jam(7, 30);
        let hindari = jam(7, 15);
        for _ in 0..50 {
            let hasil = acak_jam_rentang(mulai, selesai, Some(hindari));
            assert!(hasil >= mulai && hasil <= selesai);
            assert!(!sama_menit(hasil, hindari));
        }
    }

    #[test]
    fn offset_ph_sepuluh_sampai_lima_belas_menit() {
        let acuan = jam(8, 0);
        for _ in 0..30 {
            let sebelum = acak_jam_offset(acuan, false, None);
            let selisih = (acuan - sebelum).num_minutes();
            assert!((MIN_OFFSET_PH_MENIT..=MAX_OFFSET_PH_MENIT).contains(&selisih));
            let sesudah = acak_jam_offset(acuan, true, None);
            let selisih2 = (sesudah - acuan).num_minutes();
            assert!((MIN_OFFSET_PH_MENIT..=MAX_OFFSET_PH_MENIT).contains(&selisih2));
        }
    }

    #[test]
    fn metadata_foto_acak_lulus_ambang() {
        for _ in 0..30 {
            let (liveness, face) = metadata_foto_acak(0.45);
            assert!((0.86..=0.99).contains(&liveness));
            assert!((0.55..0.99).contains(&face));
        }
        let (_, face_tinggi) = metadata_foto_acak(0.9);
        assert!(face_tinggi > 0.9);
    }

    #[test]
    fn normalisasi_membuat_jpeg_persegi_dan_variasi_berbeda() {
        let mut gambar = image::RgbImage::new(120, 80);
        for (x, y, piksel) in gambar.enumerate_pixels_mut() {
            *piksel = image::Rgb([
                ((x * 2) % 256) as u8,
                ((y * 3) % 256) as u8,
                (((x + y) * 5) % 256) as u8,
            ]);
        }
        let jpeg = encode_jpeg(&gambar).expect("encode");
        let normal = normalisasi_foto_wajah(&jpeg).expect("normalisasi");
        let hasil = image::load_from_memory(&normal).expect("decode hasil normalisasi");
        assert_eq!(hasil.width(), 80);
        assert_eq!(hasil.height(), 80);

        let variasi = buat_foto_absensi(&normal).expect("variasi");
        let hasil_variasi = image::load_from_memory(&variasi).expect("decode variasi");
        assert!(hasil_variasi.width() <= MAKS_SISI_FOTO);
        assert!(hasil_variasi.width() == hasil_variasi.height());
        assert!(normalisasi_foto_wajah(b"bukan gambar").is_err());
    }

    #[test]
    fn waktu_lokal_ke_utc_memakai_wita() {
        let tanggal = NaiveDate::from_ymd_opt(2026, 12, 28).expect("tanggal");
        let utc = waktu_lokal_ke_utc(tanggal, jam(7, 15));
        assert_eq!(utc.to_rfc3339(), "2026-12-27T23:15:00+00:00");
    }
}
