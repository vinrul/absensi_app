use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::routing::{get, put};
use serde::{Deserialize, Serialize};

use crate::auth::extractor::AuthUser;
use crate::domain::enums::{KanalAplikasi, PlatformAplikasi};
use crate::error::{AppError, AppResult};
use crate::repo::versi_aplikasi::{self, VersiAplikasiRow};
use crate::service::versi_aplikasi::{self as service, HEADER_VERSION_CODE, KebijakanInput};
use crate::state::AppState;

/// Route publik untuk klien: harus berada di allowlist middleware versi.
pub fn routes_publik() -> Router<AppState> {
    Router::new().route("/versi", get(versi_publik))
}

/// Route pengelolaan khusus superuser (di-nest di `/pengaturan`).
pub fn routes_pengaturan() -> Router<AppState> {
    Router::new()
        .route("/versi-aplikasi", get(list_versi))
        .route("/versi-aplikasi/{platform}/{channel}", put(ubah_versi))
}

#[derive(Debug, Deserialize)]
pub struct VersiQuery {
    pub platform: String,
    pub channel: Option<String>,
}

fn parse_platform_channel(
    platform_raw: &str,
    channel_raw: Option<&str>,
) -> AppResult<(PlatformAplikasi, KanalAplikasi)> {
    let platform = PlatformAplikasi::dari_str(platform_raw).ok_or_else(|| {
        AppError::Unprocessable(format!(
            "Platform tidak dikenal: {platform_raw} (gunakan android|ios)"
        ))
    })?;
    let channel = match channel_raw.map(str::trim).filter(|v| !v.is_empty()) {
        Some(raw) => KanalAplikasi::dari_str(raw).ok_or_else(|| {
            AppError::Unprocessable(format!(
                "Channel tidak dikenal: {raw} (gunakan play|apk|appstore)"
            ))
        })?,
        None => platform.kanal_bawaan(),
    };
    if !platform.kanal_cocok(channel) {
        return Err(AppError::Unprocessable(format!(
            "Channel {} tidak berlaku untuk platform {}",
            channel.as_str(),
            platform.as_str()
        )));
    }
    Ok((platform, channel))
}

#[derive(Debug, Serialize)]
pub struct VersiPublikDto {
    pub platform: PlatformAplikasi,
    pub channel: KanalAplikasi,
    pub min_version_code: i32,
    pub min_version_name: String,
    pub latest_version_code: i32,
    pub latest_version_name: String,
    pub penegakan_aktif: bool,
    pub wajib_update: bool,
    pub store_url: Option<String>,
    pub apk_url: Option<String>,
    pub apk_sha256: Option<String>,
    pub apk_size_bytes: Option<i64>,
    pub catatan_rilis: Option<String>,
}

/// Baca kebijakan versi untuk klien (publik, tanpa cek versi).
pub async fn versi_publik(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<VersiQuery>,
) -> AppResult<Json<VersiPublikDto>> {
    let (platform, channel) = parse_platform_channel(&query.platform, query.channel.as_deref())?;
    let row = versi_aplikasi::find(&state.pool, platform.as_str(), channel.as_str())
        .await?
        .ok_or_else(|| {
            AppError::NotFound("Kebijakan versi untuk platform/kanal tersebut belum diatur".into())
        })?;

    let version_code = headers
        .get(HEADER_VERSION_CODE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<i32>().ok());
    let penegakan_aktif = service::penegakan_aktif(state.settings.version_gate_enabled, row.aktif);
    let wajib_update =
        service::wajib_update_endpoint(penegakan_aktif, version_code, row.min_version_code);

    Ok(Json(VersiPublikDto {
        platform,
        channel,
        min_version_code: row.min_version_code,
        min_version_name: row.min_version_name,
        latest_version_code: row.latest_version_code,
        latest_version_name: row.latest_version_name,
        penegakan_aktif,
        wajib_update,
        store_url: row.store_url,
        apk_url: row.apk_url,
        apk_sha256: row.apk_sha256,
        apk_size_bytes: row.apk_size_bytes,
        catatan_rilis: row.catatan_rilis,
    }))
}

/// Daftar seluruh kebijakan versi; khusus superuser (admin global).
pub async fn list_versi(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Vec<VersiAplikasiRow>>> {
    user.require_admin_global()?;
    Ok(Json(versi_aplikasi::list(&state.pool).await?))
}

/// Ubah kebijakan satu platform/kanal; khusus superuser (admin global).
pub async fn ubah_versi(
    State(state): State<AppState>,
    user: AuthUser,
    Path((platform_raw, channel_raw)): Path<(String, String)>,
    Json(input): Json<KebijakanInput>,
) -> AppResult<Json<VersiAplikasiRow>> {
    user.require_admin_global()?;
    let (platform, channel) = parse_platform_channel(&platform_raw, Some(&channel_raw))?;
    let kebijakan = service::validasi_kebijakan(platform, channel, input)?;
    versi_aplikasi::upsert(
        &state.pool,
        platform.as_str(),
        channel.as_str(),
        &kebijakan,
        user.id(),
    )
    .await?;
    let row = versi_aplikasi::find(&state.pool, platform.as_str(), channel.as_str())
        .await?
        .ok_or_else(|| AppError::Internal("kebijakan versi gagal dibaca ulang".into()))?;
    Ok(Json(row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_platform_channel_memakai_bawaan_dan_menolak_kombinasi_salah() {
        let (p, c) = parse_platform_channel("android", None).expect("android sah");
        assert_eq!(p, PlatformAplikasi::Android);
        assert_eq!(c, KanalAplikasi::Play);

        let (p, c) = parse_platform_channel("ios", Some("appstore")).expect("ios sah");
        assert_eq!(p, PlatformAplikasi::Ios);
        assert_eq!(c, KanalAplikasi::Appstore);

        assert!(parse_platform_channel("android", Some("appstore")).is_err());
        assert!(parse_platform_channel("ios", Some("apk")).is_err());
        assert!(parse_platform_channel("windows", None).is_err());
        assert!(parse_platform_channel("android", Some("web")).is_err());
    }
}
