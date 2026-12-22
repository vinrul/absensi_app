use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::enums::{PiketJenis, StatusKehadiran};
use crate::error::AppResult;

/// Platform perangkat pemilik token FCM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlatformPush {
    Android,
    Ios,
    Web,
}

impl PlatformPush {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Android => "android",
            Self::Ios => "ios",
            Self::Web => "web",
        }
    }
}

/// Simpan token perangkat. Token yang sama milik pengguna lain dipindahkan
/// (mis. setelah logout lalu login akun berbeda di perangkat yang sama).
pub async fn simpan_token(
    pool: &PgPool,
    id: Uuid,
    personel_id: Uuid,
    token: &str,
    platform: PlatformPush,
    device_id: Option<&str>,
) -> AppResult<()> {
    const SQL: &str = r#"
        INSERT INTO personel_push_token
            (id, personel_id, token, platform, device_id, is_active, last_error)
        VALUES ($1, $2, $3, $4, $5, true, NULL)
        ON CONFLICT (token) DO UPDATE
           SET personel_id = EXCLUDED.personel_id,
               platform = EXCLUDED.platform,
               device_id = EXCLUDED.device_id,
               is_active = true,
               last_error = NULL,
               updated_at = now()
    "#;
    sqlx::query(SQL)
        .bind(id)
        .bind(personel_id)
        .bind(token)
        .bind(platform.as_str())
        .bind(device_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Nonaktifkan token milik sendiri (dipakai saat logout).
pub async fn hapus_token(pool: &PgPool, personel_id: Uuid, token: &str) -> AppResult<u64> {
    const SQL: &str = r#"
        UPDATE personel_push_token
           SET is_active = false,
               last_error = 'dihapus oleh klien'
         WHERE personel_id = $1 AND token = $2 AND is_active
    "#;
    let hasil = sqlx::query(SQL)
        .bind(personel_id)
        .bind(token)
        .execute(pool)
        .await?;
    Ok(hasil.rows_affected())
}

pub async fn token_aktif(pool: &PgPool, personel_id: Uuid) -> AppResult<Vec<String>> {
    const SQL: &str = r#"
        SELECT token
          FROM personel_push_token
         WHERE personel_id = $1 AND is_active
         ORDER BY created_at
    "#;
    Ok(sqlx::query_scalar::<_, String>(SQL)
        .bind(personel_id)
        .fetch_all(pool)
        .await?)
}

/// Tandai token tidak berlaku (mis. `UNREGISTERED`) tanpa menghapus baris.
pub async fn nonaktifkan_token(pool: &PgPool, token: &str, alasan: &str) -> AppResult<()> {
    const SQL: &str = r#"
        UPDATE personel_push_token
           SET is_active = false,
               last_error = $2,
               updated_at = now()
         WHERE token = $1
    "#;
    let ringkas: String = alasan.chars().take(500).collect();
    sqlx::query(SQL)
        .bind(token)
        .bind(ringkas)
        .execute(pool)
        .await?;
    Ok(())
}

/// Klaim slot pengiriman secara atomik. `false` berarti pengingat yang sama
/// sudah pernah diproses (idempoten).
#[allow(clippy::too_many_arguments)]
pub async fn klaim_pengiriman(
    pool: &PgPool,
    id: Uuid,
    personel_id: Uuid,
    jenis: &str,
    acuan: &str,
    judul: &str,
    body: &str,
) -> AppResult<bool> {
    const SQL: &str = r#"
        INSERT INTO push_terkirim
            (id, personel_id, jenis, acuan, judul, body, status)
        VALUES ($1, $2, $3, $4, $5, $6, 'diproses')
        ON CONFLICT (personel_id, jenis, acuan) DO NOTHING
    "#;
    let hasil = sqlx::query(SQL)
        .bind(id)
        .bind(personel_id)
        .bind(jenis)
        .bind(acuan)
        .bind(judul)
        .bind(body)
        .execute(pool)
        .await?;
    Ok(hasil.rows_affected() == 1)
}

pub async fn selesaikan_pengiriman(
    pool: &PgPool,
    id: Uuid,
    jumlah_token: i32,
    jumlah_berhasil: i32,
    status: &str,
    detail: Option<&str>,
) -> AppResult<()> {
    const SQL: &str = r#"
        UPDATE push_terkirim
           SET jumlah_token = $2,
               jumlah_berhasil = $3,
               status = $4,
               detail = $5,
               updated_at = now()
         WHERE id = $1
    "#;
    let ringkas = detail.map(|teks| teks.chars().take(1000).collect::<String>());
    sqlx::query(SQL)
        .bind(id)
        .bind(jumlah_token)
        .bind(jumlah_berhasil)
        .bind(status)
        .bind(ringkas)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn riwayat_pengiriman(
    pool: &PgPool,
    personel_id: Uuid,
) -> AppResult<Vec<serde_json::Value>> {
    const SQL: &str = r#"
        SELECT json_build_object(
                   'id', id,
                   'jenis', jenis,
                   'acuan', acuan,
                   'judul', judul,
                   'body', body,
                   'status', status,
                   'jumlah_token', jumlah_token,
                   'jumlah_berhasil', jumlah_berhasil,
                   'detail', detail,
                   'created_at', created_at
               )
          FROM push_terkirim
         WHERE personel_id = $1
         ORDER BY created_at DESC
         LIMIT 100
    "#;
    Ok(sqlx::query_scalar::<_, serde_json::Value>(SQL)
        .bind(personel_id)
        .fetch_all(pool)
        .await?)
}

// ------------------------------------------------------------------- pengingat

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct JadwalPengingatRow {
    pub personel_id: Uuid,
    pub jadwal_ph_id: Uuid,
    pub strong_point_nama: String,
    pub regu: Option<String>,
    pub tanggal: NaiveDate,
    pub jam_mulai: NaiveTime,
    pub jam_selesai: NaiveTime,
}

/// Jadwal strong point beserta anggotanya yang memiliki token push aktif.
pub async fn jadwal_personel(
    pool: &PgPool,
    dari: NaiveDate,
    sampai: NaiveDate,
) -> AppResult<Vec<JadwalPengingatRow>> {
    const SQL: &str = r#"
        SELECT jp.personel_id,
               j.id AS jadwal_ph_id,
               sp.nama AS strong_point_nama,
               j.regu,
               j.tanggal,
               j.jam_mulai,
               j.jam_selesai
          FROM jadwal_ph j
          JOIN jadwal_ph_personel jp ON jp.jadwal_ph_id = j.id
          JOIN personel p ON p.id = jp.personel_id
          JOIN strong_point sp ON sp.id = j.strong_point_id
         WHERE j.tanggal BETWEEN $1 AND $2
           AND NOT j.is_arsip
           AND p.is_active
           AND p.deleted_at IS NULL
           AND p.jenis_akun = 'personel'
           AND EXISTS (
               SELECT 1 FROM personel_push_token t
                WHERE t.personel_id = p.id AND t.is_active
           )
         ORDER BY j.tanggal, j.jam_mulai
    "#;
    Ok(sqlx::query_as::<_, JadwalPengingatRow>(SQL)
        .bind(dari)
        .bind(sampai)
        .fetch_all(pool)
        .await?)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct BelumAbsenRow {
    pub personel_id: Uuid,
    pub nama: String,
    pub jam_masuk: NaiveTime,
}

/// Personel aktif yang jam masuk satkernya jatuh pada jendela waktu dan belum
/// memiliki absensi/strong point hari ini.
#[allow(clippy::too_many_arguments)]
pub async fn orang_belum_absen(
    pool: &PgPool,
    tanggal: NaiveDate,
    iso_hari: i16,
    mulai_utc: DateTime<Utc>,
    sampai_utc: DateTime<Utc>,
) -> AppResult<Vec<BelumAbsenRow>> {
    const SQL: &str = r#"
        SELECT p.id AS personel_id, p.nama, s.jam_masuk
          FROM personel p
          JOIN satker s ON s.id = p.satker_id
         WHERE p.is_active
           AND p.deleted_at IS NULL
           AND p.jenis_akun = 'personel'
           AND s.deleted_at IS NULL
           AND s.is_active
           AND $2::smallint = ANY(s.hari_kerja)
           AND (($1::date + s.jam_masuk) AT TIME ZONE 'Asia/Makassar') > $3
           AND (($1::date + s.jam_masuk) AT TIME ZONE 'Asia/Makassar') <= $4
           AND NOT EXISTS (
               SELECT 1 FROM absensi a
                WHERE a.personel_id = p.id AND a.tanggal = $1
           )
           AND NOT EXISTS (
               SELECT 1 FROM absensi_ph ap
                 JOIN jadwal_ph j ON j.id = ap.jadwal_ph_id
                WHERE ap.personel_id = p.id AND j.tanggal = $1
           )
           AND NOT EXISTS (
               SELECT 1 FROM hari_libur h
                WHERE h.is_active
                  AND h.tanggal = $1
                  AND (h.satker_id IS NULL OR h.satker_id = s.id)
           )
           AND EXISTS (
               SELECT 1 FROM personel_push_token t
                WHERE t.personel_id = p.id AND t.is_active
           )
         ORDER BY p.nama
    "#;
    Ok(sqlx::query_as::<_, BelumAbsenRow>(SQL)
        .bind(tanggal)
        .bind(iso_hari)
        .bind(mulai_utc)
        .bind(sampai_utc)
        .fetch_all(pool)
        .await?)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AbsensiTerbukaRow {
    pub id: Uuid,
    pub grup_id: Uuid,
    pub personel_id: Uuid,
    pub tanggal: NaiveDate,
    pub status_kehadiran: StatusKehadiran,
    pub piket_jenis: Option<PiketJenis>,
    pub captured_at: DateTime<Utc>,
    pub jam: NaiveTime,
    pub jam_pulang: NaiveTime,
    pub jam_pulang_sabtu: Option<NaiveTime>,
}

/// Check-in yang belum memiliki check-out (untuk pengingat check-out dan piket).
pub async fn absensi_terbuka(
    pool: &PgPool,
    tanggal_min: NaiveDate,
    tanggal_maks: NaiveDate,
) -> AppResult<Vec<AbsensiTerbukaRow>> {
    const SQL: &str = r#"
        SELECT m.id,
               coalesce(m.grup_id, m.id) AS grup_id,
               m.personel_id,
               m.tanggal,
               m.status_kehadiran,
               m.piket_jenis,
               m.captured_at,
               m.jam,
               s.jam_pulang,
               s.jam_pulang_sabtu
          FROM absensi m
          JOIN personel p ON p.id = m.personel_id
          JOIN satker s ON s.id = p.satker_id
         WHERE m.jenis = 'masuk'
           AND m.status_kehadiran IN ('dinas_kantor', 'dinas_luar', 'piket', 'operasi')
           AND NOT (m.status_kehadiran = 'piket' AND m.piket_jenis = 'bebas')
           AND m.tanggal BETWEEN $1 AND $2
           AND p.is_active
           AND p.deleted_at IS NULL
           AND p.jenis_akun = 'personel'
           AND s.deleted_at IS NULL
           AND NOT EXISTS (
               SELECT 1 FROM absensi x
                WHERE x.personel_id = m.personel_id
                  AND x.jenis = 'pulang'
                  AND coalesce(x.grup_id, x.id) = coalesce(m.grup_id, m.id)
           )
           AND EXISTS (
               SELECT 1 FROM personel_push_token t
                WHERE t.personel_id = p.id AND t.is_active
           )
         ORDER BY m.captured_at
    "#;
    Ok(sqlx::query_as::<_, AbsensiTerbukaRow>(SQL)
        .bind(tanggal_min)
        .bind(tanggal_maks)
        .fetch_all(pool)
        .await?)
}
