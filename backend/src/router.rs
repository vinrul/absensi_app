use std::time::Duration;

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderName, HeaderValue, Method, StatusCode, header};
use axum::middleware::from_fn_with_state;
use axum::routing::get;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::compression::CompressionLayer;
use tower_http::cors::CorsLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;

use crate::middleware::{audit, rate_limit, versi};
use crate::routes;
use crate::service::storage;
use crate::state::AppState;

const MAX_BODY_BYTES: usize = 64 * 1024 * 1024;
/// Batas luar request agar unggah APK (±62,5 MB + multipart) tetap lolos;
/// route biasa tetap dibatasi `MAX_BODY_BYTES` oleh `DefaultBodyLimit`.
const MAX_REQUEST_BYTES: usize = storage::MAX_APK_UPLOAD_BYTES;

pub fn build(state: AppState) -> Router {
    let api = Router::new()
        .nest("/auth", routes::auth::routes())
        .nest("/satker", routes::satker::routes())
        .nest("/admin", routes::admin::routes())
        .nest("/personel", routes::personel::routes())
        .nest("/mutasi", routes::mutasi::routes())
        .nest("/robot", routes::robot::routes())
        .nest("/titik-dinas", routes::titik_dinas::routes())
        .nest("/titik-apel", routes::titik_apel::routes())
        .nest("/ph", routes::ph::routes())
        .nest("/operasi", routes::operasi::routes())
        .nest("/titik-operasi", routes::operasi::routes_titik())
        .nest("/absensi", routes::absensi::routes())
        .nest("/lokasi", routes::lokasi::routes())
        .nest("/rencana-kerja", routes::rencana::routes())
        .nest("/hasil-kerja", routes::hasil::routes())
        .nest("/output", routes::output::routes())
        .nest("/lampiran", routes::lampiran::routes())
        .nest("/files", routes::files::routes())
        .nest("/foto-wajah", routes::foto_wajah::routes())
        .nest("/periode", routes::periode::routes())
        .nest("/libur", routes::libur::routes())
        .nest(
            "/pengaturan",
            routes::pengaturan::routes()
                .merge(routes::akses_web_personel::routes())
                .merge(routes::versi_aplikasi::routes_pengaturan()),
        )
        .nest("/aplikasi", routes::versi_aplikasi::routes_publik())
        .nest("/penilaian", routes::penilaian::routes())
        .nest("/dashboard", routes::dashboard::routes())
        .nest("/laporan", routes::laporan::routes())
        .nest("/notifikasi", routes::notifikasi::routes())
        .nest("/push", routes::push::routes())
        .nest("/audit", routes::audit::routes())
        .route("/waktu", get(routes::waktu::sekarang));

    let api = if state.settings.allow_fake_time {
        api.nest("/dev", routes::dev::routes())
    } else {
        api
    };

    // Gerbang versi di dalam audit: penolakan 426 pada mutasi tetap tercatat,
    // sedangkan pembatas laju di luar audit.
    let api = api
        .with_state(state.clone())
        .layer(from_fn_with_state(state.clone(), versi::gerbang_versi))
        .layer(from_fn_with_state(state.clone(), audit::catat_mutasi));

    let api = if state.settings.rate_limit_enabled {
        api.layer(from_fn_with_state(state.clone(), rate_limit::batasi_laju))
    } else {
        api
    };

    let api = api.layer(DefaultBodyLimit::max(MAX_BODY_BYTES));

    let cors = build_cors(&state);

    Router::new()
        .route("/health", get(routes::health::health))
        .merge(routes::openapi::routes())
        .nest("/api/v1", api)
        .layer(PropagateRequestIdLayer::new(HeaderName::from_static(
            "x-request-id",
        )))
        .layer(SetRequestIdLayer::new(
            HeaderName::from_static("x-request-id"),
            MakeRequestUuid,
        ))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(120),
        ))
        .layer(RequestBodyLimitLayer::new(MAX_REQUEST_BYTES))
        .layer(CompressionLayer::new())
        .layer(CatchPanicLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

fn build_cors(state: &AppState) -> CorsLayer {
    let origins: Vec<HeaderValue> = state
        .settings
        .cors_origins
        .iter()
        .filter_map(|origin| HeaderValue::from_str(origin).ok())
        .collect();

    CorsLayer::new()
        .allow_origin(origins)
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::ACCEPT,
            HeaderName::from_static("x-request-id"),
        ])
        .expose_headers([HeaderName::from_static("x-request-id")])
}
