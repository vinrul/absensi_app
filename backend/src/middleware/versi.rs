use axum::extract::{Request, State};
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::auth::jwt;
use crate::error::AppResult;
use crate::service::versi_aplikasi;
use crate::state::AppState;

/// Jalur yang tidak diperiksa gerbang versi. `/auth/login` dikecualikan di sini
/// dan diperiksa di handler login karena identitas platform dapat berasal dari
/// field body `client` (kompatibilitas aplikasi lama tanpa header versi).
fn dikecualikan(jalur: &str) -> bool {
    matches!(
        jalur,
        "/api/v1/waktu" | "/api/v1/aplikasi/versi" | "/api/v1/auth/login"
    ) || jalur == "/api/v1/dev"
        || jalur.starts_with("/api/v1/dev/")
        || jalur.starts_with("/api/v1/aplikasi/apk/")
}

async fn periksa(state: &AppState, headers: &HeaderMap) -> AppResult<()> {
    if let Some(info) = versi_aplikasi::baca_header(headers)? {
        return versi_aplikasi::cek_atau_tolak(
            state,
            info.platform,
            info.channel,
            info.version_code,
        )
        .await;
    }

    // Tanpa header: hanya sesi mobile Android/iOS yang diperiksa. Dashboard web
    // dan web personel tidak terkena gerbang versi aplikasi.
    let Some(token) = jwt::bearer_token(headers) else {
        return Ok(());
    };
    let Ok(claims) = jwt::decode(&token, &state.settings.jwt_secret) else {
        return Ok(());
    };
    let Some((platform, channel, version_code)) = versi_aplikasi::info_dari_claims(&claims) else {
        return Ok(());
    };
    versi_aplikasi::cek_atau_tolak(state, platform, channel, version_code).await
}

/// Middleware penegakan versi minimum aplikasi (HTTP 426).
pub async fn gerbang_versi(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    if !state.settings.version_gate_enabled {
        return next.run(request).await;
    }
    if dikecualikan(request.uri().path()) {
        return next.run(request).await;
    }
    // Salin header agar tidak meminjam `Request` (tidak Sync) di sepanjang await.
    let headers = request.headers().clone();
    match periksa(&state, &headers).await {
        Ok(()) => next.run(request).await,
        Err(galat) => galat.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::dikecualikan;

    #[test]
    fn jalur_publik_dan_dev_dikecualikan() {
        assert!(dikecualikan("/api/v1/waktu"));
        assert!(dikecualikan("/api/v1/aplikasi/versi"));
        assert!(dikecualikan("/api/v1/auth/login"));
        assert!(dikecualikan("/api/v1/dev/waktu"));
        assert!(dikecualikan("/api/v1/aplikasi/apk/abc.apk"));
        assert!(!dikecualikan("/api/v1/absensi"));
        assert!(!dikecualikan("/api/v1/auth/refresh"));
        assert!(!dikecualikan("/api/v1/pengaturan/versi-aplikasi"));
    }
}
