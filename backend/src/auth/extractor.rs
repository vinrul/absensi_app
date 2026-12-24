use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::auth::jwt::{self, Claims};
use crate::domain::enums::{AppRole, KanalLogin};
use crate::error::{AppError, AppResult};
use crate::repo::akses_web_personel;
use crate::repo::personel::{self, RoleScopeRow};
use crate::service::akses;
use crate::service::waktu;
use crate::state::AppState;

pub struct AuthUser {
    claims: Claims,
    role_scopes: Vec<RoleScopeRow>,
    satker_akses: Vec<Uuid>,
}

impl AuthUser {
    pub fn claims(&self) -> &Claims {
        &self.claims
    }

    pub fn id(&self) -> Uuid {
        self.claims.sub
    }

    /// Kanal klien sesi ini; `None` untuk token lama sebelum kolom kanal ditambahkan.
    pub fn kanal(&self) -> Option<KanalLogin> {
        self.claims.kanal
    }

    pub fn role_scopes(&self) -> &[RoleScopeRow] {
        &self.role_scopes
    }

    pub fn satker_akses(&self) -> &[Uuid] {
        &self.satker_akses
    }

    pub fn is_admin_global(&self) -> bool {
        self.claims.is_admin_global()
    }

    pub fn is_admin_any(&self) -> bool {
        self.role_scopes.iter().any(|r| r.role.admin_any())
    }

    pub fn is_pimpinan_any(&self) -> bool {
        self.role_scopes.iter().any(|r| r.role.pimpinan_any())
    }

    pub fn is_atasan(&self) -> bool {
        self.role_scopes.iter().any(|r| r.role == AppRole::Atasan)
    }

    pub fn require_satker(&self, satker_id: Uuid) -> AppResult<()> {
        if self.satker_akses.contains(&satker_id) {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Anda tidak berhak mengakses data satker lain".into(),
            ))
        }
    }

    pub fn require_admin_global(&self) -> AppResult<()> {
        if self.is_admin_global() {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Aksi ini hanya untuk admin global".into(),
            ))
        }
    }

    /// Audit log hanya dapat dibuka admin global dan admin Polda.
    pub fn require_audit(&self) -> AppResult<()> {
        let diizinkan =
            self.is_admin_global() || self.role_scopes.iter().any(|r| r.role.admin_audit());
        if diizinkan {
            Ok(())
        } else {
            Err(AppError::Forbidden(
                "Audit log hanya untuk admin global dan admin Polda".into(),
            ))
        }
    }
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> AppResult<Self> {
        let token = jwt::bearer_token(&parts.headers)
            .ok_or_else(|| AppError::Unauthorized("Header Authorization tidak ditemukan".into()))?;

        let claims = jwt::decode(&token, &state.settings.jwt_secret)?;
        if claims.kanal == Some(KanalLogin::PersonelWeb)
            && state.settings.web_personel_allowlist_enabled
        {
            let ada_di_allowlist =
                akses_web_personel::boleh_login(&state.pool, claims.sub, waktu::hari_ini_wita())
                    .await?;
            if !akses::web_personel_diizinkan(true, ada_di_allowlist) {
                return Err(AppError::Forbidden(
                    akses::PESAN_WEB_PERSONEL_DITOLAK.into(),
                ));
            }
        }
        let role_scopes = personel::role_scopes(&state.pool, claims.sub).await?;
        let satker_akses =
            akses::hitung_satker_akses(&state.pool, claims.sub, &role_scopes).await?;
        Ok(AuthUser {
            claims,
            role_scopes,
            satker_akses,
        })
    }
}

/// Opsional: dipakai pada endpoint yang boleh diakses tanpa login tetapi
/// memberi perilaku berbeda bila sesi ada.
pub struct MaybeAuthUser(pub Option<Claims>);

impl FromRequestParts<AppState> for MaybeAuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> AppResult<Self> {
        let Some(token) = jwt::bearer_token(&parts.headers) else {
            return Ok(MaybeAuthUser(None));
        };
        Ok(MaybeAuthUser(
            jwt::decode(&token, &state.settings.jwt_secret).ok(),
        ))
    }
}
