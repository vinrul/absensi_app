use axum::Json;
use axum::Router;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::domain::enums::{AppRole, JenisMutasi, StatusMutasi};
use crate::error::{AppError, AppResult};
use crate::repo::mutasi::{
    self, MutasiItemRow, MutasiKeluarRow, MutasiListRow, MutasiRow, RiwayatMutasiRow,
};
use crate::repo::{ListResponse, pagination};
use crate::service::mutasi::{self as service_mutasi, BarisMutasiInput, BuatMutasiInput};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_mutasi).post(create_mutasi))
        .route("/keluar", get(list_keluar))
        .route("/personel/{personel_id}", get(riwayat_personel))
        .route("/{id}", get(detail_mutasi))
        .route("/{id}/batalkan", post(batalkan_mutasi))
}

fn pastikan_kelola_mutasi(user: &AuthUser) -> AppResult<()> {
    let boleh = user.is_admin_global()
        || user
            .role_scopes()
            .iter()
            .any(|r| r.role == AppRole::AdminPolda);
    if boleh {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "Hanya superuser dan admin Polda yang dapat mengelola mutasi personel".into(),
        ))
    }
}

// ---------------------------------------------------------------------- DTO

#[derive(Debug, Serialize)]
pub struct MutasiDto {
    pub id: Uuid,
    pub nomor_sk: Option<String>,
    pub tanggal_sk: Option<NaiveDate>,
    pub tanggal_mutasi: NaiveDate,
    pub keterangan: Option<String>,
    pub status: StatusMutasi,
    pub dibuat_oleh: Option<Uuid>,
    pub dibuat_oleh_nama: Option<String>,
    pub dibuat_at: DateTime<Utc>,
    pub diterapkan_at: Option<DateTime<Utc>>,
    pub alasan_gagal: Option<String>,
}

