use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use serde_json::json;

/// Payload penolakan HTTP 426 saat versi aplikasi di bawah minimum.
#[derive(Debug, Clone, Serialize)]
pub struct AppUpdateRequired {
    pub message: String,
    pub platform: String,
    pub channel: String,
    pub min_version_code: i32,
    pub min_version_name: String,
    pub store_url: Option<String>,
    pub apk_url: Option<String>,
    pub apk_sha256: Option<String>,
}

impl std::fmt::Display for AppUpdateRequired {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{0}")]
    BadRequest(String),
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    Unprocessable(String),
    #[error("{0}")]
    PayloadTooLarge(String),
    #[error("{0}")]
    ServiceUnavailable(String),
    #[error("{0}")]
    UpgradeRequired(Box<AppUpdateRequired>),
    #[error("kesalahan internal")]
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl AppError {
    fn parts(&self) -> (StatusCode, &'static str) {
        match self {
            Self::BadRequest(_) => (StatusCode::BAD_REQUEST, "bad_request"),
            Self::Unauthorized(_) => (StatusCode::UNAUTHORIZED, "unauthorized"),
            Self::Forbidden(_) => (StatusCode::FORBIDDEN, "forbidden"),
            Self::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            Self::Unprocessable(_) => (StatusCode::UNPROCESSABLE_ENTITY, "unprocessable_entity"),
            Self::PayloadTooLarge(_) => (StatusCode::PAYLOAD_TOO_LARGE, "payload_too_large"),
            Self::ServiceUnavailable(_) => (StatusCode::SERVICE_UNAVAILABLE, "service_unavailable"),
            Self::UpgradeRequired(_) => (StatusCode::UPGRADE_REQUIRED, "app_update_required"),
            Self::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        if let Self::UpgradeRequired(info) = &self {
            let mut nilai = serde_json::to_value(info.as_ref()).unwrap_or_else(|_| json!({}));
            if let Some(objek) = nilai.as_object_mut() {
                objek.insert("code".into(), json!("app_update_required"));
            }
            return (
                StatusCode::UPGRADE_REQUIRED,
                Json(json!({ "error": nilai })),
            )
                .into_response();
        }

        let (status, code) = self.parts();

        let message = match &self {
            Self::Internal(detail) => {
                tracing::error!(detail = %detail, "internal error");
                "Terjadi kesalahan pada server".to_string()
            }
            other => other.to_string(),
        };

        (
            status,
            Json(json!({ "error": { "code": code, "message": message } })),
        )
            .into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => Self::NotFound("Data tidak ditemukan".into()),
            sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => {
                Self::Conflict("Data sudah ada".into())
            }
            sqlx::Error::Database(db) if db.code().as_deref() == Some("23503") => {
                Self::Unprocessable("Data terkait tidak ditemukan".into())
            }
            other => Self::Internal(format!("database: {other}")),
        }
    }
}

impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(_: jsonwebtoken::errors::Error) -> Self {
        Self::Unauthorized("Token tidak valid atau kedaluwarsa".into())
    }
}

impl From<argon2::password_hash::Error> for AppError {
    fn from(_: argon2::password_hash::Error) -> Self {
        Self::Internal("argon2".into())
    }
}

impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        Self::Internal(format!("io: {err}"))
    }
}
