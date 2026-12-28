//! Repositori Aplikasi Robot Absensi.
//!
//! Semua tabel khusus robot (`robot_personel`, `robot_foto_wajah`,
//! `robot_jadwal`, `robot_aksi`) dikelola di sini. Tabel absensi tetap
//! memakai skema yang sudah ada agar laporan dashboard langsung memuat hasilnya.

use std::collections::HashMap;

use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde_json::Value as JsonValue;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::enums::{AbsensiJenis, PiketJenis, StatusKehadiran};
use crate::error::{AppError, AppResult};
use crate::repo::absensi::AbsensiRow;
use crate::repo::ph::{JadwalPhRow, StrongPointRow};

// -------------------------------------------------------------------- personel

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RobotPersonelRow {
    pub personel_id: Uuid,
    pub aktif: bool,
    pub jam_masuk_mulai: NaiveTime,
    pub jam_masuk_selesai: NaiveTime,
    pub jam_pulang_mulai: NaiveTime,
    pub jam_pulang_selesai: NaiveTime,
    /// Kanal yang dicatat pada `absensi`/`absensi_ph` (`android` atau `ios`).
    pub kanal_absensi: String,
    pub dibuat_oleh: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub nrp: Option<String>,
    pub nama: String,
    pub pangkat: String,
    pub jabatan: String,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub personel_aktif: bool,
    pub sedang_pendidikan: bool,
}

const SELECT_PERSONEL: &str = r#"
    SELECT rp.personel_id, rp.aktif,
           rp.jam_masuk_mulai, rp.jam_masuk_selesai,
           rp.jam_pulang_mulai, rp.jam_pulang_selesai,
           rp.kanal_absensi,
           rp.dibuat_oleh, rp.created_at, rp.updated_at,
           p.nrp, p.nama, p.pangkat, p.jabatan, p.satker_id,
           s.nama AS satker_nama, p.is_active AS personel_aktif,
           p.sedang_pendidikan
      FROM robot_personel rp
      JOIN personel p ON p.id = rp.personel_id
      JOIN satker s ON s.id = p.satker_id
"#;

pub async fn list_personel(
    pool: &PgPool,
    q: Option<&str>,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<RobotPersonelRow>, i64)> {
    let sql = format!(
        "{SELECT_PERSONEL}
         WHERE p.deleted_at IS NULL
           AND (
               $1::text IS NULL
               OR p.nama ILIKE '%' || $1 || '%'
               OR p.nrp ILIKE '%' || $1 || '%'
               OR s.nama ILIKE '%' || $1 || '%'
           )
         ORDER BY p.nama
         LIMIT $2 OFFSET $3"
    );
    let rows = sqlx::query_as::<_, RobotPersonelRow>(sqlx::AssertSqlSafe(sql.as_str()))
        .bind(q)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let count_sql = r#"
        SELECT count(*)
          FROM robot_personel rp
          JOIN personel p ON p.id = rp.personel_id
          JOIN satker s ON s.id = p.satker_id
         WHERE p.deleted_at IS NULL
           AND (
               $1::text IS NULL
               OR p.nama ILIKE '%' || $1 || '%'
               OR p.nrp ILIKE '%' || $1 || '%'
               OR s.nama ILIKE '%' || $1 || '%'
           )
    "#;
    let total: i64 = sqlx::query_scalar(count_sql)
        .bind(q)
        .fetch_one(pool)
        .await?;
    Ok((rows, total))
}

pub async fn find_personel(
    pool: &PgPool,
    personel_id: Uuid,
) -> AppResult<Option<RobotPersonelRow>> {
    let sql = format!("{SELECT_PERSONEL} WHERE rp.personel_id = $1");
    Ok(
        sqlx::query_as::<_, RobotPersonelRow>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(personel_id)
            .fetch_optional(pool)
            .await?,
    )
}

pub async fn list_aktif_scheduler(pool: &PgPool) -> AppResult<Vec<RobotPersonelRow>> {
    let sql = format!(
        "{SELECT_PERSONEL}
         WHERE rp.aktif
           AND p.is_active
           AND p.deleted_at IS NULL
           AND p.jenis_akun = 'personel'
         ORDER BY p.nama"
    );
    Ok(
        sqlx::query_as::<_, RobotPersonelRow>(sqlx::AssertSqlSafe(sql.as_str()))
            .fetch_all(pool)
            .await?,
    )
}

pub async fn tambah_personel(
    pool: &PgPool,
    personel_id: Uuid,
    dibuat_oleh: Uuid,
) -> AppResult<bool> {
    let hasil = sqlx::query(
        "INSERT INTO robot_personel (personel_id, dibuat_oleh)
         VALUES ($1, $2)
         ON CONFLICT (personel_id) DO NOTHING",
    )
    .bind(personel_id)
    .bind(dibuat_oleh)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected() > 0)
}

#[allow(clippy::too_many_arguments)]
pub async fn update_personel(
    pool: &PgPool,
    personel_id: Uuid,
    aktif: bool,
    jam_masuk_mulai: NaiveTime,
    jam_masuk_selesai: NaiveTime,
    jam_pulang_mulai: NaiveTime,
    jam_pulang_selesai: NaiveTime,
    kanal_absensi: &str,
) -> AppResult<bool> {
    let hasil = sqlx::query(
        "UPDATE robot_personel
            SET aktif = $2,
                jam_masuk_mulai = $3,
                jam_masuk_selesai = $4,
                jam_pulang_mulai = $5,
                jam_pulang_selesai = $6,
                kanal_absensi = $7
          WHERE personel_id = $1",
    )
    .bind(personel_id)
    .bind(aktif)
    .bind(jam_masuk_mulai)
    .bind(jam_masuk_selesai)
    .bind(jam_pulang_mulai)
    .bind(jam_pulang_selesai)
    .bind(kanal_absensi)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected() > 0)
}

/// Penanda internal baris yang dibuat Robot Absensi (tidak ditampilkan di laporan).
pub async fn absensi_dibuat_robot(pool: &PgPool, absensi_id: Uuid) -> AppResult<bool> {
    let device =
        sqlx::query_scalar::<_, Option<String>>("SELECT device_id FROM absensi WHERE id = $1")
            .bind(absensi_id)
            .fetch_optional(pool)
            .await?
            .flatten();
    Ok(device.as_deref() == Some("robot"))
}

/// Apakah pada tanggal tersebut sudah ada absensi manual / dari halaman Kelola
/// Absensi Robot (bukan hasil eksekusi penjadwal robot).
pub async fn ada_absensi_manual_tanggal(
    pool: &PgPool,
    personel_id: Uuid,
    tanggal: NaiveDate,
) -> AppResult<bool> {
    const SQL: &str = r#"
        SELECT EXISTS (
            SELECT 1
              FROM absensi a
             WHERE a.personel_id = $1
               AND a.tanggal = $2
               AND NOT EXISTS (
                   SELECT 1 FROM robot_aksi ra WHERE ra.absensi_id = a.id
               )
        ) OR EXISTS (
            SELECT 1
              FROM absensi_ph ap
              JOIN jadwal_ph jp ON jp.id = ap.jadwal_ph_id
             WHERE ap.personel_id = $1
               AND jp.tanggal = $2
               AND NOT EXISTS (
                   SELECT 1 FROM robot_aksi ra WHERE ra.absensi_ph_id = ap.id
               )
        )
    "#;
    Ok(sqlx::query_scalar::<_, bool>(SQL)
        .bind(personel_id)
        .bind(tanggal)
        .fetch_one(pool)
        .await?)
}

