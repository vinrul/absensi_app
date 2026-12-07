use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;

pub struct LokasiBaru {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub satker_id: Uuid,
    pub captured_at: DateTime<Utc>,
    pub latitude: f64,
    pub longitude: f64,
    pub akurasi_m: Option<f64>,
    pub is_mock_suspect: bool,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LokasiTerakhirRow {
    pub personel_id: Uuid,
    pub nama: String,
    pub nrp: String,
    pub pangkat: String,
    pub unit: Option<String>,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub akurasi_m: Option<f64>,
    pub captured_at: Option<DateTime<Utc>>,
    pub diterima_at: Option<DateTime<Utc>>,
    pub is_mock_suspect: bool,
}

pub async fn insert(pool: &PgPool, data: &LokasiBaru) -> AppResult<()> {
    const SQL: &str = r#"
        INSERT INTO lokasi_personel
            (id, personel_id, satker_id, captured_at, latitude, longitude,
             akurasi_m, is_mock_suspect)
        VALUES ($1, $2, $3, $4, $5::float8::numeric, $6::float8::numeric,
                $7::float8::numeric, $8)
    "#;
    sqlx::query(SQL)
        .bind(data.id)
        .bind(data.personel_id)
        .bind(data.satker_id)
        .bind(data.captured_at)
        .bind(data.latitude)
        .bind(data.longitude)
        .bind(data.akurasi_m)
        .bind(data.is_mock_suspect)
        .execute(pool)
        .await?;
    Ok(())
}

/// Lokasi terakhir per personel aktif dalam cakupan satker.
pub async fn terakhir(
    pool: &PgPool,
    satker_ids: &[Uuid],
    personel_id: Option<Uuid>,
) -> AppResult<Vec<LokasiTerakhirRow>> {
    const SQL: &str = r#"
        SELECT p.id AS personel_id,
               p.nama,
               p.nrp,
               p.pangkat,
               p.unit,
               p.satker_id,
               s.nama AS satker_nama,
               l.latitude::float8 AS latitude,
               l.longitude::float8 AS longitude,
               l.akurasi_m::float8 AS akurasi_m,
               l.captured_at,
               l.diterima_at,
               coalesce(l.is_mock_suspect, false) AS is_mock_suspect
          FROM personel p
          JOIN satker s ON s.id = p.satker_id
          LEFT JOIN LATERAL (
              SELECT latitude, longitude, akurasi_m, captured_at, diterima_at,
                     is_mock_suspect
                FROM lokasi_personel
               WHERE personel_id = p.id
               ORDER BY captured_at DESC
               LIMIT 1
          ) l ON TRUE
         WHERE p.deleted_at IS NULL
           AND p.is_active
           AND p.jenis_akun = 'personel'
           AND p.satker_id = ANY($1::uuid[])
           AND ($2::uuid IS NULL OR p.id = $2)
         ORDER BY p.nama
    "#;
    Ok(sqlx::query_as::<_, LokasiTerakhirRow>(SQL)
        .bind(satker_ids)
        .bind(personel_id)
        .fetch_all(pool)
        .await?)
}
