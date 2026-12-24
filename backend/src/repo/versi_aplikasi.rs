use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;
use crate::service::versi_aplikasi::KebijakanInput;

#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct VersiAplikasiRow {
    pub platform: String,
    pub channel: String,
    pub min_version_code: i32,
    pub min_version_name: String,
    pub latest_version_code: i32,
    pub latest_version_name: String,
    pub store_url: Option<String>,
    pub apk_url: Option<String>,
    pub apk_sha256: Option<String>,
    pub apk_size_bytes: Option<i64>,
    pub catatan_rilis: Option<String>,
    pub aktif: bool,
    pub diubah_oleh: Option<Uuid>,
    pub diubah_oleh_nama: Option<String>,
    pub diubah_at: DateTime<Utc>,
}

/// Daftar seluruh kebijakan versi (tiga kanal), terurut platform lalu kanal.
pub async fn list(pool: &PgPool) -> AppResult<Vec<VersiAplikasiRow>> {
    const SQL: &str = r#"
        SELECT v.platform, v.channel, v.min_version_code, v.min_version_name,
               v.latest_version_code, v.latest_version_name, v.store_url, v.apk_url,
               v.apk_sha256, v.apk_size_bytes, v.catatan_rilis, v.aktif,
               v.diubah_oleh, p.nama AS diubah_oleh_nama, v.updated_at AS diubah_at
          FROM versi_aplikasi v
          LEFT JOIN personel p ON p.id = v.diubah_oleh
         ORDER BY CASE v.platform WHEN 'android' THEN 0 ELSE 1 END,
                  CASE v.channel WHEN 'play' THEN 0 WHEN 'apk' THEN 1 ELSE 2 END
    "#;
    Ok(sqlx::query_as::<_, VersiAplikasiRow>(SQL)
        .fetch_all(pool)
        .await?)
}

pub async fn find(
    pool: &PgPool,
    platform: &str,
    channel: &str,
) -> AppResult<Option<VersiAplikasiRow>> {
    const SQL: &str = r#"
        SELECT v.platform, v.channel, v.min_version_code, v.min_version_name,
               v.latest_version_code, v.latest_version_name, v.store_url, v.apk_url,
               v.apk_sha256, v.apk_size_bytes, v.catatan_rilis, v.aktif,
               v.diubah_oleh, p.nama AS diubah_oleh_nama, v.updated_at AS diubah_at
          FROM versi_aplikasi v
          LEFT JOIN personel p ON p.id = v.diubah_oleh
         WHERE v.platform = $1 AND v.channel = $2
    "#;
    Ok(sqlx::query_as::<_, VersiAplikasiRow>(SQL)
        .bind(platform)
        .bind(channel)
        .fetch_optional(pool)
        .await?)
}

pub async fn upsert(
    pool: &PgPool,
    platform: &str,
    channel: &str,
    kebijakan: &KebijakanInput,
    diubah_oleh: Uuid,
) -> AppResult<()> {
    const SQL: &str = r#"
        INSERT INTO versi_aplikasi
            (id, platform, channel, min_version_code, min_version_name,
             latest_version_code, latest_version_name, store_url, apk_url,
             apk_sha256, apk_size_bytes, catatan_rilis, aktif, diubah_oleh,
             created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14,
                now(), now())
        ON CONFLICT (platform, channel) DO UPDATE
           SET min_version_code = EXCLUDED.min_version_code,
               min_version_name = EXCLUDED.min_version_name,
               latest_version_code = EXCLUDED.latest_version_code,
               latest_version_name = EXCLUDED.latest_version_name,
               store_url = EXCLUDED.store_url,
               apk_url = EXCLUDED.apk_url,
               apk_sha256 = EXCLUDED.apk_sha256,
               apk_size_bytes = EXCLUDED.apk_size_bytes,
               catatan_rilis = EXCLUDED.catatan_rilis,
               aktif = EXCLUDED.aktif,
               diubah_oleh = EXCLUDED.diubah_oleh,
               updated_at = now()
    "#;
    sqlx::query(SQL)
        .bind(Uuid::now_v7())
        .bind(platform)
        .bind(channel)
        .bind(kebijakan.min_version_code)
        .bind(&kebijakan.min_version_name)
        .bind(kebijakan.latest_version_code)
        .bind(&kebijakan.latest_version_name)
        .bind(&kebijakan.store_url)
        .bind(&kebijakan.apk_url)
        .bind(&kebijakan.apk_sha256)
        .bind(kebijakan.apk_size_bytes)
        .bind(&kebijakan.catatan_rilis)
        .bind(kebijakan.aktif)
        .bind(diubah_oleh)
        .execute(pool)
        .await?;
    Ok(())
}