pub async fn hapus_personel(pool: &PgPool, personel_id: Uuid) -> AppResult<bool> {
    let hasil = sqlx::query("DELETE FROM robot_personel WHERE personel_id = $1")
        .bind(personel_id)
        .execute(pool)
        .await?;
    Ok(hasil.rows_affected() > 0)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PersonelTersediaRow {
    pub id: Uuid,
    pub nrp: Option<String>,
    pub nama: String,
    pub pangkat: String,
    pub jabatan: String,
    pub satker_id: Uuid,
    pub satker_nama: String,
}

pub async fn list_tersedia(
    pool: &PgPool,
    q: Option<&str>,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<PersonelTersediaRow>, i64)> {
    const SQL: &str = r#"
        SELECT p.id, p.nrp, p.nama, p.pangkat, p.jabatan, p.satker_id,
               s.nama AS satker_nama
          FROM personel p
          JOIN satker s ON s.id = p.satker_id
         WHERE p.deleted_at IS NULL
           AND p.jenis_akun = 'personel'
           AND p.is_active
           AND NOT EXISTS (
               SELECT 1 FROM robot_personel rp WHERE rp.personel_id = p.id
           )
           AND (
               $1::text IS NULL
               OR p.nama ILIKE '%' || $1 || '%'
               OR p.nrp ILIKE '%' || $1 || '%'
               OR s.nama ILIKE '%' || $1 || '%'
           )
         ORDER BY p.nama
         LIMIT $2 OFFSET $3
    "#;
    let rows = sqlx::query_as::<_, PersonelTersediaRow>(SQL)
        .bind(q)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    const COUNT: &str = r#"
        SELECT count(*)
          FROM personel p
          JOIN satker s ON s.id = p.satker_id
         WHERE p.deleted_at IS NULL
           AND p.jenis_akun = 'personel'
           AND p.is_active
           AND NOT EXISTS (
               SELECT 1 FROM robot_personel rp WHERE rp.personel_id = p.id
           )
           AND (
               $1::text IS NULL
               OR p.nama ILIKE '%' || $1 || '%'
               OR p.nrp ILIKE '%' || $1 || '%'
               OR s.nama ILIKE '%' || $1 || '%'
           )
    "#;
    let total: i64 = sqlx::query_scalar(COUNT).bind(q).fetch_one(pool).await?;
    Ok((rows, total))
}

// ---------------------------------------------------------------- foto wajah

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RobotFotoRow {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub foto_path: String,
    pub nama_berkas: Option<String>,
    pub created_at: DateTime<Utc>,
}

pub async fn list_foto(pool: &PgPool, personel_id: Uuid) -> AppResult<Vec<RobotFotoRow>> {
    Ok(sqlx::query_as::<_, RobotFotoRow>(
        "SELECT id, personel_id, foto_path, nama_berkas, created_at
           FROM robot_foto_wajah
          WHERE personel_id = $1
          ORDER BY created_at DESC, id DESC",
    )
    .bind(personel_id)
    .fetch_all(pool)
    .await?)
}

pub async fn count_foto(pool: &PgPool, personel_id: Uuid) -> AppResult<i64> {
    Ok(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM robot_foto_wajah WHERE personel_id = $1",
        )
        .bind(personel_id)
        .fetch_one(pool)
        .await?,
    )
}

pub async fn jumlah_foto_per_personel(
    pool: &PgPool,
    personel_ids: &[Uuid],
) -> AppResult<HashMap<Uuid, i64>> {
    const SQL: &str = r#"
        SELECT personel_id, count(*)::bigint
          FROM robot_foto_wajah
         WHERE personel_id = ANY($1::uuid[])
         GROUP BY personel_id
    "#;
    let rows = sqlx::query_as::<_, (Uuid, i64)>(SQL)
        .bind(personel_ids)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().collect())
}

pub async fn satu_foto_per_personel(
    pool: &PgPool,
    personel_ids: &[Uuid],
) -> AppResult<HashMap<Uuid, String>> {
    const SQL: &str = r#"
        SELECT DISTINCT ON (personel_id) personel_id, foto_path
          FROM robot_foto_wajah
         WHERE personel_id = ANY($1::uuid[])
         ORDER BY personel_id, created_at ASC, id ASC
    "#;
    let rows = sqlx::query_as::<_, (Uuid, String)>(SQL)
        .bind(personel_ids)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().collect())
}

pub async fn tambah_foto(
    pool: &PgPool,
    id: Uuid,
    personel_id: Uuid,
    foto_path: &str,
    nama_berkas: Option<&str>,
    dibuat_oleh: Uuid,
) -> AppResult<RobotFotoRow> {
    Ok(sqlx::query_as::<_, RobotFotoRow>(
        "INSERT INTO robot_foto_wajah
             (id, personel_id, foto_path, nama_berkas, dibuat_oleh)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, personel_id, foto_path, nama_berkas, created_at",
    )
    .bind(id)
    .bind(personel_id)
    .bind(foto_path)
    .bind(nama_berkas)
    .bind(dibuat_oleh)
    .fetch_one(pool)
    .await?)
}

