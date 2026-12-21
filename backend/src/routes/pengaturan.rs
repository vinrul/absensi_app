use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::routing::get;
use serde::Deserialize;
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::error::{AppError, AppResult};
use crate::repo::pengaturan::{self, MAKS_MENIT_BUKA, PengaturanAbsensiRow};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new().route("/jam-buka", get(get_jam_buka).put(update_jam_buka))
}

#[derive(Debug, serde::Serialize)]
pub struct JamBukaDto {
    pub menit_buka_absensi: i32,
    pub menit_buka_strong_point: i32,
    pub diperbarui_oleh: Option<Uuid>,
    pub diperbarui_oleh_nama: Option<String>,
    pub diperbarui_pada: Option<chrono::DateTime<chrono::Utc>>,
}

impl From<PengaturanAbsensiRow> for JamBukaDto {
    fn from(row: PengaturanAbsensiRow) -> Self {
        Self {
            menit_buka_absensi: row.menit_buka_absensi,
            menit_buka_strong_point: row.menit_buka_strong_point,
            diperbarui_oleh: row.diperbarui_oleh,
            diperbarui_oleh_nama: row.diperbarui_oleh_nama,
            diperbarui_pada: row.diperbarui_pada,
        }
    }
}

/// Baca pengaturan jam buka; khusus superuser (admin global).
pub async fn get_jam_buka(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<JamBukaDto>> {
    user.require_admin_global()?;
    Ok(Json(pengaturan::ambil(&state.pool).await?.into()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateJamBukaRequest {
    pub menit_buka_absensi: i32,
    pub menit_buka_strong_point: i32,
}

fn validasi_menit(nilai: i32, label: &str) -> AppResult<()> {
    if !(0..=MAKS_MENIT_BUKA).contains(&nilai) {
        return Err(AppError::Unprocessable(format!(
            "{label} harus antara 0 dan {MAKS_MENIT_BUKA} menit"
        )));
    }
    Ok(())
}

/// Ubah pengaturan jam buka; khusus superuser (admin global).
pub async fn update_jam_buka(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateJamBukaRequest>,
) -> AppResult<Json<JamBukaDto>> {
    user.require_admin_global()?;
    validasi_menit(req.menit_buka_absensi, "Menit buka absensi")?;
    validasi_menit(req.menit_buka_strong_point, "Menit buka strong point")?;

    let row = pengaturan::simpan(
        &state.pool,
        req.menit_buka_absensi,
        req.menit_buka_strong_point,
        user.id(),
    )
    .await?;
    Ok(Json(row.into()))
}

#[cfg(test)]
mod tests {
    use super::validasi_menit;

    #[test]
    fn menit_buka_dalam_batas_diterima() {
        assert!(validasi_menit(0, "Menit").is_ok());
        assert!(validasi_menit(30, "Menit").is_ok());
        assert!(validasi_menit(240, "Menit").is_ok());
    }

    #[test]
    fn menit_buka_di_luar_batas_ditolak() {
        assert!(validasi_menit(-1, "Menit").is_err());
        assert!(validasi_menit(241, "Menit").is_err());
    }
}
