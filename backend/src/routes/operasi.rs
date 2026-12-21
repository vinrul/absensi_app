use std::collections::HashSet;

use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use axum::routing::{get, patch};
use chrono::{Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::domain::enums::AppRole;
use crate::error::{AppError, AppResult};
use crate::repo::operasi::{self, OperasiRow, RekapOperasiAbsensiRow, TitikOperasiRow};
use crate::repo::personel;
use crate::routes::personel::scope_for;
use crate::routes::titik_dinas::kode_titik;
use crate::service::{geofence, laporan, pdf, waktu};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_operasi).post(create_operasi))
        .route("/rekap-harian", get(rekap_harian))
        .route("/rekap-harian/ekspor", get(ekspor_rekap_harian_pdf))
        .route("/rekap", get(rekap_rentang))
        .route("/rekap/ekspor", get(ekspor_rekap_pdf))
        .route("/{id}", patch(update_operasi).delete(delete_operasi))
}

pub fn routes_titik() -> Router<AppState> {
    Router::new()
        .route("/", get(list_titik).post(create_titik))
        .route("/{id}", patch(update_titik).delete(delete_titik))
}

// ---------------------------------------------------------------------- izin

fn boleh_kelola_operasi(user: &AuthUser) -> bool {
    user.is_admin_global()
        || user
            .role_scopes()
            .iter()
            .any(|r| matches!(r.role, AppRole::AdminPolda | AppRole::AdminPolres))
}

fn pastikan_kelola_operasi(user: &AuthUser) -> AppResult<()> {
    if boleh_kelola_operasi(user) {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "Hanya superuser, admin Polda, dan admin Polres yang dapat mengelola operasi".into(),
        ))
    }
}

fn pastikan_rekap_operasi(user: &AuthUser) -> AppResult<()> {
    if user.is_admin_any() || user.is_pimpinan_any() || user.is_atasan() {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "Rekap operasi hanya untuk atasan, pimpinan, atau admin".into(),
        ))
    }
}

// ---------------------------------------------------------------------- DTO

#[derive(Debug, Serialize)]
pub struct OperasiDto {
    pub id: Uuid,
    pub nama: String,
    pub tanggal_mulai: NaiveDate,
    pub tanggal_selesai: NaiveDate,
    pub jumlah_titik: i64,
    pub aktif_hari_ini: bool,
}