pub async fn find_foto(pool: &PgPool, id: Uuid) -> AppResult<Option<RobotFotoRow>> {
    Ok(sqlx::query_as::<_, RobotFotoRow>(
        "SELECT id, personel_id, foto_path, nama_berkas, created_at
           FROM robot_foto_wajah
          WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?)
}

pub async fn hapus_foto(pool: &PgPool, id: Uuid) -> AppResult<Option<RobotFotoRow>> {
    Ok(sqlx::query_as::<_, RobotFotoRow>(
        "DELETE FROM robot_foto_wajah
          WHERE id = $1
         RETURNING id, personel_id, foto_path, nama_berkas, created_at",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?)
}

// -------------------------------------------------------------------- jadwal

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RobotJadwalRow {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub personel_nama: String,
    pub personel_nrp: Option<String>,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub tanggal: NaiveDate,
    pub status: StatusKehadiran,
    pub jam_mulai: Option<NaiveTime>,
    pub jam_selesai: Option<NaiveTime>,
    pub strong_point_id: Option<Uuid>,
    pub strong_point_nama: Option<String>,
    pub titik_operasi_id: Option<Uuid>,
    pub titik_operasi_nama: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub jadwal_ph_id: Option<Uuid>,
    pub catatan: Option<String>,
    pub dibuat_oleh: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const SELECT_JADWAL: &str = r#"
    SELECT rj.id, rj.personel_id, p.nama AS personel_nama, p.nrp AS personel_nrp,
           p.satker_id, s.nama AS satker_nama,
           rj.tanggal, rj.status, rj.jam_mulai, rj.jam_selesai,
           rj.strong_point_id, sp.nama AS strong_point_nama,
           rj.titik_operasi_id, to2.nama AS titik_operasi_nama,
           rj.latitude::float8 AS latitude,
           rj.longitude::float8 AS longitude,
           rj.jadwal_ph_id, rj.catatan, rj.dibuat_oleh,
           rj.created_at, rj.updated_at
      FROM robot_jadwal rj
      JOIN personel p ON p.id = rj.personel_id
      JOIN satker s ON s.id = p.satker_id
      LEFT JOIN strong_point sp ON sp.id = rj.strong_point_id
      LEFT JOIN titik_operasi to2
             ON to2.id = rj.titik_operasi_id AND to2.deleted_at IS NULL
"#;

pub async fn list_jadwal(
    pool: &PgPool,
    personel_id: Option<Uuid>,
    dari: NaiveDate,
    sampai: NaiveDate,
) -> AppResult<Vec<RobotJadwalRow>> {
    let sql = format!(
        "{SELECT_JADWAL}
         WHERE rj.tanggal BETWEEN $2 AND $3
           AND ($1::uuid IS NULL OR rj.personel_id = $1)
         ORDER BY rj.tanggal, rj.jam_mulai NULLS LAST, p.nama"
    );
    Ok(
        sqlx::query_as::<_, RobotJadwalRow>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(personel_id)
            .bind(dari)
            .bind(sampai)
            .fetch_all(pool)
            .await?,
    )
}

pub async fn list_jadwal_tanggal(
    pool: &PgPool,
    personel_id: Uuid,
    tanggal: NaiveDate,
) -> AppResult<Vec<RobotJadwalRow>> {
    list_jadwal(pool, Some(personel_id), tanggal, tanggal).await
}

pub async fn find_jadwal(pool: &PgPool, id: Uuid) -> AppResult<Option<RobotJadwalRow>> {
    let sql = format!("{SELECT_JADWAL} WHERE rj.id = $1");
    Ok(
        sqlx::query_as::<_, RobotJadwalRow>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(id)
            .fetch_optional(pool)
            .await?,
    )
}

pub struct RobotJadwalBaru<'a> {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub tanggal: NaiveDate,
    pub status: StatusKehadiran,
    pub jam_mulai: Option<NaiveTime>,
    pub jam_selesai: Option<NaiveTime>,
    pub strong_point_id: Option<Uuid>,
    pub titik_operasi_id: Option<Uuid>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub jadwal_ph_id: Option<Uuid>,
    pub catatan: Option<&'a str>,
    pub dibuat_oleh: Uuid,
}

pub async fn tambah_jadwal(pool: &PgPool, data: &RobotJadwalBaru<'_>) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO robot_jadwal (
             id, personel_id, tanggal, status, jam_mulai, jam_selesai,
             strong_point_id, titik_operasi_id, latitude, longitude,
             jadwal_ph_id, catatan, dibuat_oleh
         )
         VALUES (
             $1, $2, $3, $4, $5, $6, $7, $8,
             $9::float8::numeric, $10::float8::numeric, $11, $12, $13
         )",
    )
    .bind(data.id)
    .bind(data.personel_id)
    .bind(data.tanggal)
    .bind(data.status)
    .bind(data.jam_mulai)
    .bind(data.jam_selesai)
    .bind(data.strong_point_id)
    .bind(data.titik_operasi_id)
    .bind(data.latitude)
    .bind(data.longitude)
    .bind(data.jadwal_ph_id)
    .bind(data.catatan)
    .bind(data.dibuat_oleh)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn update_jadwal(pool: &PgPool, id: Uuid, data: &RobotJadwalBaru<'_>) -> AppResult<bool> {
    let hasil = sqlx::query(
        "UPDATE robot_jadwal
            SET tanggal = $2,
                status = $3,
                jam_mulai = $4,
                jam_selesai = $5,
                strong_point_id = $6,
                titik_operasi_id = $7,
                latitude = $8::float8::numeric,
                longitude = $9::float8::numeric,
                jadwal_ph_id = $10,
                catatan = $11
          WHERE id = $1",
    )
    .bind(id)
    .bind(data.tanggal)
    .bind(data.status)
    .bind(data.jam_mulai)
    .bind(data.jam_selesai)
    .bind(data.strong_point_id)
    .bind(data.titik_operasi_id)
    .bind(data.latitude)
    .bind(data.longitude)
    .bind(data.jadwal_ph_id)
    .bind(data.catatan)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected() > 0)
}

pub async fn hapus_jadwal(pool: &PgPool, id: Uuid) -> AppResult<bool> {
    let hasil = sqlx::query("DELETE FROM robot_jadwal WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(hasil.rows_affected() > 0)
}

pub async fn set_jadwal_ph_id(
    pool: &PgPool,
    id: Uuid,
    jadwal_ph_id: Option<Uuid>,
) -> AppResult<()> {
    sqlx::query("UPDATE robot_jadwal SET jadwal_ph_id = $2 WHERE id = $1")
        .bind(id)
        .bind(jadwal_ph_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_penempatan(pool: &PgPool, personel_id: Uuid) -> AppResult<Vec<StrongPointRow>> {
    const SQL: &str = r#"
        SELECT sp.id, sp.satker_id, sp.nama, sp.alamat,
               sp.latitude::float8 AS latitude,
               sp.longitude::float8 AS longitude,
               sp.radius_m, sp.is_active
          FROM penempatan_ph pp
          JOIN strong_point sp ON sp.id = pp.strong_point_id
         WHERE pp.personel_id = $1
           AND sp.deleted_at IS NULL
         ORDER BY sp.nama
    "#;
    Ok(sqlx::query_as::<_, StrongPointRow>(SQL)
        .bind(personel_id)
        .fetch_all(pool)
        .await?)
}

// ------------------------------------------------------------------- PH helper

pub async fn cari_jadwal_ph_untuk(
    pool: &PgPool,
    strong_point_id: Uuid,
    tanggal: NaiveDate,
    sesi: &str,
) -> AppResult<Option<JadwalPhRow>> {
    const SQL: &str = r#"
        SELECT j.id, j.satker_id, j.strong_point_id, sp.nama AS strong_point_nama,
               j.tanggal, j.jam_mulai, j.jam_selesai, j.sesi, j.regu, j.catatan,
               j.disalin_dari_bulan, j.sesuai_penempatan,
               (SELECT count(*) FROM jadwal_ph_personel x WHERE x.jadwal_ph_id = j.id)
                   AS jumlah_personel
          FROM jadwal_ph j
          JOIN strong_point sp ON sp.id = j.strong_point_id
         WHERE j.strong_point_id = $1
           AND j.tanggal = $2
           AND j.sesi = $3
           AND NOT j.is_arsip
         ORDER BY j.created_at, j.id
         LIMIT 1
    "#;
    Ok(sqlx::query_as::<_, JadwalPhRow>(SQL)
        .bind(strong_point_id)
        .bind(tanggal)
        .bind(sesi)
        .fetch_optional(pool)
        .await?)
}

pub async fn find_jadwal_ph(pool: &PgPool, id: Uuid) -> AppResult<Option<JadwalPhRow>> {
    const SQL: &str = r#"
        SELECT j.id, j.satker_id, j.strong_point_id, sp.nama AS strong_point_nama,
               j.tanggal, j.jam_mulai, j.jam_selesai, j.sesi, j.regu, j.catatan,
               j.disalin_dari_bulan, j.sesuai_penempatan,
               (SELECT count(*) FROM jadwal_ph_personel x WHERE x.jadwal_ph_id = j.id)
                   AS jumlah_personel
          FROM jadwal_ph j
          JOIN strong_point sp ON sp.id = j.strong_point_id
         WHERE j.id = $1 AND NOT j.is_arsip
    "#;
    Ok(sqlx::query_as::<_, JadwalPhRow>(SQL)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub async fn count_absensi_ph_jadwal(pool: &PgPool, jadwal_ph_id: Uuid) -> AppResult<i64> {
    Ok(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM absensi_ph WHERE jadwal_ph_id = $1")
            .bind(jadwal_ph_id)
            .fetch_one(pool)
            .await?,
    )
}

pub async fn count_absensi_ph_jadwal_personel(
    pool: &PgPool,
    jadwal_ph_id: Uuid,
    personel_id: Uuid,
) -> AppResult<i64> {
    Ok(sqlx::query_scalar::<_, i64>(
        "SELECT count(*) FROM absensi_ph WHERE jadwal_ph_id = $1 AND personel_id = $2",
    )
    .bind(jadwal_ph_id)
    .bind(personel_id)
    .fetch_one(pool)
    .await?)
}

#[allow(clippy::too_many_arguments)]
pub async fn update_jadwal_ph(
    pool: &PgPool,
    id: Uuid,
    satker_id: Uuid,
    strong_point_id: Uuid,
    tanggal: NaiveDate,
    jam_mulai: NaiveTime,
    jam_selesai: NaiveTime,
    sesi: &str,
    catatan: Option<&str>,
) -> AppResult<bool> {
    let hasil = sqlx::query(
        "UPDATE jadwal_ph
            SET satker_id = $2,
                strong_point_id = $3,
                tanggal = $4,
                jam_mulai = $5,
                jam_selesai = $6,
                sesi = $7,
                catatan = COALESCE($8, catatan)
          WHERE id = $1 AND NOT is_arsip",
    )
    .bind(id)
    .bind(satker_id)
    .bind(strong_point_id)
    .bind(tanggal)
    .bind(jam_mulai)
    .bind(jam_selesai)
    .bind(sesi)
    .bind(catatan)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected() > 0)
}

pub async fn hapus_personel_jadwal_ph(
    pool: &PgPool,
    jadwal_ph_id: Uuid,
    personel_id: Uuid,
) -> AppResult<()> {
    sqlx::query("DELETE FROM jadwal_ph_personel WHERE jadwal_ph_id = $1 AND personel_id = $2")
        .bind(jadwal_ph_id)
        .bind(personel_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn hapus_jadwal_ph_kosong(pool: &PgPool, jadwal_ph_id: Uuid) -> AppResult<()> {
    sqlx::query(
        "DELETE FROM jadwal_ph j
          WHERE j.id = $1
            AND NOT EXISTS (SELECT 1 FROM absensi_ph ap WHERE ap.jadwal_ph_id = j.id)
            AND NOT EXISTS (SELECT 1 FROM jadwal_ph_personel jp WHERE jp.jadwal_ph_id = j.id)",
    )
    .bind(jadwal_ph_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn ada_personel_jadwal_ph(
    pool: &PgPool,
    jadwal_ph_id: Uuid,
    personel_id: Uuid,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (
             SELECT 1 FROM jadwal_ph_personel
              WHERE jadwal_ph_id = $1 AND personel_id = $2
         )",
    )
    .bind(jadwal_ph_id)
    .bind(personel_id)
    .fetch_one(pool)
    .await?)
}

pub async fn tambah_personel_jadwal_ph(
    pool: &PgPool,
    jadwal_ph_id: Uuid,
    personel_id: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO jadwal_ph_personel (jadwal_ph_id, personel_id)
         VALUES ($1, $2)
         ON CONFLICT (jadwal_ph_id, personel_id) DO NOTHING",
    )
    .bind(jadwal_ph_id)
    .bind(personel_id)
    .execute(pool)
    .await?;
    Ok(())
}

// -------------------------------------------------------------- rencana aksi

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RobotAksiRow {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub tanggal: NaiveDate,
    pub sesi_key: String,
    pub jadwal_id: Option<Uuid>,
    pub sumber: String,
    pub status: StatusKehadiran,
    pub jenis: AbsensiJenis,
    pub rencana_at: DateTime<Utc>,
    pub dijalankan_at: Option<DateTime<Utc>>,
    pub hasil: String,
    pub pesan: Option<String>,
    pub absensi_id: Option<Uuid>,
    pub absensi_ph_id: Option<Uuid>,
    pub data: JsonValue,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewRobotAksi<'a> {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub tanggal: NaiveDate,
    pub sesi_key: &'a str,
    pub jadwal_id: Option<Uuid>,
    pub sumber: &'a str,
    pub status: StatusKehadiran,
    pub jenis: AbsensiJenis,
    pub rencana_at: DateTime<Utc>,
    pub data: JsonValue,
}

pub async fn tambah_rencana(pool: &PgPool, data: &NewRobotAksi<'_>) -> AppResult<bool> {
    let hasil = sqlx::query(
        "INSERT INTO robot_aksi (
             id, personel_id, tanggal, sesi_key, jadwal_id, sumber,
             status, jenis, rencana_at, data
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         ON CONFLICT (personel_id, tanggal, sesi_key) DO NOTHING",
    )
    .bind(data.id)
    .bind(data.personel_id)
    .bind(data.tanggal)
    .bind(data.sesi_key)
    .bind(data.jadwal_id)
    .bind(data.sumber)
    .bind(data.status)
    .bind(data.jenis)
    .bind(data.rencana_at)
    .bind(&data.data)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected() > 0)
}

pub async fn list_rencana_tanggal(
    pool: &PgPool,
    personel_id: Uuid,
    tanggal: NaiveDate,
) -> AppResult<Vec<RobotAksiRow>> {
    Ok(sqlx::query_as::<_, RobotAksiRow>(
        "SELECT id, personel_id, tanggal, sesi_key, jadwal_id, sumber,
                status, jenis, rencana_at, dijalankan_at, hasil, pesan,
                absensi_id, absensi_ph_id, data, created_at, updated_at
           FROM robot_aksi
          WHERE personel_id = $1 AND tanggal = $2
          ORDER BY rencana_at, id",
    )
    .bind(personel_id)
    .bind(tanggal)
    .fetch_all(pool)
    .await?)
}

pub async fn hapus_rencana_menunggu(
    pool: &PgPool,
    personel_id: Uuid,
    tanggal: NaiveDate,
) -> AppResult<u64> {
    let hasil = sqlx::query(
        "DELETE FROM robot_aksi
          WHERE personel_id = $1 AND tanggal = $2 AND hasil = 'menunggu'",
    )
    .bind(personel_id)
    .bind(tanggal)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected())
}

pub async fn hapus_rencana_menunggu_mulai(
    pool: &PgPool,
    personel_id: Uuid,
    dari_tanggal: NaiveDate,
) -> AppResult<u64> {
    let hasil = sqlx::query(
        "DELETE FROM robot_aksi
          WHERE personel_id = $1 AND tanggal >= $2 AND hasil = 'menunggu'",
    )
    .bind(personel_id)
    .bind(dari_tanggal)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected())
}

/// Hapus rencana yang gagal karena prasyarat belum tersedia (foto/titik) agar
/// dapat dibuat ulang setelah pengguna melengkapi prasyaratnya.
pub async fn hapus_rencana_gagal_prasyarat(
    pool: &PgPool,
    personel_id: Uuid,
    tanggal: NaiveDate,
) -> AppResult<u64> {
    let hasil = sqlx::query(
        "DELETE FROM robot_aksi
          WHERE personel_id = $1
            AND tanggal = $2
            AND hasil = 'gagal'
            AND (
                data ? 'gagal_prasyarat'
                OR pesan ILIKE '%foto wajah robot belum diunggah%'
                OR pesan ILIKE '%titik dinas kantor%belum tersedia%'
                OR pesan ILIKE '%titik strong point%tidak ditemukan%'
            )",
    )
    .bind(personel_id)
    .bind(tanggal)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected())
}

pub async fn tandai_rencana_terlewat(
    pool: &PgPool,
    sebelum_tanggal: NaiveDate,
    sekarang: DateTime<Utc>,
) -> AppResult<u64> {
    let hasil = sqlx::query(
        "UPDATE robot_aksi
            SET hasil = 'dilewati',
                pesan = 'Terlewat karena tanggal rencana sudah berlalu',
                dijalankan_at = COALESCE(dijalankan_at, $2)
          WHERE hasil = 'menunggu' AND tanggal < $1",
    )
    .bind(sebelum_tanggal)
    .bind(sekarang)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected())
}

pub async fn list_rencana_due(
    pool: &PgPool,
    hari_ini: NaiveDate,
    sekarang: DateTime<Utc>,
) -> AppResult<Vec<RobotAksiRow>> {
    Ok(sqlx::query_as::<_, RobotAksiRow>(
        "SELECT id, personel_id, tanggal, sesi_key, jadwal_id, sumber,
                status, jenis, rencana_at, dijalankan_at, hasil, pesan,
                absensi_id, absensi_ph_id, data, created_at, updated_at
           FROM robot_aksi
          WHERE tanggal = $1
            AND hasil = 'menunggu'
            AND rencana_at <= $2
          ORDER BY rencana_at, id
          LIMIT 200",
    )
    .bind(hari_ini)
    .bind(sekarang)
    .fetch_all(pool)
    .await?)
}

pub async fn klaim_rencana(pool: &PgPool, id: Uuid, sekarang: DateTime<Utc>) -> AppResult<bool> {
    let hasil = sqlx::query(
        "UPDATE robot_aksi
            SET hasil = 'berjalan',
                dijalankan_at = $2
          WHERE id = $1 AND hasil = 'menunggu'",
    )
    .bind(id)
    .bind(sekarang)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected() > 0)
}

