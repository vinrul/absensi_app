use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct OperasiRow {
    pub id: Uuid,
    pub nama: String,
    pub tanggal_mulai: NaiveDate,
    pub tanggal_selesai: NaiveDate,
    pub jumlah_titik: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TitikOperasiRow {
    pub id: Uuid,
    pub operasi_id: Uuid,
    pub operasi_nama: String,
    pub nama: String,
    pub alamat: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_m: i32,
    pub is_active: bool,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct RekapOperasiAbsensiRow {
    pub absensi_id: Uuid,
    pub personel_id: Uuid,
    pub nama: String,
    pub nrp: String,
    pub pangkat: String,
    pub unit: Option<String>,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub tanggal: NaiveDate,
    pub masuk_jam: NaiveTime,
    pub pulang_jam: Option<NaiveTime>,
    pub pulang_tanggal: Option<NaiveDate>,
    pub masuk_at: DateTime<Utc>,
    pub pulang_at: Option<DateTime<Utc>>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

pub async fn list_operasi(pool: &PgPool) -> AppResult<Vec<OperasiRow>> {
    const SQL: &str = r#"
        SELECT o.id, o.nama, o.tanggal_mulai, o.tanggal_selesai,
               (SELECT count(*)
                  FROM titik_operasi t
                 WHERE t.operasi_id = o.id AND t.deleted_at IS NULL)::bigint AS jumlah_titik
          FROM operasi o
         WHERE o.deleted_at IS NULL
         ORDER BY o.tanggal_mulai DESC, o.tanggal_selesai DESC, o.nama
    "#;
    Ok(sqlx::query_as::<_, OperasiRow>(SQL).fetch_all(pool).await?)
}

pub async fn find_operasi(pool: &PgPool, id: Uuid) -> AppResult<Option<OperasiRow>> {
    const SQL: &str = r#"
        SELECT o.id, o.nama, o.tanggal_mulai, o.tanggal_selesai,
               (SELECT count(*)
                  FROM titik_operasi t
                 WHERE t.operasi_id = o.id AND t.deleted_at IS NULL)::bigint AS jumlah_titik
          FROM operasi o
         WHERE o.id = $1 AND o.deleted_at IS NULL
    "#;
    Ok(sqlx::query_as::<_, OperasiRow>(SQL)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub async fn create_operasi(
    pool: &PgPool,
    id: Uuid,
    nama: &str,
    tanggal_mulai: NaiveDate,
    tanggal_selesai: NaiveDate,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO operasi (id, nama, tanggal_mulai, tanggal_selesai)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(nama)
    .bind(tanggal_mulai)
    .bind(tanggal_selesai)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn update_operasi(
    pool: &PgPool,
    id: Uuid,
    nama: Option<&str>,
    tanggal_mulai: Option<NaiveDate>,
    tanggal_selesai: Option<NaiveDate>,
) -> AppResult<()> {
    let result = sqlx::query(
        "UPDATE operasi
            SET nama = COALESCE($2, nama),
                tanggal_mulai = COALESCE($3, tanggal_mulai),
                tanggal_selesai = COALESCE($4, tanggal_selesai)
          WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(nama)
    .bind(tanggal_mulai)
    .bind(tanggal_selesai)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Operasi tidak ditemukan".into()));
    }
    Ok(())
}

pub async fn soft_delete_operasi(pool: &PgPool, id: Uuid) -> AppResult<()> {
    let mut tx = pool.begin().await?;
    let result =
        sqlx::query("UPDATE operasi SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Operasi tidak ditemukan".into()));
    }
    sqlx::query(
        "UPDATE titik_operasi
            SET deleted_at = now()
          WHERE operasi_id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn list_titik_operasi(
    pool: &PgPool,
    operasi_id: Option<Uuid>,
) -> AppResult<Vec<TitikOperasiRow>> {
    const SQL: &str = r#"
        SELECT t.id, t.operasi_id, o.nama AS operasi_nama, t.nama, t.alamat,
               t.latitude::float8  AS latitude,
               t.longitude::float8 AS longitude,
               t.radius_m, t.is_active
          FROM titik_operasi t
          JOIN operasi o ON o.id = t.operasi_id
         WHERE t.deleted_at IS NULL
           AND o.deleted_at IS NULL
           AND ($1::uuid IS NULL OR t.operasi_id = $1)
         ORDER BY o.tanggal_mulai DESC, t.nama
    "#;
    Ok(sqlx::query_as::<_, TitikOperasiRow>(SQL)
        .bind(operasi_id)
        .fetch_all(pool)
        .await?)
}

/// Titik operasi aktif yang dipakai untuk perbandingan jarak pada rekap.
pub async fn list_titik_aktif(pool: &PgPool, operasi_id: Uuid) -> AppResult<Vec<TitikOperasiRow>> {
    const SQL: &str = r#"
        SELECT t.id, t.operasi_id, o.nama AS operasi_nama, t.nama, t.alamat,
               t.latitude::float8  AS latitude,
               t.longitude::float8 AS longitude,
               t.radius_m, t.is_active
          FROM titik_operasi t
          JOIN operasi o ON o.id = t.operasi_id
         WHERE t.operasi_id = $1
           AND t.deleted_at IS NULL
           AND t.is_active
           AND o.deleted_at IS NULL
         ORDER BY t.nama
    "#;
    Ok(sqlx::query_as::<_, TitikOperasiRow>(SQL)
        .bind(operasi_id)
        .fetch_all(pool)
        .await?)
}

pub async fn find_titik_operasi(pool: &PgPool, id: Uuid) -> AppResult<Option<TitikOperasiRow>> {
    const SQL: &str = r#"
        SELECT t.id, t.operasi_id, o.nama AS operasi_nama, t.nama, t.alamat,
               t.latitude::float8  AS latitude,
               t.longitude::float8 AS longitude,
               t.radius_m, t.is_active
          FROM titik_operasi t
          JOIN operasi o ON o.id = t.operasi_id
         WHERE t.id = $1 AND t.deleted_at IS NULL AND o.deleted_at IS NULL
    "#;
    Ok(sqlx::query_as::<_, TitikOperasiRow>(SQL)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

#[allow(clippy::too_many_arguments)]
pub async fn create_titik_operasi(
    pool: &PgPool,
    id: Uuid,
    operasi_id: Uuid,
    nama: &str,
    alamat: Option<&str>,
    latitude: f64,
    longitude: f64,
    radius_m: i32,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO titik_operasi
             (id, operasi_id, nama, alamat, latitude, longitude, radius_m)
         VALUES ($1, $2, $3, $4, $5::float8::numeric, $6::float8::numeric, $7)",
    )
    .bind(id)
    .bind(operasi_id)
    .bind(nama)
    .bind(alamat)
    .bind(latitude)
    .bind(longitude)
    .bind(radius_m)
    .execute(pool)
    .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn update_titik_operasi(
    pool: &PgPool,
    id: Uuid,
    operasi_id: Option<Uuid>,
    nama: Option<&str>,
    alamat: Option<&str>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    radius_m: Option<i32>,
    is_active: Option<bool>,
) -> AppResult<()> {
    let result = sqlx::query(
        "UPDATE titik_operasi
            SET operasi_id = COALESCE($2, operasi_id),
                nama = COALESCE($3, nama),
                alamat = COALESCE($4, alamat),
                latitude = COALESCE($5::float8::numeric, latitude),
                longitude = COALESCE($6::float8::numeric, longitude),
                radius_m = COALESCE($7, radius_m),
                is_active = COALESCE($8, is_active)
          WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(operasi_id)
    .bind(nama)
    .bind(alamat)
    .bind(latitude)
    .bind(longitude)
    .bind(radius_m)
    .bind(is_active)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Titik operasi tidak ditemukan".into()));
    }
    Ok(())
}

pub async fn soft_delete_titik_operasi(pool: &PgPool, id: Uuid) -> AppResult<()> {
    let result = sqlx::query(
        "UPDATE titik_operasi SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Titik operasi tidak ditemukan".into()));
    }
    Ok(())
}

/// Rekap satu siklus absensi operasi (check-in beserta check-out pada grup yang sama).
pub async fn rekap_absensi(
    pool: &PgPool,
    satker_ids: &[Uuid],
    dari: NaiveDate,
    sampai: NaiveDate,
) -> AppResult<Vec<RekapOperasiAbsensiRow>> {
    const SQL: &str = r#"
        SELECT a.id AS absensi_id,
               a.personel_id,
               p.nama,
               p.nrp,
               p.pangkat,
               p.unit,
               a.satker_id,
               s.nama AS satker_nama,
               a.tanggal,
               a.jam AS masuk_jam,
               b.jam AS pulang_jam,
               b.tanggal AS pulang_tanggal,
               a.captured_at AS masuk_at,
               b.captured_at AS pulang_at,
               a.latitude::float8  AS latitude,
               a.longitude::float8 AS longitude
          FROM absensi a
          JOIN personel p ON p.id = a.personel_id
          JOIN satker s ON s.id = a.satker_id
          LEFT JOIN LATERAL (
              SELECT x.jam, x.tanggal, x.captured_at
                FROM absensi x
               WHERE x.grup_id = a.grup_id
                 AND x.personel_id = a.personel_id
                 AND x.jenis = 'pulang'
                 AND x.status_kehadiran = 'operasi'
               ORDER BY x.captured_at DESC
               LIMIT 1
          ) b ON true
         WHERE a.jenis = 'masuk'
           AND a.status_kehadiran = 'operasi'
           AND a.satker_id = ANY($1::uuid[])
           AND a.tanggal BETWEEN $2 AND $3
         ORDER BY a.tanggal, p.nama, a.captured_at
    "#;
    Ok(sqlx::query_as::<_, RekapOperasiAbsensiRow>(SQL)
        .bind(satker_ids)
        .bind(dari)
        .bind(sampai)
        .fetch_all(pool)
        .await?)
}