impl From<OperasiRow> for OperasiDto {
    fn from(row: OperasiRow) -> Self {
        let hari_ini = waktu::hari_ini_wita();
        Self {
            aktif_hari_ini: row.tanggal_mulai <= hari_ini && hari_ini <= row.tanggal_selesai,
            id: row.id,
            nama: row.nama,
            tanggal_mulai: row.tanggal_mulai,
            tanggal_selesai: row.tanggal_selesai,
            jumlah_titik: row.jumlah_titik,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TitikOperasiDto {
    pub id: Uuid,
    pub operasi_id: Uuid,
    pub operasi_nama: String,
    pub nama: String,
    pub alamat: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_m: i32,
    pub is_active: bool,
    /// Kode pendek stabil untuk identifikasi titik operasi.
    pub kode: String,
}

impl From<TitikOperasiRow> for TitikOperasiDto {
    fn from(row: TitikOperasiRow) -> Self {
        Self {
            kode: kode_titik(row.id),
            id: row.id,
            operasi_id: row.operasi_id,
            operasi_nama: row.operasi_nama,
            nama: row.nama,
            alamat: row.alamat,
            latitude: row.latitude,
            longitude: row.longitude,
            radius_m: row.radius_m,
            is_active: row.is_active,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct OperasiRingkasDto {
    pub id: Uuid,
    pub nama: String,
    pub tanggal_mulai: NaiveDate,
    pub tanggal_selesai: NaiveDate,
}

impl From<&OperasiRow> for OperasiRingkasDto {
    fn from(row: &OperasiRow) -> Self {
        Self {
            id: row.id,
            nama: row.nama.clone(),
            tanggal_mulai: row.tanggal_mulai,
            tanggal_selesai: row.tanggal_selesai,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RentangOperasiDto {
    pub dari: NaiveDate,
    pub sampai: NaiveDate,
}

#[derive(Debug, Default, Serialize)]
pub struct RingkasanRekapOperasiDto {
    pub jumlah_sesi: i64,
    pub jumlah_personel: i64,
    pub dalam_radius: i64,
    pub di_luar_radius: i64,
    pub tanpa_titik: i64,
    pub belum_checkout: i64,
}

#[derive(Debug, Serialize)]
pub struct RekapOperasiRowDto {
    pub absensi_id: Uuid,
    pub personel_id: Uuid,
    pub nama: String,
    pub nrp: String,
    pub pangkat: String,
    pub unit: Option<String>,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub tanggal: NaiveDate,
    pub masuk_jam: String,
    pub pulang_jam: Option<String>,
    pub pulang_tanggal: Option<NaiveDate>,
    pub menit_durasi: Option<i64>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub titik_operasi_id: Option<Uuid>,
    pub titik_operasi_nama: Option<String>,
    pub titik_operasi_latitude: Option<f64>,
    pub titik_operasi_longitude: Option<f64>,
    pub radius_m: Option<i32>,
    pub jarak_m: Option<f64>,
    pub dalam_radius: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct RekapOperasiResponse {
    pub operasi: OperasiRingkasDto,
    pub rentang: RentangOperasiDto,
    pub di_luar_rentang: bool,
    pub data: Vec<RekapOperasiRowDto>,
    pub ringkasan: RingkasanRekapOperasiDto,
}

// --------------------------------------------------------------- validasi

fn validasi_nama(nama: &str) -> AppResult<&str> {
    let nama = nama.trim();
    if nama.is_empty() {
        return Err(AppError::BadRequest("Nama operasi wajib diisi".into()));
    }
    if nama.chars().count() > 200 {
        return Err(AppError::Unprocessable(
            "Nama operasi maksimal 200 karakter".into(),
        ));
    }
    Ok(nama)
}

fn validasi_tanggal(tanggal_mulai: NaiveDate, tanggal_selesai: NaiveDate) -> AppResult<()> {
    if tanggal_selesai < tanggal_mulai {
        return Err(AppError::Unprocessable(
            "Tanggal selesai tidak boleh sebelum tanggal mulai".into(),
        ));
    }
    Ok(())
}

fn validasi_titik(
    nama: Option<&str>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    radius: Option<i32>,
) -> AppResult<()> {
    if let Some(nama) = nama
        && nama.trim().is_empty()
    {
        return Err(AppError::BadRequest(
            "Nama titik operasi wajib diisi".into(),
        ));
    }
    if let Some(latitude) = latitude
        && !(-90.0..=90.0).contains(&latitude)
    {
        return Err(AppError::Unprocessable("Koordinat tidak valid".into()));
    }
    if let Some(longitude) = longitude
        && !(-180.0..=180.0).contains(&longitude)
    {
        return Err(AppError::Unprocessable("Koordinat tidak valid".into()));
    }
    if let Some(radius) = radius
        && !(10..=5000).contains(&radius)
    {
        return Err(AppError::Unprocessable(
            "Radius harus antara 10 dan 5000 meter".into(),
        ));
    }
    Ok(())
}

async fn operasi_atau_404(state: &AppState, id: Uuid) -> AppResult<OperasiRow> {
    operasi::find_operasi(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Operasi tidak ditemukan".into()))
}

// ---------------------------------------------------------- CRUD operasi

pub async fn list_operasi(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Vec<OperasiDto>>> {
    pastikan_rekap_operasi(&user)?;
    let rows = operasi::list_operasi(&state.pool).await?;
    Ok(Json(rows.into_iter().map(OperasiDto::from).collect()))
}

#[derive(Debug, Deserialize)]
pub struct CreateOperasiRequest {
    pub nama: String,
    pub tanggal_mulai: NaiveDate,
    pub tanggal_selesai: NaiveDate,
}

pub async fn create_operasi(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateOperasiRequest>,
) -> AppResult<Json<OperasiDto>> {
    pastikan_kelola_operasi(&user)?;
    let nama = validasi_nama(&req.nama)?;
    validasi_tanggal(req.tanggal_mulai, req.tanggal_selesai)?;

    let id = Uuid::now_v7();
    operasi::create_operasi(
        &state.pool,
        id,
        nama,
        req.tanggal_mulai,
        req.tanggal_selesai,
    )
    .await?;
    let row = operasi_atau_404(&state, id).await?;
    Ok(Json(row.into()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateOperasiRequest {
    pub nama: Option<String>,
    pub tanggal_mulai: Option<NaiveDate>,
    pub tanggal_selesai: Option<NaiveDate>,
}

pub async fn update_operasi(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateOperasiRequest>,
) -> AppResult<Json<OperasiDto>> {
    pastikan_kelola_operasi(&user)?;
    let existing = operasi_atau_404(&state, id).await?;
    let nama = match req.nama.as_deref() {
        Some(nilai) => Some(validasi_nama(nilai)?.to_string()),
        None => None,
    };
    let mulai = req.tanggal_mulai.unwrap_or(existing.tanggal_mulai);
    let selesai = req.tanggal_selesai.unwrap_or(existing.tanggal_selesai);
    validasi_tanggal(mulai, selesai)?;

    operasi::update_operasi(
        &state.pool,
        id,
        nama.as_deref(),
        req.tanggal_mulai,
        req.tanggal_selesai,
    )
    .await?;
    let row = operasi_atau_404(&state, id).await?;
    Ok(Json(row.into()))
}

pub async fn delete_operasi(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    pastikan_kelola_operasi(&user)?;
    operasi::soft_delete_operasi(&state.pool, id).await?;
    Ok(Json(serde_json::json!({ "message": "Operasi dihapus" })))
}

// ------------------------------------------------------- CRUD titik operasi

#[derive(Debug, Deserialize)]
pub struct TitikListQuery {
    pub operasi_id: Option<Uuid>,
}

pub async fn list_titik(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<TitikListQuery>,
) -> AppResult<Json<Vec<TitikOperasiDto>>> {
    pastikan_kelola_operasi(&user)?;
    let rows = operasi::list_titik_operasi(&state.pool, query.operasi_id).await?;
    Ok(Json(rows.into_iter().map(TitikOperasiDto::from).collect()))
}

#[derive(Debug, Deserialize)]
pub struct CreateTitikOperasiRequest {
    pub operasi_id: Uuid,
    pub nama: String,
    pub alamat: Option<String>,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_m: Option<i32>,
    pub is_active: Option<bool>,
}

pub async fn create_titik(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<CreateTitikOperasiRequest>,
) -> AppResult<Json<TitikOperasiDto>> {
    pastikan_kelola_operasi(&user)?;
    let _ = operasi_atau_404(&state, req.operasi_id).await?;
    validasi_titik(
        Some(&req.nama),
        Some(req.latitude),
        Some(req.longitude),
        req.radius_m,
    )?;
    let nama = req.nama.trim();
    let alamat = req
        .alamat
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    let radius = req.radius_m.unwrap_or(20);
    let id = Uuid::now_v7();
    operasi::create_titik_operasi(
        &state.pool,
        id,
        req.operasi_id,
        nama,
        alamat,
        req.latitude,
        req.longitude,
        radius,
    )
    .await?;
    if req.is_active == Some(false) {
        operasi::update_titik_operasi(
            &state.pool,
            id,
            None,
            None,
            None,
            None,
            None,
            None,
            Some(false),
        )
        .await?;
    }
    let row = operasi::find_titik_operasi(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::Internal("titik operasi gagal dibuat".into()))?;
    Ok(Json(row.into()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateTitikOperasiRequest {
    pub operasi_id: Option<Uuid>,
    pub nama: Option<String>,
    pub alamat: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub radius_m: Option<i32>,
    pub is_active: Option<bool>,
}

pub async fn update_titik(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateTitikOperasiRequest>,
) -> AppResult<Json<TitikOperasiDto>> {
    pastikan_kelola_operasi(&user)?;
    let _existing = operasi::find_titik_operasi(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Titik operasi tidak ditemukan".into()))?;
    if let Some(operasi_id) = req.operasi_id {
        let _ = operasi_atau_404(&state, operasi_id).await?;
    }
    validasi_titik(
        req.nama.as_deref(),
        req.latitude,
        req.longitude,
        req.radius_m,
    )?;
    let nama = req.nama.as_deref().map(str::trim);
    let alamat = req
        .alamat
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());

    operasi::update_titik_operasi(
        &state.pool,
        id,
        req.operasi_id,
        nama,
        alamat,
        req.latitude,
        req.longitude,
        req.radius_m,
        req.is_active,
    )
    .await?;
    let row = operasi::find_titik_operasi(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Titik operasi tidak ditemukan".into()))?;
    Ok(Json(row.into()))
}

pub async fn delete_titik(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    pastikan_kelola_operasi(&user)?;
    operasi::soft_delete_titik_operasi(&state.pool, id).await?;
    Ok(Json(
        serde_json::json!({ "message": "Titik operasi dihapus" }),
    ))
}

// ------------------------------------------------------------------ rekap

fn titik_terdekat(
    titik: &[TitikOperasiRow],
    latitude: Option<f64>,
    longitude: Option<f64>,
) -> Option<(&TitikOperasiRow, f64)> {
    let (latitude, longitude) = (latitude?, longitude?);
    let mut terbaik: Option<(&TitikOperasiRow, f64)> = None;
    for item in titik {
        let jarak = geofence::haversine_m(latitude, longitude, item.latitude, item.longitude);
        if terbaik.is_none_or(|(_, terdekat)| jarak < terdekat) {
            terbaik = Some((item, jarak));
        }
    }
    terbaik
}

fn bentuk_rekap(
    rows: Vec<RekapOperasiAbsensiRow>,
    titik: &[TitikOperasiRow],
) -> (Vec<RekapOperasiRowDto>, RingkasanRekapOperasiDto) {
    let mut data = Vec::with_capacity(rows.len());
    let mut personel_unik = HashSet::new();
    let mut ringkasan = RingkasanRekapOperasiDto::default();

    for row in rows {
        let dekat = titik_terdekat(titik, row.latitude, row.longitude);
        let (
            titik_id,
            titik_nama,
            titik_latitude,
            titik_longitude,
            radius_m,
            jarak_m,
            dalam_radius,
        ) = match dekat {
            Some((item, jarak)) => (
                Some(item.id),
                Some(item.nama.clone()),
                Some(item.latitude),
                Some(item.longitude),
                Some(item.radius_m),
                Some((jarak * 100.0).round() / 100.0),
                Some(jarak <= f64::from(item.radius_m)),
            ),
            None => (None, None, None, None, None, None, None),
        };

        let menit_durasi = row
            .pulang_at
            .map(|pulang| (pulang - row.masuk_at).num_minutes().max(0));

        ringkasan.jumlah_sesi += 1;
        personel_unik.insert(row.personel_id);
        match dalam_radius {
            Some(true) => ringkasan.dalam_radius += 1,
            Some(false) => ringkasan.di_luar_radius += 1,
            None => ringkasan.tanpa_titik += 1,
        }
        if row.pulang_jam.is_none() {
            ringkasan.belum_checkout += 1;
        }

        data.push(RekapOperasiRowDto {
            absensi_id: row.absensi_id,
            personel_id: row.personel_id,
            nama: row.nama,
            nrp: row.nrp,
            pangkat: row.pangkat,
            unit: row.unit,
            satker_id: row.satker_id,
            satker_nama: row.satker_nama,
            tanggal: row.tanggal,
            masuk_jam: row.masuk_jam.format("%H:%M").to_string(),
            pulang_jam: row.pulang_jam.map(|jam| jam.format("%H:%M").to_string()),
            pulang_tanggal: row.pulang_tanggal,
            menit_durasi,
            latitude: row.latitude,
            longitude: row.longitude,
            titik_operasi_id: titik_id,
            titik_operasi_nama: titik_nama,
            titik_operasi_latitude: titik_latitude,
            titik_operasi_longitude: titik_longitude,
            radius_m,
            jarak_m,
            dalam_radius,
        });
    }
    ringkasan.jumlah_personel = personel_unik.len() as i64;
    (data, ringkasan)
}

#[derive(Debug, Deserialize)]
pub struct RekapHarianQuery {
    pub operasi_id: Uuid,
    pub tanggal: Option<NaiveDate>,
}

async fn hitung_rekap_harian(
    state: &AppState,
    user: &AuthUser,
    query: &RekapHarianQuery,
) -> AppResult<RekapOperasiResponse> {
    pastikan_rekap_operasi(user)?;
    let operasi_row = operasi_atau_404(state, query.operasi_id).await?;
    let tanggal = query.tanggal.unwrap_or_else(waktu::hari_ini_wita);
    let di_luar_rentang =
        tanggal < operasi_row.tanggal_mulai || tanggal > operasi_row.tanggal_selesai;

    let (data, ringkasan) = if di_luar_rentang {
        (Vec::new(), RingkasanRekapOperasiDto::default())
    } else {
        let scope = scope_for(state, user).await?;
        let rows = operasi::rekap_absensi(&state.pool, &scope, tanggal, tanggal).await?;
        let titik = operasi::list_titik_aktif(&state.pool, operasi_row.id).await?;
        bentuk_rekap(rows, &titik)
    };

    Ok(RekapOperasiResponse {
        operasi: OperasiRingkasDto::from(&operasi_row),
        rentang: RentangOperasiDto {
            dari: tanggal,
            sampai: tanggal,
        },
        di_luar_rentang,
        data,
        ringkasan,
    })
}

pub async fn rekap_harian(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<RekapHarianQuery>,
) -> AppResult<Json<RekapOperasiResponse>> {
    Ok(Json(hitung_rekap_harian(&state, &user, &query).await?))
}

#[derive(Debug, Deserialize)]
pub struct RekapRentangQuery {
    pub operasi_id: Uuid,
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
}

async fn hitung_rekap_rentang(
    state: &AppState,
    user: &AuthUser,
    query: &RekapRentangQuery,
) -> AppResult<RekapOperasiResponse> {
    pastikan_rekap_operasi(user)?;
    let operasi_row = operasi_atau_404(state, query.operasi_id).await?;
    let dari = query.dari.unwrap_or(operasi_row.tanggal_mulai);
    let sampai = query.sampai.unwrap_or(operasi_row.tanggal_selesai);
    if sampai < dari {
        return Err(AppError::Unprocessable(
            "Tanggal selesai tidak boleh sebelum tanggal mulai".into(),
        ));
    }

    let dari_data = dari.max(operasi_row.tanggal_mulai);
    let sampai_data = sampai.min(operasi_row.tanggal_selesai);
    let di_luar_rentang = dari_data > sampai_data;

    let (data, ringkasan) = if di_luar_rentang {
        (Vec::new(), RingkasanRekapOperasiDto::default())
    } else {
        let scope = scope_for(state, user).await?;
        let rows = operasi::rekap_absensi(&state.pool, &scope, dari_data, sampai_data).await?;
        let titik = operasi::list_titik_aktif(&state.pool, operasi_row.id).await?;
        bentuk_rekap(rows, &titik)
    };

    Ok(RekapOperasiResponse {
        operasi: OperasiRingkasDto::from(&operasi_row),
        rentang: RentangOperasiDto { dari, sampai },
        di_luar_rentang,
        data,
        ringkasan,
    })
}

pub async fn rekap_rentang(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<RekapRentangQuery>,
) -> AppResult<Json<RekapOperasiResponse>> {
    Ok(Json(hitung_rekap_rentang(&state, &user, &query).await?))
}

// --------------------------------------------------------------- PDF

fn format_durasi(menit: Option<i64>) -> String {
    match menit {
        None => "-".into(),
        Some(menit) if menit < 60 => format!("{menit} menit"),
        Some(menit) => format!("{} jam {} menit", menit / 60, menit % 60),
    }
}

fn label_status_radius(row: &RekapOperasiRowDto) -> String {
    match (row.dalam_radius, row.radius_m) {
        (Some(true), Some(radius)) => format!("Dalam radius (≤ {radius} m)"),
        (Some(false), Some(radius)) => format!("Di luar radius (radius {radius} m)"),
        _ => "Tanpa titik operasi".into(),
    }
}

async fn html_rekap_operasi(
    state: &AppState,
    user: &AuthUser,
    hasil: &RekapOperasiResponse,
    judul: &str,
) -> AppResult<String> {
    let dicetak_oleh = personel::find_by_id(&state.pool, user.id())
        .await?
        .map(|row| row.nama)
        .unwrap_or_else(|| "-".into());
    let dicetak_pada = (Utc::now() + Duration::hours(8))
        .format("%d-%m-%Y %H:%M WITA")
        .to_string();

    let mut baris = String::new();
    for (indeks, row) in hasil.data.iter().enumerate() {
        let personel_teks = format!(
            "<strong>{}</strong><br><span style=\"color:#64748b\">{} · {}</span>",
            laporan::esc(&row.nama),
            laporan::esc(&row.nrp),
            laporan::esc(&row.pangkat)
        );
        let satker_teks = format!(
            "{}<br><span style=\"color:#64748b\">{}</span>",
            laporan::esc(&row.satker_nama),
            laporan::esc(row.unit.as_deref().unwrap_or("-"))
        );
        let checkout_teks = match &row.pulang_jam {
            Some(jam) => laporan::esc(jam),
            None => "Belum check-out".into(),
        };
        let titik_teks = row
            .titik_operasi_nama
            .as_deref()
            .map(laporan::esc)
            .unwrap_or_else(|| "-".into());
        let jarak_teks = row
            .jarak_m
            .map(|jarak| format!("{jarak:.0} m"))
            .unwrap_or_else(|| "-".into());
        baris.push_str(&format!(
            "<tr>\
                <td style=\"text-align:center\">{}</td>\
                <td>{}</td>\
                <td>{}</td>\
                <td>{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td>{}</td>\
                <td style=\"text-align:right\">{}</td>\
                <td>{}</td>\
             </tr>",
            indeks + 1,
            laporan::format_tanggal(row.tanggal),
            personel_teks,
            satker_teks,
            laporan::esc(&row.masuk_jam),
            checkout_teks,
            laporan::esc(&format_durasi(row.menit_durasi)),
            titik_teks,
            jarak_teks,
            laporan::esc(&label_status_radius(row)),
        ));
    }

    let periode = if hasil.rentang.dari == hasil.rentang.sampai {
        laporan::format_tanggal(hasil.rentang.dari)
    } else {
        format!(
            "{} s.d. {}",
            laporan::format_tanggal(hasil.rentang.dari),
            laporan::format_tanggal(hasil.rentang.sampai)
        )
    };
    let operasi_label = format!(
        "{} ({} s.d. {})",
        hasil.operasi.nama,
        laporan::format_tanggal(hasil.operasi.tanggal_mulai),
        laporan::format_tanggal(hasil.operasi.tanggal_selesai)
    );
    let status = if hasil.di_luar_rentang {
        format!(
            "Tanggal di luar rentang operasi {}",
            laporan::format_tanggal(hasil.operasi.tanggal_mulai)
        )
    } else {
        "Absensi berstatus Operasi · jarak ke titik operasi terdekat".into()
    };
    let catatan = format!(
        "{} sesi operasi · {} personel · {} dalam radius · {} di luar radius · {} tanpa titik · {} belum check-out.",
        hasil.ringkasan.jumlah_sesi,
        hasil.ringkasan.jumlah_personel,
        hasil.ringkasan.dalam_radius,
        hasil.ringkasan.di_luar_radius,
        hasil.ringkasan.tanpa_titik,
        hasil.ringkasan.belum_checkout
    );

    Ok(laporan::html(&laporan::Laporan {
        judul,
        periode: &periode,
        satker: &operasi_label,
        personel: "Personel berstatus Operasi",
        status: &status,
        dicetak_oleh: &dicetak_oleh,
        dicetak_pada: &dicetak_pada,
        kolom: vec![
            laporan::Kolom {
                judul: "No",
                lebar: 4,
            },
            laporan::Kolom {
                judul: "Tanggal",
                lebar: 8,
            },
            laporan::Kolom {
                judul: "Personel",
                lebar: 16,
            },
            laporan::Kolom {
                judul: "Satker / Unit",
                lebar: 14,
            },
            laporan::Kolom {
                judul: "Check-in",
                lebar: 7,
            },
            laporan::Kolom {
                judul: "Check-out",
                lebar: 8,
            },
            laporan::Kolom {
                judul: "Durasi",
                lebar: 9,
            },
            laporan::Kolom {
                judul: "Titik Operasi Terdekat",
                lebar: 14,
            },
            laporan::Kolom {
                judul: "Jarak",
                lebar: 6,
            },
            laporan::Kolom {
                judul: "Status Radius",
                lebar: 14,
            },
        ],
        jumlah: hasil.data.len(),
        total: hasil.data.len() as i64,
        baris,
        catatan: Some(catatan),
    }))
}

fn respons_pdf(isi: Vec<u8>, nama_berkas: String) -> Response {
    let disposisi = HeaderValue::from_str(&format!("attachment; filename=\"{nama_berkas}\""))
        .unwrap_or_else(|_| HeaderValue::from_static("attachment"));

    let mut response = Response::new(Body::from(isi));
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/pdf"),
    );
    response
        .headers_mut()
        .insert(header::CONTENT_DISPOSITION, disposisi);
    response
}

pub async fn ekspor_rekap_harian_pdf(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<RekapHarianQuery>,
) -> AppResult<Response> {
    let hasil = hitung_rekap_harian(&state, &user, &query).await?;
    let html = html_rekap_operasi(&state, &user, &hasil, "Rekap Harian Operasi").await?;
    let isi = pdf::render_pdf(&html).await?;
    Ok(respons_pdf(
        isi,
        format!(
            "rekap-operasi-harian-{}.pdf",
            hasil.rentang.dari.format("%Y%m%d")
        ),
    ))
}

pub async fn ekspor_rekap_pdf(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<RekapRentangQuery>,
) -> AppResult<Response> {
    let hasil = hitung_rekap_rentang(&state, &user, &query).await?;
    let html = html_rekap_operasi(&state, &user, &hasil, "Rekap Operasi").await?;
    let isi = pdf::render_pdf(&html).await?;
    Ok(respons_pdf(
        isi,
        format!(
            "rekap-operasi-{}-{}.pdf",
            hasil.rentang.dari.format("%Y%m%d"),
            hasil.rentang.sampai.format("%Y%m%d")
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_durasi_menit_dan_jam() {
        assert_eq!(format_durasi(None), "-");
        assert_eq!(format_durasi(Some(45)), "45 menit");
        assert_eq!(format_durasi(Some(125)), "2 jam 5 menit");
    }

    #[test]
    fn titik_terdekat_memilih_jarak_tersingkat() {
        let dekat = TitikOperasiRow {
            id: Uuid::from_u128(1),
            operasi_id: Uuid::nil(),
            operasi_nama: "Ops".into(),
            nama: "Dekat".into(),
            alamat: None,
            latitude: -8.65629,
            longitude: 115.22144,
            radius_m: 50,
            is_active: true,
        };
        let jauh = TitikOperasiRow {
            id: Uuid::from_u128(2),
            operasi_id: Uuid::nil(),
            operasi_nama: "Ops".into(),
            nama: "Jauh".into(),
            alamat: None,
            latitude: -8.70,
            longitude: 115.22144,
            radius_m: 1000,
            is_active: true,
        };
        let titik = vec![jauh, dekat];
        let (terpilih, jarak) =
            titik_terdekat(&titik, Some(-8.65629), Some(115.22144)).expect("ada titik");
        assert_eq!(terpilih.nama, "Dekat");
        assert!(jarak < 1.0);
    }
}