pub async fn selesai_rencana(
    pool: &PgPool,
    id: Uuid,
    hasil: &str,
    pesan: Option<&str>,
    absensi_id: Option<Uuid>,
    absensi_ph_id: Option<Uuid>,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE robot_aksi
            SET hasil = $2,
                pesan = $3,
                absensi_id = COALESCE($4, absensi_id),
                absensi_ph_id = COALESCE($5, absensi_ph_id),
                dijalankan_at = COALESCE(dijalankan_at, now())
          WHERE id = $1",
    )
    .bind(id)
    .bind(hasil)
    .bind(pesan)
    .bind(absensi_id)
    .bind(absensi_ph_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn reset_rencana_berjalan(pool: &PgPool) -> AppResult<u64> {
    let hasil = sqlx::query(
        "UPDATE robot_aksi
            SET hasil = 'menunggu', dijalankan_at = NULL
          WHERE hasil = 'berjalan'",
    )
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected())
}

pub async fn cari_rencana_berhasil(
    pool: &PgPool,
    personel_id: Uuid,
    tanggal: NaiveDate,
    sesi_key: &str,
) -> AppResult<Option<RobotAksiRow>> {
    Ok(sqlx::query_as::<_, RobotAksiRow>(
        "SELECT id, personel_id, tanggal, sesi_key, jadwal_id, sumber,
                status, jenis, rencana_at, dijalankan_at, hasil, pesan,
                absensi_id, absensi_ph_id, data, created_at, updated_at
           FROM robot_aksi
          WHERE personel_id = $1 AND tanggal = $2 AND sesi_key = $3
            AND hasil = 'berhasil'
          LIMIT 1",
    )
    .bind(personel_id)
    .bind(tanggal)
    .bind(sesi_key)
    .fetch_optional(pool)
    .await?)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RobotAktivitasRow {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub personel_nama: String,
    pub personel_nrp: Option<String>,
    pub satker_nama: String,
    pub tanggal: NaiveDate,
    pub sesi_key: String,
    pub sumber: String,
    pub status: StatusKehadiran,
    pub jenis: AbsensiJenis,
    pub rencana_at: DateTime<Utc>,
    pub dijalankan_at: Option<DateTime<Utc>>,
    pub hasil: String,
    pub pesan: Option<String>,
    pub data: JsonValue,
}

pub async fn list_aktivitas(
    pool: &PgPool,
    tanggal: Option<NaiveDate>,
    personel_id: Option<Uuid>,
    limit: i64,
) -> AppResult<Vec<RobotAktivitasRow>> {
    const SQL: &str = r#"
        SELECT ra.id, ra.personel_id, p.nama AS personel_nama, p.nrp AS personel_nrp,
               s.nama AS satker_nama, ra.tanggal, ra.sesi_key, ra.sumber,
               ra.status, ra.jenis, ra.rencana_at, ra.dijalankan_at,
               ra.hasil, ra.pesan, ra.data
          FROM robot_aksi ra
          JOIN personel p ON p.id = ra.personel_id
          JOIN satker s ON s.id = p.satker_id
         WHERE ($1::date IS NULL OR ra.tanggal = $1)
           AND ($2::uuid IS NULL OR ra.personel_id = $2)
         ORDER BY ra.tanggal DESC, ra.rencana_at DESC, ra.id DESC
         LIMIT $3
    "#;
    Ok(sqlx::query_as::<_, RobotAktivitasRow>(SQL)
        .bind(tanggal)
        .bind(personel_id)
        .bind(limit)
        .fetch_all(pool)
        .await?)
}

// ------------------------------------------------------------------ ringkasan

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RingkasanRobotRow {
    pub anggota: i64,
    pub anggota_aktif: i64,
    pub jadwal_hari_ini: i64,
    pub rencana: i64,
    pub berhasil: i64,
    pub gagal: i64,
    pub dilewati: i64,
    pub menunggu: i64,
}

pub async fn ringkasan(pool: &PgPool, tanggal: NaiveDate) -> AppResult<RingkasanRobotRow> {
    const SQL: &str = r#"
        SELECT
            (SELECT count(*) FROM robot_personel)::bigint AS anggota,
            (SELECT count(*) FROM robot_personel WHERE aktif)::bigint AS anggota_aktif,
            (SELECT count(*) FROM robot_jadwal WHERE tanggal = $1)::bigint AS jadwal_hari_ini,
            (SELECT count(*) FROM robot_aksi WHERE tanggal = $1)::bigint AS rencana,
            (SELECT count(*) FROM robot_aksi WHERE tanggal = $1 AND hasil = 'berhasil')::bigint AS berhasil,
            (SELECT count(*) FROM robot_aksi WHERE tanggal = $1 AND hasil = 'gagal')::bigint AS gagal,
            (SELECT count(*) FROM robot_aksi WHERE tanggal = $1 AND hasil = 'dilewati')::bigint AS dilewati,
            (SELECT count(*) FROM robot_aksi WHERE tanggal = $1 AND hasil IN ('menunggu', 'berjalan'))::bigint AS menunggu
    "#;
    Ok(sqlx::query_as::<_, RingkasanRobotRow>(SQL)
        .bind(tanggal)
        .fetch_one(pool)
        .await?)
}

// ----------------------------------------------------- absensi: riwayat & edit

const SELECT_ABSENSI: &str = r#"
    SELECT a.id, a.grup_id, a.jadwal_ph_id, a.titik_apel_id, a.client_uuid,
           a.personel_id, a.satker_id, a.tanggal, a.jenis,
           a.status_kehadiran, a.piket_jenis, a.captured_at, a.jam,
           a.latitude::float8 AS latitude,
           a.longitude::float8 AS longitude,
           a.akurasi_m::float8 AS akurasi_m,
           a.jarak_m::float8 AS jarak_m,
           a.dalam_radius, a.tugas_luar, a.lanjut_dari_ph, a.kanal,
           a.is_mock_suspect, a.is_offline, a.foto_path,
           a.perlu_verifikasi, a.liveness_passed, a.liveness_challenge,
           a.liveness_skor::float8 AS liveness_skor,
           a.verified_at, a.catatan_verifikator,
           a.face_match_skor::float8 AS face_match_skor, a.face_match_lulus,
           a.face_match_model, a.face_match_foto_id
      FROM absensi a
"#;

pub async fn list_absensi_personel_tanggal(
    pool: &PgPool,
    personel_id: Uuid,
    tanggal: NaiveDate,
) -> AppResult<Vec<AbsensiRow>> {
    let sql = format!(
        "{SELECT_ABSENSI}
         WHERE a.personel_id = $1 AND a.tanggal = $2
         ORDER BY a.captured_at, a.id"
    );
    Ok(
        sqlx::query_as::<_, AbsensiRow>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(personel_id)
            .bind(tanggal)
            .fetch_all(pool)
            .await?,
    )
}

pub async fn list_absensi_grup(
    pool: &PgPool,
    personel_id: Uuid,
    grup_id: Uuid,
) -> AppResult<Vec<AbsensiRow>> {
    let sql = format!(
        "{SELECT_ABSENSI}
         WHERE a.personel_id = $1 AND a.grup_id = $2
         ORDER BY a.captured_at, a.id"
    );
    Ok(
        sqlx::query_as::<_, AbsensiRow>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(personel_id)
            .bind(grup_id)
            .fetch_all(pool)
            .await?,
    )
}

pub async fn list_absensi_grup_banyak(
    pool: &PgPool,
    kunci: &[(Uuid, Uuid)],
) -> AppResult<Vec<AbsensiRow>> {
    if kunci.is_empty() {
        return Ok(Vec::new());
    }
    let personel_ids: Vec<Uuid> = kunci.iter().map(|(p, _)| *p).collect();
    let grup_ids: Vec<Uuid> = kunci.iter().map(|(_, g)| *g).collect();
    let sql = format!(
        "{SELECT_ABSENSI}
         JOIN unnest($1::uuid[], $2::uuid[]) AS k(personel_id, grup_id)
           ON a.personel_id = k.personel_id AND a.grup_id = k.grup_id
         ORDER BY a.captured_at, a.id"
    );
    Ok(
        sqlx::query_as::<_, AbsensiRow>(sqlx::AssertSqlSafe(sql.as_str()))
            .bind(&personel_ids)
            .bind(&grup_ids)
            .fetch_all(pool)
            .await?,
    )
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct GrupAbsensiMetaRow {
    pub personel_id: Uuid,
    pub grup_id: Uuid,
    pub tanggal: NaiveDate,
    pub status_kehadiran: StatusKehadiran,
    pub piket_jenis: Option<PiketJenis>,
    pub jadwal_ph_id: Option<Uuid>,
    pub pertama_at: DateTime<Utc>,
    pub terakhir_at: DateTime<Utc>,
    pub jumlah_baris: i64,
    pub personel_nama: String,
    pub personel_nrp: Option<String>,
    pub personel_pangkat: String,
    pub satker_id: Uuid,
    pub satker_nama: String,
}

pub struct FilterGrupAbsensi<'a> {
    pub personel_id: Option<Uuid>,
    pub status: Option<StatusKehadiran>,
    pub dari: NaiveDate,
    pub sampai: NaiveDate,
    pub q: Option<&'a str>,
    pub limit: i64,
    pub offset: i64,
}

pub async fn list_grup_absensi(
    pool: &PgPool,
    filter: &FilterGrupAbsensi<'_>,
) -> AppResult<(Vec<GrupAbsensiMetaRow>, i64)> {
    const SQL: &str = r#"
        SELECT a.personel_id,
               a.grup_id,
               min(a.tanggal) AS tanggal,
               (array_agg(a.status_kehadiran ORDER BY a.captured_at, a.id))[1] AS status_kehadiran,
               (array_agg(a.piket_jenis ORDER BY a.captured_at, a.id)
                    FILTER (WHERE a.piket_jenis IS NOT NULL))[1] AS piket_jenis,
               (array_agg(a.jadwal_ph_id ORDER BY a.captured_at, a.id)
                    FILTER (WHERE a.jadwal_ph_id IS NOT NULL))[1] AS jadwal_ph_id,
               min(a.captured_at) AS pertama_at,
               max(a.captured_at) AS terakhir_at,
               count(*)::bigint AS jumlah_baris,
               p.nama AS personel_nama,
               p.nrp AS personel_nrp,
               p.pangkat AS personel_pangkat,
               p.satker_id,
               s.nama AS satker_nama
          FROM absensi a
          JOIN robot_personel rp ON rp.personel_id = a.personel_id
          JOIN personel p ON p.id = a.personel_id
          JOIN satker s ON s.id = a.satker_id
         WHERE a.tanggal BETWEEN $3 AND $4
           AND ($1::uuid IS NULL OR a.personel_id = $1)
           AND ($2::status_kehadiran IS NULL OR a.status_kehadiran = $2)
           AND (
               $5::text IS NULL
               OR p.nama ILIKE '%' || $5 || '%'
               OR p.nrp ILIKE '%' || $5 || '%'
           )
         GROUP BY a.personel_id, a.grup_id, p.nama, p.nrp, p.pangkat, p.satker_id, s.nama
         ORDER BY max(a.tanggal) DESC, max(a.captured_at) DESC, p.nama
         LIMIT $6 OFFSET $7
    "#;
    let rows = sqlx::query_as::<_, GrupAbsensiMetaRow>(SQL)
        .bind(filter.personel_id)
        .bind(filter.status)
        .bind(filter.dari)
        .bind(filter.sampai)
        .bind(filter.q)
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;

    const COUNT: &str = r#"
        SELECT count(*)
          FROM (
              SELECT 1
                FROM absensi a
                JOIN robot_personel rp ON rp.personel_id = a.personel_id
                JOIN personel p ON p.id = a.personel_id
               WHERE a.tanggal BETWEEN $3 AND $4
                 AND ($1::uuid IS NULL OR a.personel_id = $1)
                 AND ($2::status_kehadiran IS NULL OR a.status_kehadiran = $2)
                 AND (
                     $5::text IS NULL
                     OR p.nama ILIKE '%' || $5 || '%'
                     OR p.nrp ILIKE '%' || $5 || '%'
                 )
               GROUP BY a.personel_id, a.grup_id
          ) x
    "#;
    let total: i64 = sqlx::query_scalar(COUNT)
        .bind(filter.personel_id)
        .bind(filter.status)
        .bind(filter.dari)
        .bind(filter.sampai)
        .bind(filter.q)
        .fetch_one(pool)
        .await?;
    Ok((rows, total))
}

pub async fn tandai_rencana_gagal_semua_pending(
    pool: &PgPool,
    personel_id: Uuid,
    tanggal: NaiveDate,
) -> AppResult<()> {
    sqlx::query(
        "DELETE FROM robot_aksi
          WHERE personel_id = $1 AND tanggal = $2 AND hasil = 'menunggu'",
    )
    .bind(personel_id)
    .bind(tanggal)
    .execute(pool)
    .await?;
    Ok(())
}

// ----------------------------------------------- referensi harian (anti sama)

pub async fn waktu_absensi_terakhir(
    pool: &PgPool,
    personel_id: Uuid,
    sebelum_tanggal: NaiveDate,
    status: StatusKehadiran,
    jenis: AbsensiJenis,
) -> AppResult<Option<NaiveTime>> {
    const SQL: &str = r#"
        SELECT jam
          FROM absensi
         WHERE personel_id = $1
           AND tanggal < $2
           AND status_kehadiran = $3
           AND jenis = $4
         ORDER BY tanggal DESC, captured_at DESC
         LIMIT 1
    "#;
    Ok(sqlx::query_scalar::<_, NaiveTime>(SQL)
        .bind(personel_id)
        .bind(sebelum_tanggal)
        .bind(status)
        .bind(jenis)
        .fetch_optional(pool)
        .await?)
}

pub async fn lokasi_absensi_terakhir(
    pool: &PgPool,
    personel_id: Uuid,
    sebelum_tanggal: NaiveDate,
    status: StatusKehadiran,
    jenis: AbsensiJenis,
) -> AppResult<Option<(f64, f64)>> {
    const SQL: &str = r#"
        SELECT latitude::float8, longitude::float8
          FROM absensi
         WHERE personel_id = $1
           AND tanggal < $2
           AND status_kehadiran = $3
           AND jenis = $4
           AND latitude IS NOT NULL
           AND longitude IS NOT NULL
         ORDER BY tanggal DESC, captured_at DESC
         LIMIT 1
    "#;
    Ok(sqlx::query_as::<_, (f64, f64)>(SQL)
        .bind(personel_id)
        .bind(sebelum_tanggal)
        .bind(status)
        .bind(jenis)
        .fetch_optional(pool)
        .await?)
}

pub async fn foto_rencana_terakhir(
    pool: &PgPool,
    personel_id: Uuid,
    sebelum_tanggal: NaiveDate,
    status: StatusKehadiran,
    jenis: AbsensiJenis,
) -> AppResult<Option<Uuid>> {
    const SQL: &str = r#"
        SELECT data->>'foto_id'
          FROM robot_aksi
         WHERE personel_id = $1
           AND tanggal < $2
           AND status = $3
           AND jenis = $4
           AND hasil = 'berhasil'
           AND data ? 'foto_id'
         ORDER BY tanggal DESC, rencana_at DESC
         LIMIT 1
    "#;
    let nilai: Option<String> = sqlx::query_scalar(SQL)
        .bind(personel_id)
        .bind(sebelum_tanggal)
        .bind(status)
        .bind(jenis)
        .fetch_optional(pool)
        .await?;
    Ok(nilai.and_then(|teks| Uuid::parse_str(&teks).ok()))
}

pub async fn rencana_berhasil_tanggal(
    pool: &PgPool,
    personel_id: Uuid,
    tanggal: NaiveDate,
) -> AppResult<Vec<RobotAksiRow>> {
    Ok(sqlx::query_as::<_, RobotAksiRow>(
        "SELECT id, personel_id, tanggal, sesi_key, jadwal_id, sumber,
                status, jenis, rencana_at, dijalankan_at, hasil, pesan,
                absensi_id, absensi_ph_id, data, created_at, updated_at
           FROM robot_aksi
          WHERE personel_id = $1 AND tanggal = $2 AND hasil = 'berhasil'
          ORDER BY rencana_at, id",
    )
    .bind(personel_id)
    .bind(tanggal)
    .fetch_all(pool)
    .await?)
}

// ------------------------------------------------------------ absensi PH edit

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct StrongPointGrupRow {
    pub personel_id: Uuid,
    pub jadwal_ph_id: Uuid,
    pub strong_point_id: Uuid,
    pub strong_point_nama: String,
}

/// Titik strong point aktual per kelompok absensi PH (mengikuti `absensi_ph`,
/// bukan hanya titik pada jadwal).
pub async fn peta_strong_point_grup(
    pool: &PgPool,
    kunci: &[(Uuid, Uuid)],
) -> AppResult<HashMap<(Uuid, Uuid), StrongPointGrupRow>> {
    if kunci.is_empty() {
        return Ok(HashMap::new());
    }
    const SQL: &str = r#"
        SELECT DISTINCT ON (ap.personel_id, ap.jadwal_ph_id)
               ap.personel_id,
               ap.jadwal_ph_id,
               ap.strong_point_id,
               sp.nama AS strong_point_nama
          FROM absensi_ph ap
          JOIN strong_point sp ON sp.id = ap.strong_point_id
          JOIN unnest($1::uuid[], $2::uuid[]) AS k(personel_id, jadwal_ph_id)
            ON k.personel_id = ap.personel_id AND k.jadwal_ph_id = ap.jadwal_ph_id
         ORDER BY ap.personel_id, ap.jadwal_ph_id, ap.captured_at, ap.id
    "#;
    let personel_ids: Vec<Uuid> = kunci.iter().map(|(p, _)| *p).collect();
    let jadwal_ids: Vec<Uuid> = kunci.iter().map(|(_, j)| *j).collect();
    let rows = sqlx::query_as::<_, StrongPointGrupRow>(SQL)
        .bind(&personel_ids)
        .bind(&jadwal_ids)
        .fetch_all(pool)
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| ((row.personel_id, row.jadwal_ph_id), row))
        .collect())
}

