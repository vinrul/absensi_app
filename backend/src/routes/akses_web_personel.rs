use std::collections::HashSet;

use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::domain::enums::JenisAkun;
use crate::error::{AppError, AppResult};
use crate::repo::akses_web_personel::{self, AksesWebPersonelRow};
use crate::repo::personel::{self, PersonelRow};
use crate::repo::{ListResponse, pagination};
use crate::service::waktu;
use crate::state::AppState;

const MAKS_IMPOR: usize = 1000;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/akses-web-personel", get(list_akses).post(tambah_akses))
        .route("/akses-web-personel/impor", post(impor_akses))
        .route(
            "/akses-web-personel/{personel_id}",
            patch(ubah_akses).delete(hapus_akses),
        )
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub q: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

fn bersihkan(nilai: Option<String>) -> Option<String> {
    nilai
        .map(|teks| teks.trim().to_string())
        .filter(|teks| !teks.is_empty())
}

fn validasi_berlaku(
    tanggal: Option<NaiveDate>,
    hari_ini: NaiveDate,
) -> AppResult<Option<NaiveDate>> {
    if let Some(tanggal) = tanggal
        && tanggal < hari_ini
    {
        return Err(AppError::Unprocessable(
            "Tanggal berlaku tidak boleh sebelum hari ini".into(),
        ));
    }
    Ok(tanggal)
}

async fn pastikan_personel_boleh(
    state: &AppState,
    personel_id: Option<Uuid>,
    nrp: Option<&str>,
) -> AppResult<PersonelRow> {
    let orang = match (personel_id, nrp.map(str::trim).filter(|v| !v.is_empty())) {
        (Some(id), _) => personel::find_by_id(&state.pool, id)
            .await?
            .ok_or_else(|| AppError::NotFound("Personel tidak ditemukan".into()))?,
        (None, Some(nrp)) => personel::find_by_nrp(&state.pool, nrp)
            .await?
            .ok_or_else(|| {
                AppError::NotFound("Personel dengan NRP tersebut tidak ditemukan".into())
            })?,
        (None, None) => {
            return Err(AppError::Unprocessable(
                "Isi personel_id atau NRP personel".into(),
            ));
        }
    };

    if orang.jenis_akun != JenisAkun::Personel {
        return Err(AppError::Unprocessable(
            "Akun admin tidak dapat diberi akses web personel".into(),
        ));
    }
    if !orang.is_active {
        return Err(AppError::Unprocessable(
            "Personel nonaktif tidak dapat diberi akses web personel".into(),
        ));
    }
    Ok(orang)
}

pub async fn list_akses(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListQuery>,
) -> AppResult<Json<ListResponse<AksesWebPersonelRow>>> {
    user.require_admin_global()?;
    let (page, per_page, offset) = pagination(query.page, query.per_page);
    let q = query.q.as_deref().map(str::trim).filter(|v| !v.is_empty());
    let (rows, total) = akses_web_personel::list(&state.pool, q, per_page, offset).await?;
    Ok(Json(ListResponse::new(rows, page, per_page, total)))
}

#[derive(Debug, Deserialize)]
pub struct TambahRequest {
    pub personel_id: Option<Uuid>,
    pub nrp: Option<String>,
    pub keterangan: Option<String>,
    pub berlaku_sampai: Option<NaiveDate>,
}

pub async fn tambah_akses(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<TambahRequest>,
) -> AppResult<Json<AksesWebPersonelRow>> {
    user.require_admin_global()?;
    let hari_ini = waktu::hari_ini_wita();
    let berlaku_sampai = validasi_berlaku(req.berlaku_sampai, hari_ini)?;
    let orang = pastikan_personel_boleh(&state, req.personel_id, req.nrp.as_deref()).await?;
    let keterangan = bersihkan(req.keterangan);

    akses_web_personel::tambah(
        &state.pool,
        orang.id,
        keterangan.as_deref(),
        berlaku_sampai,
        user.id(),
    )
    .await?;

    let row = akses_web_personel::find_row(&state.pool, orang.id)
        .await?
        .ok_or_else(|| AppError::Internal("data allowlist web personel gagal dibaca".into()))?;
    Ok(Json(row))
}

#[derive(Debug, Deserialize)]
pub struct UbahRequest {
    pub aktif: Option<bool>,
    pub keterangan: Option<String>,
    pub berlaku_sampai: Option<NaiveDate>,
    pub hapus_berlaku_sampai: Option<bool>,
}

