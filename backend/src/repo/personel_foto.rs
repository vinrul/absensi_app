use chrono::{DateTime, Utc};
use sqlx::PgPool;
use std::collections::HashMap;
use uuid::Uuid;

use crate::error::AppResult;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FotoWajahRow {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub foto_path: String,
    pub created_at: DateTime<Utc>,
}

pub async fn list(pool: &PgPool, personel_id: Uuid) -> AppResult<Vec<FotoWajahRow>> {
    const SQL: &str = r#"
        SELECT id, personel_id, foto_path, created_at
          FROM personel_foto_wajah
         WHERE personel_id = $1
         ORDER BY created_at DESC, id
    "#;
    Ok(sqlx::query_as::<_, FotoWajahRow>(SQL)
        .bind(personel_id)
        .fetch_all(pool)
        .await?)
}

pub async fn count(pool: &PgPool, personel_id: Uuid) -> AppResult<i64> {
    Ok(sqlx::query_scalar::<_, i64>(
        "SELECT count(*) FROM personel_foto_wajah WHERE personel_id = $1",
    )
    .bind(personel_id)
    .fetch_one(pool)
    .await?)
}

/// Satu foto perwakilan (pertama yang diunggah) per personel untuk daftar ringkas.
pub async fn satu_per_personel(
    pool: &PgPool,
    personel_ids: &[Uuid],
) -> AppResult<HashMap<Uuid, String>> {
    const SQL: &str = r#"
        SELECT DISTINCT ON (personel_id) personel_id, foto_path
          FROM personel_foto_wajah
         WHERE personel_id = ANY($1::uuid[])
         ORDER BY personel_id, created_at ASC, id ASC
    "#;
    let rows = sqlx::query_as::<_, (Uuid, String)>(SQL)
        .bind(personel_ids)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().collect())
}

/// Foto wajah pertama yang diunggah (terlama) untuk avatar/foto profil.
pub async fn pertama_path(pool: &PgPool, personel_id: Uuid) -> AppResult<Option<String>> {
    const SQL: &str = r#"
        SELECT foto_path
          FROM personel_foto_wajah
         WHERE personel_id = $1
         ORDER BY created_at ASC, id ASC
         LIMIT 1
    "#;
    Ok(sqlx::query_scalar::<_, String>(SQL)
        .bind(personel_id)
        .fetch_optional(pool)
        .await?)
}

pub async fn create(
    pool: &PgPool,
    personel_id: Uuid,
    foto_path: &str,
    created_by: Uuid,
) -> AppResult<FotoWajahRow> {
    const SQL: &str = r#"
        INSERT INTO personel_foto_wajah (id, personel_id, foto_path, created_by)
        VALUES ($1, $2, $3, $4)
        RETURNING id, personel_id, foto_path, created_at
    "#;
    Ok(sqlx::query_as::<_, FotoWajahRow>(SQL)
        .bind(Uuid::now_v7())
        .bind(personel_id)
        .bind(foto_path)
        .bind(created_by)
        .fetch_one(pool)
        .await?)
}

pub async fn find(pool: &PgPool, id: Uuid) -> AppResult<Option<FotoWajahRow>> {
    const SQL: &str = r#"
        SELECT id, personel_id, foto_path, created_at
          FROM personel_foto_wajah
         WHERE id = $1
    "#;
    Ok(sqlx::query_as::<_, FotoWajahRow>(SQL)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub async fn delete(pool: &PgPool, id: Uuid) -> AppResult<Option<FotoWajahRow>> {
    const SQL: &str = r#"
        DELETE FROM personel_foto_wajah
         WHERE id = $1
        RETURNING id, personel_id, foto_path, created_at
    "#;
    Ok(sqlx::query_as::<_, FotoWajahRow>(SQL)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

/// Pemilik foto wajah untuk pengecekan akses `/files/{key}`.
pub async fn pemilik_foto(pool: &PgPool, key: &str) -> AppResult<Option<(Uuid, Uuid)>> {
    const SQL: &str = r#"
        SELECT fw.personel_id, p.satker_id
          FROM personel_foto_wajah fw
          JOIN personel p ON p.id = fw.personel_id
         WHERE fw.foto_path = $1
    "#;
    Ok(sqlx::query_as::<_, (Uuid, Uuid)>(SQL)
        .bind(key)
        .fetch_optional(pool)
        .await?)
}
