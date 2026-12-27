use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Multipart, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use axum::routing::{get, post, put};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::domain::enums::{KanalAplikasi, PlatformAplikasi};
use crate::error::{AppError, AppResult};
use crate::repo::versi_aplikasi::{self, VersiAplikasiRow};
use crate::service::storage::{MAX_APK_BYTES, MAX_APK_UPLOAD_BYTES};
use crate::service::versi_aplikasi::{self as service, HEADER_VERSION_CODE, KebijakanInput};
use crate::state::AppState;

/// Route publik untuk klien: harus berada di allowlist middleware versi.
pub fn routes_publik() -> Router<AppState> {
    Router::new()
        .route("/versi", get(versi_publik))
        .route("/apk/{nama}", get(unduh_apk))
}

/// Route pengelolaan khusus superuser (di-nest di `/pengaturan`).
pub fn routes_pengaturan() -> Router<AppState> {
    Router::new()
        .route("/versi-aplikasi", get(list_versi))
        .route(
            "/versi-aplikasi/upload-apk",
            post(upload_apk).layer(DefaultBodyLimit::max(MAX_APK_UPLOAD_BYTES)),
        )
        .route("/versi-aplikasi/{platform}/{channel}", put(ubah_versi))
}

#[derive(Debug, Serialize)]
pub struct UploadApkHasil {
    pub apk_url: String,
    pub apk_sha256: String,
    pub apk_size_bytes: i64,
    pub nama_file: String,
}

/// Unggah APK langsung dari dashboard superuser; SHA-256 dan ukuran dihitung server.
pub async fn upload_apk(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> AppResult<Json<UploadApkHasil>> {
    user.require_admin_global()?;

    let mut nama_asli: Option<String> = None;
    let mut isi: Option<Vec<u8>> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::Unprocessable("Data unggahan APK tidak valid".into()))?
    {
        let nama_field = field.name().unwrap_or_default().to_string();
        if nama_field != "file" && nama_field != "apk" {
            continue;
        }
        if let Some(nama) = field.file_name() {
            nama_asli = Some(nama.to_string());
        }
        let bytes = field.bytes().await.map_err(|_| {
            AppError::PayloadTooLarge(format!(
                "Ukuran APK melebihi batas {} MB",
                MAX_APK_BYTES / (1024 * 1024)
            ))
        })?;
        if bytes.len() > MAX_APK_BYTES {
            return Err(AppError::PayloadTooLarge(format!(
                "Ukuran APK melebihi batas {} MB",
                MAX_APK_BYTES / (1024 * 1024)
            )));
        }
        isi = Some(bytes.to_vec());
        break;
    }

    let data = isi.ok_or_else(|| AppError::Unprocessable("Field file APK wajib diisi".into()))?;
    if data.is_empty() {
        return Err(AppError::Unprocessable("Berkas APK kosong".into()));
    }
    if !data.starts_with(b"PK\x03\x04") {
        return Err(AppError::Unprocessable(
            "Berkas bukan APK valid (format ZIP/APK tidak dikenali)".into(),
        ));
    }

    let apk_sha256 = hex::encode(Sha256::digest(&data));
    let nama_dasar = service::nama_file_apk_aman(nama_asli.as_deref().unwrap_or("siap-bali.apk"));
    let nama_file = format!("{}-{}", Uuid::now_v7().simple(), nama_dasar);
    let key = format!("apk/{nama_file}");
    state.storage.save(&key, &data).await?;

    Ok(Json(UploadApkHasil {
        apk_url: format!("{}{}", service::APK_URL_PREFIX, nama_file),
        apk_sha256,
        apk_size_bytes: data.len() as i64,
        nama_file,
    }))
}

/// Unduh APK hasil unggahan (publik, tanpa login) untuk kanal sideload.
async fn unduh_apk(State(state): State<AppState>, Path(nama): Path<String>) -> AppResult<Response> {
    if !service::nama_apk_valid(&nama) {
        return Err(AppError::NotFound("APK tidak ditemukan".into()));
    }
    let bytes = state.storage.read(&format!("apk/{nama}")).await?;
    let mut response = Response::new(Body::from(bytes));
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/vnd.android.package-archive"),
    );
    response.headers_mut().insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=\"{nama}\""))
            .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=3600"),
    );
    Ok(response)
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
