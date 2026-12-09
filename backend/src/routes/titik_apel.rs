use axum::Json;
use axum::Router;
use axum::extract::{Path, State};
use axum::routing::{get, patch};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::domain::enums::AppRole;
use crate::error::{AppError, AppResult};
use crate::repo::titik_apel::{self, TitikApelRow};
use crate::routes::titik_dinas::kode_titik;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_titik).post(create_titik))
        .route("/kode/{kode}", get(titik_berdasarkan_kode))
        .route("/{id}", patch(update_titik).delete(delete_titik))
}

#[derive(Debug, Serialize)]
pub struct TitikApelDto {
    pub id: Uuid,
    pub nama: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_m: i32,
    pub is_active: bool,
    /// Kode QR pendek yang stabil untuk kartu titik apel.
    pub kode: String,
}

impl From<TitikApelRow> for TitikApelDto {
    fn from(row: TitikApelRow) -> Self {
        Self {
            kode: kode_titik(row.id),
            id: row.id,
            nama: row.nama,
            latitude: row.latitude,
            longitude: row.longitude,
            radius_m: row.radius_m,
            is_active: row.is_active,
        }
    }
}

/// Titik apel bersifat global dan dipakai semua satker. Pengelolaannya
/// dibatasi ke superuser, Admin Polda, dan Admin Polres.
fn boleh_kelola(user: &AuthUser) -> bool {
    user.is_admin_global()
        || user
            .role_scopes()
            .iter()
            .any(|r| matches!(r.role, AppRole::AdminPolda | AppRole::AdminPolres))
}

fn validasi(
    nama: Option<&str>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    radius: Option<i32>,
) -> AppResult<()> {
    if let Some(nama) = nama
        && nama.trim().is_empty()
    {
        return Err(AppError::BadRequest("Nama titik apel wajib diisi".into()));
    }
    if let Some(latitude) = latitude
        && !(-90.0..=90.0).contains(&latitude)
    {
        return Err(AppError::Unprocessable("Koordinat tidak valid".into()));
    }
    if let Some(longitude) = longitude
        && !(-180.0..=180.0).contains(&longitude)
    {
        return Err(AppError::Unprocessable("Koordinat tidak valid".into()));
    }
    if let Some(radius) = radius
        && !(10..=5000).contains(&radius)
    {
        return Err(AppError::Unprocessable(
            "Radius harus antara 10 dan 5000 meter".into(),
        ));
    }
    Ok(())
}

pub async fn list_titik(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Vec<TitikApelDto>>> {
    if !boleh_kelola(&user) {
        return Err(AppError::Forbidden(
            "Hanya superuser, admin Polda, dan admin Polres yang dapat mengelola titik apel".into(),
        ));
    }
    let rows = titik_apel::list(&state.pool).await?;
    Ok(Json(rows.into_iter().map(TitikApelDto::from).collect()))
}

pub async fn titik_berdasarkan_kode(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(kode): Path<String>,
) -> AppResult<Json<TitikApelDto>> {
    let kode = kode.trim().to_uppercase();
    let rows = titik_apel::list_aktif(&state.pool).await?;
    let row = rows
        .into_iter()
        .find(|row| kode_titik(row.id) == kode)
        .ok_or_else(|| AppError::NotFound("Titik apel tidak ditemukan".into()))?;
    Ok(Json(row.into()))
}

#[derive(Debug, Deserialize)]
pub struct CreateTitikRequest {
    pub nama: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_m: Option<i32>,
    pub is_active: Option<bool>,
}

pub async fn create_titik(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateTitikRequest>,
) -> AppResult<Json<TitikApelDto>> {
    if !boleh_kelola(&user) {
        return Err(AppError::Forbidden(
            "Hanya superuser, admin Polda, dan admin Polres yang dapat mengelola titik apel".into(),
        ));
    }
    validasi(
        Some(&req.nama),
        Some(req.latitude),
        Some(req.longitude),
        req.radius_m,
    )?;
    let nama = req.nama.trim();
    let radius = req.radius_m.unwrap_or(20);
    let id = Uuid::now_v7();
    titik_apel::create(&state.pool, id, nama, req.latitude, req.longitude, radius).await?;
    if let Some(aktif) = req.is_active
        && !aktif
    {
        titik_apel::update(&state.pool, id, None, None, None, None, Some(false)).await?;
    }
    let row = titik_apel::find(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::Internal("titik apel gagal dibuat".into()))?;
    Ok(Json(row.into()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateTitikRequest {
    pub nama: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub radius_m: Option<i32>,
    pub is_active: Option<bool>,
}

pub async fn update_titik(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTitikRequest>,
) -> AppResult<Json<TitikApelDto>> {
    if !boleh_kelola(&user) {
        return Err(AppError::Forbidden(
            "Hanya superuser, admin Polda, dan admin Polres yang dapat mengelola titik apel".into(),
        ));
    }
    let _existing = titik_apel::find(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Titik apel tidak ditemukan".into()))?;
    validasi(
        req.nama.as_deref(),
        req.latitude,
        req.longitude,
        req.radius_m,
    )?;
    titik_apel::update(
        &state.pool,
        id,
        req.nama.as_deref().map(str::trim),
        req.latitude,
        req.longitude,
        req.radius_m,
        req.is_active,
    )
    .await?;
    let row = titik_apel::find(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Titik apel tidak ditemukan".into()))?;
    Ok(Json(row.into()))
}

pub async fn delete_titik(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    if !boleh_kelola(&user) {
        return Err(AppError::Forbidden(
            "Hanya superuser, admin Polda, dan admin Polres yang dapat mengelola titik apel".into(),
        ));
    }
    let _existing = titik_apel::find(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Titik apel tidak ditemukan".into()))?;
    titik_apel::soft_delete(&state.pool, id).await?;
    Ok(Json(serde_json::json!({ "message": "Titik apel dihapus" })))
}