pub async fn ubah_akses(
    State(state): State<AppState>,
    user: AuthUser,
    Path(personel_id): Path<Uuid>,
    Json(req): Json<UbahRequest>,
) -> AppResult<Json<AksesWebPersonelRow>> {
    user.require_admin_global()?;
    let hapus_berlaku = req.hapus_berlaku_sampai.unwrap_or(false);
    if req.aktif.is_none()
        && req.keterangan.is_none()
        && req.berlaku_sampai.is_none()
        && !hapus_berlaku
    {
        return Err(AppError::Unprocessable(
            "Tidak ada perubahan yang dikirim".into(),
        ));
    }
    if hapus_berlaku && req.berlaku_sampai.is_some() {
        return Err(AppError::Unprocessable(
            "Pilih salah satu: hapus masa berlaku atau isi tanggal berlaku".into(),
        ));
    }
    let hari_ini = waktu::hari_ini_wita();
    let berlaku_sampai = validasi_berlaku(req.berlaku_sampai, hari_ini)?;
    let ubah_keterangan = req.keterangan.is_some();
    let keterangan = bersihkan(req.keterangan);

    let terubah = akses_web_personel::ubah(
        &state.pool,
        personel_id,
        req.aktif,
        ubah_keterangan,
        keterangan.as_deref(),
        hapus_berlaku,
        berlaku_sampai,
    )
    .await?;
    if !terubah {
        return Err(AppError::NotFound(
            "Entri akses web personel tidak ditemukan".into(),
        ));
    }
    if req.aktif == Some(false) {
        akses_web_personel::cabut_refresh_web(&state.pool, personel_id).await?;
    }

    let row = akses_web_personel::find_row(&state.pool, personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Entri akses web personel tidak ditemukan".into()))?;
    Ok(Json(row))
}

pub async fn hapus_akses(
    State(state): State<AppState>,
    user: AuthUser,
    Path(personel_id): Path<Uuid>,
) -> AppResult<StatusCode> {
    user.require_admin_global()?;
    if !akses_web_personel::hapus(&state.pool, personel_id).await? {
        return Err(AppError::NotFound(
            "Entri akses web personel tidak ditemukan".into(),
        ));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct ImporRequest {
    pub nrp: Vec<String>,
    pub keterangan: Option<String>,
    pub berlaku_sampai: Option<NaiveDate>,
}

#[derive(Debug, Serialize)]
pub struct ImporDitolak {
    pub nrp: String,
    pub alasan: String,
}

#[derive(Debug, Serialize)]
pub struct ImporHasil {
    pub ditambahkan: Vec<String>,
    pub sudah_ada: Vec<String>,
    pub tidak_ditemukan: Vec<String>,
    pub ditolak: Vec<ImporDitolak>,
}

pub async fn impor_akses(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<ImporRequest>,
) -> AppResult<Json<ImporHasil>> {
    user.require_admin_global()?;
    if req.nrp.is_empty() {
        return Err(AppError::Unprocessable(
            "Daftar NRP tidak boleh kosong".into(),
        ));
    }
    if req.nrp.len() > MAKS_IMPOR {
        return Err(AppError::Unprocessable(format!(
            "Maksimal {MAKS_IMPOR} NRP per impor"
        )));
    }
    let hari_ini = waktu::hari_ini_wita();
    let berlaku_sampai = validasi_berlaku(req.berlaku_sampai, hari_ini)?;
    let keterangan = bersihkan(req.keterangan);

    let mut dilihat = HashSet::new();
    let mut hasil = ImporHasil {
        ditambahkan: Vec::new(),
        sudah_ada: Vec::new(),
        tidak_ditemukan: Vec::new(),
        ditolak: Vec::new(),
    };

    for nrp_mentah in req.nrp {
        let nrp = nrp_mentah.trim().to_string();
        if nrp.is_empty() {
            continue;
        }
        if !dilihat.insert(nrp.clone()) {
            continue;
        }
        let Some(orang) = personel::find_by_nrp(&state.pool, &nrp).await? else {
            hasil.tidak_ditemukan.push(nrp);
            continue;
        };
        if orang.jenis_akun != JenisAkun::Personel {
            hasil.ditolak.push(ImporDitolak {
                nrp,
                alasan: "Akun admin tidak dapat diberi akses web personel".into(),
            });
            continue;
        }
        if !orang.is_active {
            hasil.ditolak.push(ImporDitolak {
                nrp,
                alasan: "Personel nonaktif".into(),
            });
            continue;
        }
        if akses_web_personel::sudah_terdaftar(&state.pool, orang.id).await? {
            hasil.sudah_ada.push(nrp);
            continue;
        }
        akses_web_personel::tambah(
            &state.pool,
            orang.id,
            keterangan.as_deref(),
            berlaku_sampai,
            user.id(),
        )
        .await?;
        hasil.ditambahkan.push(nrp);
    }

    Ok(Json(hasil))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validasi_berlaku_menolak_tanggal_lampau() {
        let hari_ini = NaiveDate::from_ymd_opt(2026, 12, 23).expect("tanggal valid");
        let kemarin = NaiveDate::from_ymd_opt(2026, 12, 22).expect("tanggal valid");
        assert!(validasi_berlaku(Some(kemarin), hari_ini).is_err());
        assert!(validasi_berlaku(Some(hari_ini), hari_ini).is_ok());
        assert!(validasi_berlaku(None, hari_ini).is_ok());
    }

    #[test]
    fn bersihkan_mengosongkan_teks_spasi() {
        assert_eq!(bersihkan(Some("  ".into())), None);
        assert_eq!(
            bersihkan(Some(" iPhone 7 ".into())),
            Some("iPhone 7".into())
        );
    }
}
