use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::routing::post;
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::domain::enums::JenisAkun;
use crate::error::{AppError, AppResult};
use crate::repo::push::{self, PlatformPush};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/token", post(simpan_token).delete(hapus_token))
}

#[derive(Debug, Deserialize)]
pub struct TokenRequest {
    pub token: String,
    pub platform: PlatformPush,
    pub device_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct HapusTokenRequest {
    pub token: String,
}

fn validasi_token(token: &str) -> AppResult<&str> {
    let token = token.trim();
    if token.is_empty() || token.chars().count() > 4096 || token.chars().any(char::is_whitespace) {
        return Err(AppError::Unprocessable("Token push tidak valid".into()));
    }
    Ok(token)
}

fn pastikan_personel(user: &AuthUser) -> AppResult<()> {
    if user.claims().jenis_akun != JenisAkun::Personel {
        return Err(AppError::Forbidden(
            "Token push hanya untuk akun personel".into(),
        ));
    }
    Ok(())
}

/// Simpan/segarkan token FCM perangkat milik pengguna yang sedang login.
pub async fn simpan_token(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<TokenRequest>,
) -> AppResult<Json<serde_json::Value>> {
    pastikan_personel(&user)?;
    let token = validasi_token(&req.token)?;
    let device_id = req
        .device_id
        .as_deref()
        .map(str::trim)
        .filter(|nilai| !nilai.is_empty())
        .map(|nilai| nilai.chars().take(128).collect::<String>());

    push::simpan_token(
        &state.pool,
        Uuid::now_v7(),
        user.id(),
        token,
        req.platform,
        device_id.as_deref(),
    )
    .await?;

    Ok(Json(serde_json::json!({
        "message": "Token push tersimpan",
        "platform": req.platform.as_str(),
    })))
}

/// Nonaktifkan token FCM perangkat milik sendiri (dipanggil saat logout).
pub async fn hapus_token(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<HapusTokenRequest>,
) -> AppResult<Json<serde_json::Value>> {
    pastikan_personel(&user)?;
    let token = validasi_token(&req.token)?;
    push::hapus_token(&state.pool, user.id(), token).await?;
    Ok(Json(serde_json::json!({
        "message": "Token push dinonaktifkan",
    })))
}