pub async fn strong_point_absensi_ph(
    pool: &PgPool,
    jadwal_ph_id: Uuid,
    personel_id: Uuid,
    jenis: AbsensiJenis,
) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar::<_, Uuid>(
        "SELECT strong_point_id FROM absensi_ph
          WHERE jadwal_ph_id = $1 AND personel_id = $2 AND jenis = $3
          ORDER BY captured_at, id
          LIMIT 1",
    )
    .bind(jadwal_ph_id)
    .bind(personel_id)
    .bind(jenis)
    .fetch_optional(pool)
    .await?)
}

pub async fn hapus_absensi_ph_id(pool: &PgPool, id: Uuid) -> AppResult<bool> {
    let hasil = sqlx::query("DELETE FROM absensi_ph WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(hasil.rows_affected() > 0)
}

pub async fn set_catatan_absensi_ph(
    pool: &PgPool,
    id: Uuid,
    catatan: Option<&str>,
) -> AppResult<()> {
    if let Some(catatan) = catatan {
        sqlx::query("UPDATE absensi_ph SET catatan_verifikator = $2 WHERE id = $1")
            .bind(id)
            .bind(catatan)
            .execute(pool)
            .await?;
    }
    Ok(())
}

pub async fn cari_absensi_ph_id(
    pool: &PgPool,
    jadwal_ph_id: Uuid,
    personel_id: Uuid,
    jenis: AbsensiJenis,
) -> AppResult<Option<Uuid>> {
    Ok(sqlx::query_scalar::<_, Uuid>(
        "SELECT id FROM absensi_ph
          WHERE jadwal_ph_id = $1 AND personel_id = $2 AND jenis = $3",
    )
    .bind(jadwal_ph_id)
    .bind(personel_id)
    .bind(jenis)
    .fetch_optional(pool)
    .await?)
}

pub async fn hapus_absensi_ph_jadwal_personel(
    pool: &PgPool,
    jadwal_ph_id: Uuid,
    personel_id: Uuid,
) -> AppResult<u64> {
    let hasil = sqlx::query("DELETE FROM absensi_ph WHERE jadwal_ph_id = $1 AND personel_id = $2")
        .bind(jadwal_ph_id)
        .bind(personel_id)
        .execute(pool)
        .await?;
    Ok(hasil.rows_affected())
}

pub async fn hapus_absensi_grup(pool: &PgPool, personel_id: Uuid, grup_id: Uuid) -> AppResult<u64> {
    let hasil = sqlx::query("DELETE FROM absensi WHERE personel_id = $1 AND grup_id = $2")
        .bind(personel_id)
        .bind(grup_id)
        .execute(pool)
        .await?;
    Ok(hasil.rows_affected())
}

pub async fn set_catatan_absensi(pool: &PgPool, id: Uuid, catatan: Option<&str>) -> AppResult<()> {
    if let Some(catatan) = catatan {
        sqlx::query("UPDATE absensi SET catatan_verifikator = $2 WHERE id = $1")
            .bind(id)
            .bind(catatan)
            .execute(pool)
            .await?;
    }
    Ok(())
}

pub async fn hapus_absensi_id(pool: &PgPool, id: Uuid) -> AppResult<bool> {
    let hasil = sqlx::query("DELETE FROM absensi WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(hasil.rows_affected() > 0)
}

#[allow(clippy::too_many_arguments)]
pub async fn update_absensi_manual(
    pool: &PgPool,
    id: Uuid,
    tanggal: NaiveDate,
    status: StatusKehadiran,
    piket_jenis: Option<PiketJenis>,
    captured_at: DateTime<Utc>,
    jam: NaiveTime,
    latitude: Option<f64>,
    longitude: Option<f64>,
    akurasi_m: Option<f64>,
    jarak_m: Option<f64>,
    dalam_radius: bool,
    foto_path: Option<&str>,
    catatan_verifikator: Option<&str>,
    ganti_metadata_foto: bool,
    liveness_passed: Option<bool>,
    liveness_challenge: Option<&str>,
    liveness_skor: Option<f64>,
    face_match_skor: Option<f64>,
    face_match_lulus: Option<bool>,
    face_match_model: Option<&str>,
) -> AppResult<bool> {
    let hasil = sqlx::query(
        "UPDATE absensi
            SET tanggal = $2,
                status_kehadiran = $3,
                piket_jenis = $4,
                captured_at = $5,
                jam = $6,
                latitude = $7::float8::numeric,
                longitude = $8::float8::numeric,
                akurasi_m = $9::float8::numeric,
                jarak_m = $10::float8::numeric,
                dalam_radius = $11,
                foto_path = COALESCE($12, foto_path),
                catatan_verifikator = COALESCE($13, catatan_verifikator),
                liveness_passed = CASE WHEN $14 THEN $15 ELSE liveness_passed END,
                liveness_challenge = CASE WHEN $14 THEN $16 ELSE liveness_challenge END,
                liveness_skor = CASE WHEN $14 THEN $17::float8::numeric ELSE liveness_skor END,
                face_match_skor = CASE WHEN $14 THEN $18::float8 ELSE face_match_skor END,
                face_match_lulus = CASE WHEN $14 THEN $19 ELSE face_match_lulus END,
                face_match_model = CASE WHEN $14 THEN $20 ELSE face_match_model END
          WHERE id = $1",
    )
    .bind(id)
    .bind(tanggal)
    .bind(status)
    .bind(piket_jenis)
    .bind(captured_at)
    .bind(jam)
    .bind(latitude)
    .bind(longitude)
    .bind(akurasi_m)
    .bind(jarak_m)
    .bind(dalam_radius)
    .bind(foto_path)
    .bind(catatan_verifikator)
    .bind(ganti_metadata_foto)
    .bind(liveness_passed)
    .bind(liveness_challenge)
    .bind(liveness_skor)
    .bind(face_match_skor)
    .bind(face_match_lulus)
    .bind(face_match_model)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected() > 0)
}

#[allow(clippy::too_many_arguments)]
pub async fn update_absensi_ph_manual(
    pool: &PgPool,
    id: Uuid,
    strong_point_id: Uuid,
    captured_at: DateTime<Utc>,
    jam: NaiveTime,
    latitude: Option<f64>,
    longitude: Option<f64>,
    akurasi_m: Option<f64>,
    jarak_m: Option<f64>,
    dalam_radius: bool,
    foto_path: Option<&str>,
    catatan_verifikator: Option<&str>,
    menit_telat: i32,
    menit_pulang_cepat: i32,
    ganti_metadata_foto: bool,
    liveness_passed: Option<bool>,
    liveness_challenge: Option<&str>,
    liveness_skor: Option<f64>,
    face_match_skor: Option<f64>,
    face_match_lulus: Option<bool>,
    face_match_model: Option<&str>,
) -> AppResult<bool> {
    let hasil = sqlx::query(
        "UPDATE absensi_ph
            SET captured_at = $2,
                jam = $3,
                latitude = $4::float8::numeric,
                longitude = $5::float8::numeric,
                akurasi_m = $6::float8::numeric,
                jarak_m = $7::float8::numeric,
                dalam_radius = $8,
                foto_path = COALESCE($9, foto_path),
                catatan_verifikator = COALESCE($10, catatan_verifikator),
                menit_telat = $11,
                menit_pulang_cepat = $12,
                liveness_passed = CASE WHEN $13 THEN $14 ELSE liveness_passed END,
                liveness_challenge = CASE WHEN $13 THEN $15 ELSE liveness_challenge END,
                liveness_skor = CASE WHEN $13 THEN $16::float8::numeric ELSE liveness_skor END,
                face_match_skor = CASE WHEN $13 THEN $17::float8 ELSE face_match_skor END,
                face_match_lulus = CASE WHEN $13 THEN $18 ELSE face_match_lulus END,
                face_match_model = CASE WHEN $13 THEN $19 ELSE face_match_model END,
                strong_point_id = $20
          WHERE id = $1",
    )
    .bind(id)
    .bind(captured_at)
    .bind(jam)
    .bind(latitude)
    .bind(longitude)
    .bind(akurasi_m)
    .bind(jarak_m)
    .bind(dalam_radius)
    .bind(foto_path)
    .bind(catatan_verifikator)
    .bind(menit_telat)
    .bind(menit_pulang_cepat)
    .bind(ganti_metadata_foto)
    .bind(liveness_passed)
    .bind(liveness_challenge)
    .bind(liveness_skor)
    .bind(face_match_skor)
    .bind(face_match_lulus)
    .bind(face_match_model)
    .bind(strong_point_id)
    .execute(pool)
    .await?;
    Ok(hasil.rows_affected() > 0)
}

/// Hari libur aktif yang berlaku untuk satker (nasional atau khusus satker).
pub async fn hari_libur_aktif(
    pool: &PgPool,
    tanggal: NaiveDate,
    satker_id: Uuid,
) -> AppResult<bool> {
    Ok(sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (
             SELECT 1 FROM hari_libur
              WHERE tanggal = $1
                AND is_active
                AND (satker_id IS NULL OR satker_id = $2)
         )",
    )
    .bind(tanggal)
    .bind(satker_id)
    .fetch_one(pool)
    .await?)
}

/// Ambil nilai enum dari database dengan pesan error yang jelas.
pub fn status_tidak_didukung(status: StatusKehadiran) -> AppError {
    AppError::Unprocessable(format!("Status {status:?} tidak didukung untuk aksi ini"))
}
