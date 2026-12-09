use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct TitikApelRow {
    pub id: Uuid,
    pub nama: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_m: i32,
    pub is_active: bool,
}

pub async fn list(pool: &PgPool) -> AppResult<Vec<TitikApelRow>> {
    const SQL: &str = r#"
        SELECT id, nama,
               latitude::float8  AS latitude,
               longitude::float8 AS longitude,
               radius_m, is_active
          FROM titik_apel
         WHERE deleted_at IS NULL
         ORDER BY nama
    "#;
    Ok(sqlx::query_as::<_, TitikApelRow>(SQL)
        .fetch_all(pool)
        .await?)
}

pub async fn list_aktif(pool: &PgPool) -> AppResult<Vec<TitikApelRow>> {
    const SQL: &str = r#"
        SELECT id, nama,
               latitude::float8  AS latitude,
               longitude::float8 AS longitude,
               radius_m, is_active
          FROM titik_apel
         WHERE deleted_at IS NULL AND is_active
         ORDER BY nama
    "#;
    Ok(sqlx::query_as::<_, TitikApelRow>(SQL)
        .fetch_all(pool)
        .await?)
}

pub async fn find(pool: &PgPool, id: Uuid) -> AppResult<Option<TitikApelRow>> {
    const SQL: &str = r#"
        SELECT id, nama,
               latitude::float8  AS latitude,
               longitude::float8 AS longitude,
               radius_m, is_active
          FROM titik_apel
         WHERE id = $1 AND deleted_at IS NULL
    "#;
    Ok(sqlx::query_as::<_, TitikApelRow>(SQL)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub async fn create(
    pool: &PgPool,
    id: Uuid,
    nama: &str,
    latitude: f64,
    longitude: f64,
    radius_m: i32,
) -> AppResult<()> {
    const SQL: &str = r#"
        INSERT INTO titik_apel (id, nama, latitude, longitude, radius_m)
        VALUES ($1, $2, $3::float8::numeric, $4::float8::numeric, $5)
    "#;
    sqlx::query(SQL)
        .bind(id)
        .bind(nama)
        .bind(latitude)
        .bind(longitude)
        .bind(radius_m)
        .execute(pool)
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn update(
    pool: &PgPool,
    id: Uuid,
    nama: Option<&str>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    radius_m: Option<i32>,
    is_active: Option<bool>,
) -> AppResult<()> {
    const SQL: &str = r#"
        UPDATE titik_apel
           SET nama = COALESCE($2, nama),
               latitude = COALESCE($3::float8::numeric, latitude),
               longitude = COALESCE($4::float8::numeric, longitude),
               radius_m = COALESCE($5, radius_m),
               is_active = COALESCE($6, is_active)
         WHERE id = $1 AND deleted_at IS NULL
    "#;
    let result = sqlx::query(SQL)
        .bind(id)
        .bind(nama)
        .bind(latitude)
        .bind(longitude)
        .bind(radius_m)
        .bind(is_active)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Titik apel tidak ditemukan".into()));
    }
    Ok(())
}

pub async fn soft_delete(pool: &PgPool, id: Uuid) -> AppResult<()> {
    sqlx::query("UPDATE titik_apel SET deleted_at = now() WHERE id = $1 AND deleted_at IS NULL")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
