use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;

/// Batas wajar jendela buka (0–240 menit sebelum jam masuk/sesi dimulai).
pub const MAKS_MENIT_BUKA: i32 = 240;
pub const BAWAAN_MENIT_BUKA: i32 = 30;

#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct PengaturanAbsensiRow {
    pub menit_buka_absensi: i32,
    pub menit_buka_strong_point: i32,
    pub diperbarui_oleh: Option<Uuid>,
    pub diperbarui_oleh_nama: Option<String>,
    pub diperbarui_pada: Option<DateTime<Utc>>,
}

impl Default for PengaturanAbsensiRow {
    fn default() -> Self {
        Self {
            menit_buka_absensi: BAWAAN_MENIT_BUKA,
            menit_buka_strong_point: BAWAAN_MENIT_BUKA,
            diperbarui_oleh: None,
            diperbarui_oleh_nama: None,
            diperbarui_pada: None,
        }
    }
}

/// Ambil pengaturan global; bila baris singleton belum ada, pakai nilai bawaan.
pub async fn ambil(pool: &PgPool) -> AppResult<PengaturanAbsensiRow> {
    const SQL: &str = r#"
        SELECT p.menit_buka_absensi,
               p.menit_buka_strong_point,
               p.diperbarui_oleh,
               pe.nama AS diperbarui_oleh_nama,
               p.diperbarui_pada
          FROM pengaturan_absensi p
          LEFT JOIN personel pe ON pe.id = p.diperbarui_oleh
         WHERE p.id = 1
    "#;
    let row = sqlx::query_as::<_, PengaturanAbsensiRow>(SQL)
        .fetch_optional(pool)
        .await?;
    Ok(row.unwrap_or_default())
}

/// Simpan kedua pengaturan sekaligus. Hanya dipanggil setelah otorisasi admin global.
pub async fn simpan(
    pool: &PgPool,
    menit_buka_absensi: i32,
    menit_buka_strong_point: i32,
    diperbarui_oleh: Uuid,
) -> AppResult<PengaturanAbsensiRow> {
    const SQL: &str = r#"
        INSERT INTO pengaturan_absensi
            (id, menit_buka_absensi, menit_buka_strong_point, diperbarui_oleh, diperbarui_pada)
        VALUES (1, $1, $2, $3, now())
        ON CONFLICT (id) DO UPDATE
           SET menit_buka_absensi = EXCLUDED.menit_buka_absensi,
               menit_buka_strong_point = EXCLUDED.menit_buka_strong_point,
               diperbarui_oleh = EXCLUDED.diperbarui_oleh,
               diperbarui_pada = EXCLUDED.diperbarui_pada
    "#;
    sqlx::query(SQL)
        .bind(menit_buka_absensi)
        .bind(menit_buka_strong_point)
        .bind(diperbarui_oleh)
        .execute(pool)
        .await?;
    ambil(pool).await
}