impl From<MutasiRow> for MutasiDto {
    fn from(row: MutasiRow) -> Self {
        Self {
            id: row.id,
            nomor_sk: row.nomor_sk,
            tanggal_sk: row.tanggal_sk,
            tanggal_mutasi: row.tanggal_mutasi,
            keterangan: row.keterangan,
            status: row.status,
            dibuat_oleh: row.dibuat_oleh,
            dibuat_oleh_nama: row.dibuat_oleh_nama,
            dibuat_at: row.dibuat_at,
            diterapkan_at: row.diterapkan_at,
            alasan_gagal: row.alasan_gagal,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MutasiListDto {
    pub id: Uuid,
    pub nomor_sk: Option<String>,
    pub tanggal_sk: Option<NaiveDate>,
    pub tanggal_mutasi: NaiveDate,
    pub keterangan: Option<String>,
    pub status: StatusMutasi,
    pub dibuat_oleh: Option<Uuid>,
    pub dibuat_oleh_nama: Option<String>,
    pub dibuat_at: DateTime<Utc>,
    pub diterapkan_at: Option<DateTime<Utc>>,
    pub alasan_gagal: Option<String>,
    pub jumlah_personel: i64,
    pub jumlah_dalam_polda: i64,
    pub jumlah_keluar_polda: i64,
    pub ringkasan_tujuan: String,
}

impl From<MutasiListRow> for MutasiListDto {
    fn from(row: MutasiListRow) -> Self {
        Self {
            id: row.id,
            nomor_sk: row.nomor_sk,
            tanggal_sk: row.tanggal_sk,
            tanggal_mutasi: row.tanggal_mutasi,
            keterangan: row.keterangan,
            status: row.status,
            dibuat_oleh: row.dibuat_oleh,
            dibuat_oleh_nama: row.dibuat_oleh_nama,
            dibuat_at: row.dibuat_at,
            diterapkan_at: row.diterapkan_at,
            alasan_gagal: row.alasan_gagal,
            jumlah_personel: row.jumlah_personel,
            jumlah_dalam_polda: row.jumlah_dalam_polda,
            jumlah_keluar_polda: row.jumlah_keluar_polda,
            ringkasan_tujuan: row.ringkasan_tujuan,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MutasiPersonelDto {
    pub id: Uuid,
    pub mutasi_id: Uuid,
    pub personel_id: Uuid,
    pub jenis: JenisMutasi,
    pub personel_nama: String,
    pub personel_nrp: String,
    pub personel_pangkat: String,
    pub personel_is_active: bool,
    pub satker_asal_id: Option<Uuid>,
    pub satker_asal_nama: Option<String>,
    pub unit_asal: Option<String>,
    pub jabatan_asal: Option<String>,
    pub atasan_asal_id: Option<Uuid>,
    pub satker_tujuan_id: Option<Uuid>,
    pub satker_tujuan_nama: Option<String>,
    pub instansi_tujuan: Option<String>,
    pub unit_tujuan: Option<String>,
    pub jabatan_tujuan: Option<String>,
    pub atasan_tujuan_id: Option<Uuid>,
    pub atasan_tujuan_nama: Option<String>,
}

impl From<MutasiItemRow> for MutasiPersonelDto {
    fn from(row: MutasiItemRow) -> Self {
        Self {
            id: row.id,
            mutasi_id: row.mutasi_id,
            personel_id: row.personel_id,
            jenis: row.jenis,
            personel_nama: row.personel_nama,
            personel_nrp: row.personel_nrp,
            personel_pangkat: row.personel_pangkat,
            personel_is_active: row.personel_is_active,
            satker_asal_id: row.satker_asal_id,
            satker_asal_nama: row.satker_asal_nama,
            unit_asal: row.unit_asal,
            jabatan_asal: row.jabatan_asal,
            atasan_asal_id: row.atasan_asal_id,
            satker_tujuan_id: row.satker_tujuan_id,
            satker_tujuan_nama: row.satker_tujuan_nama,
            instansi_tujuan: row.instansi_tujuan,
            unit_tujuan: row.unit_tujuan,
            jabatan_tujuan: row.jabatan_tujuan,
            atasan_tujuan_id: row.atasan_tujuan_id,
            atasan_tujuan_nama: row.atasan_tujuan_nama,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MutasiDetailDto {
    #[serde(flatten)]
    pub mutasi: MutasiDto,
    pub personel: Vec<MutasiPersonelDto>,
}

#[derive(Debug, Serialize)]
pub struct MutasiKeluarDto {
    pub id: Uuid,
    pub mutasi_id: Uuid,
    pub personel_id: Uuid,
    pub nrp: String,
    pub nama: String,
    pub pangkat: String,
    pub satker_asal_id: Option<Uuid>,
    pub satker_asal_nama: Option<String>,
    pub instansi_tujuan: Option<String>,
    pub tanggal_mutasi: NaiveDate,
    pub nomor_sk: Option<String>,
    pub tanggal_sk: Option<NaiveDate>,
    pub keterangan: Option<String>,
    pub diterapkan_at: Option<DateTime<Utc>>,
}

impl From<MutasiKeluarRow> for MutasiKeluarDto {
    fn from(row: MutasiKeluarRow) -> Self {
        Self {
            id: row.id,
            mutasi_id: row.mutasi_id,
            personel_id: row.personel_id,
            nrp: row.nrp,
            nama: row.nama,
            pangkat: row.pangkat,
            satker_asal_id: row.satker_asal_id,
            satker_asal_nama: row.satker_asal_nama,
            instansi_tujuan: row.instansi_tujuan,
            tanggal_mutasi: row.tanggal_mutasi,
            nomor_sk: row.nomor_sk,
            tanggal_sk: row.tanggal_sk,
            keterangan: row.keterangan,
            diterapkan_at: row.diterapkan_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub status: Option<StatusMutasi>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct KeluarQuery {
    pub q: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct BuatMutasiRequest {
    pub nomor_sk: Option<String>,
    pub tanggal_sk: Option<NaiveDate>,
    pub tanggal_mutasi: NaiveDate,
    pub keterangan: Option<String>,
    pub personel: Vec<MutasiPersonelRequest>,
}

#[derive(Debug, Deserialize)]
pub struct MutasiPersonelRequest {
    pub personel_id: Uuid,
    pub jenis: JenisMutasi,
    pub satker_tujuan_id: Option<Uuid>,
    pub instansi_tujuan: Option<String>,
    pub unit_tujuan: Option<String>,
    pub jabatan_tujuan: Option<String>,
    pub atasan_tujuan_id: Option<Uuid>,
}

async fn detail_dto(state: &AppState, id: Uuid) -> AppResult<MutasiDetailDto> {
    let header = mutasi::find(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Mutasi tidak ditemukan".into()))?;
    let items = mutasi::items(&state.pool, id).await?;
    Ok(MutasiDetailDto {
        mutasi: header.into(),
        personel: items.into_iter().map(MutasiPersonelDto::from).collect(),
    })
}

// ----------------------------------------------------------------- handlers

pub async fn list_mutasi(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListQuery>,
) -> AppResult<Json<ListResponse<MutasiListDto>>> {
    pastikan_kelola_mutasi(&user)?;
    let (page, per_page, offset) = pagination(query.page, query.per_page);
    let (rows, total) = mutasi::list(&state.pool, query.status, per_page, offset).await?;
    let data = rows.into_iter().map(MutasiListDto::from).collect();
    Ok(Json(ListResponse::new(data, page, per_page, total)))
}

pub async fn detail_mutasi(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<MutasiDetailDto>> {
    pastikan_kelola_mutasi(&user)?;
    Ok(Json(detail_dto(&state, id).await?))
}

pub async fn create_mutasi(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<BuatMutasiRequest>,
) -> AppResult<Json<MutasiDetailDto>> {
    pastikan_kelola_mutasi(&user)?;
    let input = BuatMutasiInput {
        nomor_sk: req.nomor_sk,
        tanggal_sk: req.tanggal_sk,
        tanggal_mutasi: req.tanggal_mutasi,
        keterangan: req.keterangan,
        personel: req
            .personel
            .into_iter()
            .map(|item| BarisMutasiInput {
                personel_id: item.personel_id,
                jenis: item.jenis,
                satker_tujuan_id: item.satker_tujuan_id,
                instansi_tujuan: item.instansi_tujuan,
                unit_tujuan: item.unit_tujuan,
                jabatan_tujuan: item.jabatan_tujuan,
                atasan_tujuan_id: item.atasan_tujuan_id,
            })
            .collect(),
    };
    let id = service_mutasi::buat_mutasi(&state, &user, input).await?;
    Ok(Json(detail_dto(&state, id).await?))
}

pub async fn batalkan_mutasi(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<MutasiDetailDto>> {
    pastikan_kelola_mutasi(&user)?;
    service_mutasi::batalkan(&state, id).await?;
    Ok(Json(detail_dto(&state, id).await?))
}

pub async fn list_keluar(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<KeluarQuery>,
) -> AppResult<Json<ListResponse<MutasiKeluarDto>>> {
    pastikan_kelola_mutasi(&user)?;
    let (page, per_page, offset) = pagination(query.page, query.per_page);
    let q = query.q.as_deref().map(str::trim).filter(|v| !v.is_empty());
    let (rows, total) = mutasi::list_keluar(&state.pool, q, per_page, offset).await?;
    let data = rows.into_iter().map(MutasiKeluarDto::from).collect();
    Ok(Json(ListResponse::new(data, page, per_page, total)))
}

pub async fn riwayat_personel(
    State(state): State<AppState>,
    user: AuthUser,
    Path(personel_id): Path<Uuid>,
) -> AppResult<Json<Vec<RiwayatMutasiRow>>> {
    pastikan_kelola_mutasi(&user)?;
    Ok(Json(
        mutasi::riwayat_personel(&state.pool, personel_id).await?,
    ))
}
