use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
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
    pub jadwal_ph_id: Option<Uuid>,
    pub strong_point_id: Option<Uuid>,
    pub strong_point_nama: Option<String>,
    pub sesi: Option<String>,
    pub strong_point_latitude: Option<f64>,
    pub strong_point_longitude: Option<f64>,
    pub radius_m: Option<i32>,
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
///
/// Bila personel sedang strong point (check-in tanpa check-out dan sesi belum
/// selesai), titik strong point dan status radius ikut dikembalikan agar
/// dashboard dapat menampilkan pemantauan realtime.
pub async fn terakhir(
    pool: &PgPool,
    satker_ids: &[Uuid],
    personel_id: Option<Uuid>,
    tanggal: NaiveDate,
    jam: NaiveTime,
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
               coalesce(l.is_mock_suspect, false) AS is_mock_suspect,
               ph.jadwal_ph_id,
               ph.strong_point_id,
               ph.strong_point_nama,
               ph.sesi,
               ph.strong_point_latitude,
               ph.strong_point_longitude,
               ph.radius_m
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
          LEFT JOIN LATERAL (
              SELECT j.id AS jadwal_ph_id,
                     sp.id AS strong_point_id,
                     sp.nama AS strong_point_nama,
                     j.sesi,
                     sp.latitude::float8 AS strong_point_latitude,
                     sp.longitude::float8 AS strong_point_longitude,
                     sp.radius_m
                FROM absensi_ph masuk
                JOIN jadwal_ph j ON j.id = masuk.jadwal_ph_id
                JOIN strong_point sp ON sp.id = masuk.strong_point_id
               WHERE masuk.personel_id = p.id
                 AND masuk.jenis = 'masuk'
                 AND j.tanggal = $3
                 AND j.jam_selesai >= $4::time
                 AND NOT EXISTS (
                     SELECT 1 FROM absensi_ph pulang
                      WHERE pulang.personel_id = masuk.personel_id
                        AND pulang.jadwal_ph_id = masuk.jadwal_ph_id
                        AND pulang.jenis = 'pulang'
                 )
               ORDER BY masuk.captured_at DESC
               LIMIT 1
          ) ph ON TRUE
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
        .bind(tanggal)
        .bind(jam)
        .fetch_all(pool)
        .await?)
}
