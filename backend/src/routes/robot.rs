//! Endpoint Aplikasi Robot Absensi (khusus superuser/admin sistem).
//!
//! Semua akses melewati `/api/v1/robot/*`. Data absensi yang dihasilkan masuk
//! ke tabel `absensi`/`absensi_ph` biasa sehingga langsung tampil di laporan.

use std::collections::HashMap;

use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use axum::routing::{get, patch, post};
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::domain::enums::{AbsensiJenis, JenisAkun, PiketJenis, StatusKehadiran, TitikDinasJenis};
use crate::error::{AppError, AppResult};
use crate::repo::absensi::{self, AbsensiRow, NewAbsensi};
use crate::repo::operasi;
use crate::repo::personel;
use crate::repo::ph::{self, JadwalBaru, JadwalPhRow, NewAbsensiPh, StrongPointRow};
use crate::repo::robot::{self, FilterGrupAbsensi, RobotFotoRow, RobotJadwalRow, RobotPersonelRow};
use crate::repo::titik_dinas;
use crate::repo::{ListResponse, pagination};
use crate::routes::absensi::AbsensiDto;
use crate::service::robot as mesin;
use crate::service::{geofence, storage, waktu};
use crate::state::AppState;

const MAKS_FOTO_ROBOT: i64 = 50;
const MAKS_FOTO_PER_UNGGAH: usize = 10;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/ringkasan", get(ringkasan))
        .route("/jalankan", post(jalankan_sekarang))
        .route("/personel", get(list_personel).post(tambah_personel))
        .route("/personel/tersedia", get(list_personel_tersedia))
        .route(
            "/personel/{personel_id}",
            get(detail_personel)
                .patch(ubah_personel)
                .delete(hapus_personel),
        )
        .route(
            "/personel/{personel_id}/foto-wajah",
            get(list_foto).post(unggah_foto),
        )
        .route("/foto-wajah/{foto_id}", get(baca_foto).delete(hapus_foto))
        .route("/jadwal", get(list_jadwal).post(tambah_jadwal))
        .route("/jadwal/{id}", patch(ubah_jadwal).delete(hapus_jadwal))
        .route("/absensi", get(list_absensi).post(tambah_absensi))
        .route(
            "/absensi/{personel_id}/{grup_id}",
            patch(ubah_absensi).delete(hapus_absensi),
        )
        .route("/aktivitas", get(list_aktivitas))
}

fn pastikan_superuser(user: &AuthUser) -> AppResult<()> {
    if user.is_admin_global() {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "Aplikasi Robot Absensi hanya dapat diakses superuser (admin sistem)".into(),
        ))
    }
}

fn parse_jam(teks: &str, label: &str) -> AppResult<NaiveTime> {
    let teks = teks.trim();
    NaiveTime::parse_from_str(teks, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(teks, "%H:%M:%S"))
        .map_err(|_| AppError::Unprocessable(format!("Format {label} harus HH:MM")))
}

fn parse_kanal_absensi(teks: &str) -> AppResult<String> {
    let nilai = teks.trim().to_ascii_lowercase();
    match nilai.as_str() {
        "android" | "ios" => Ok(nilai),
        _ => Err(AppError::Unprocessable(
            "Kanal absensi harus android atau ios".into(),
        )),
    }
}

fn parse_jam_opsional(teks: Option<&str>, label: &str) -> AppResult<Option<NaiveTime>> {
    match teks.map(str::trim).filter(|nilai| !nilai.is_empty()) {
        Some(nilai) => Ok(Some(parse_jam(nilai, label)?)),
        None => Ok(None),
    }
}

fn fmt_jam(jam: NaiveTime) -> String {
    jam.format("%H:%M").to_string()
}

fn tanggal_hari_ini() -> NaiveDate {
    waktu::hari_ini_wita()
}

// -------------------------------------------------------------------- DTO

#[derive(Debug, Serialize)]
pub struct RingkasanResponse {
    pub tanggal: NaiveDate,
    pub anggota: i64,
    pub anggota_aktif: i64,
    pub jadwal_hari_ini: i64,
    pub rencana: i64,
    pub berhasil: i64,
    pub gagal: i64,
    pub dilewati: i64,
    pub menunggu: i64,
}

async fn ringkasan(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<RingkasanResponse>> {
    pastikan_superuser(&user)?;
    let tanggal = tanggal_hari_ini();
    let row = robot::ringkasan(&state.pool, tanggal).await?;
    Ok(Json(RingkasanResponse {
        tanggal,
        anggota: row.anggota,
        anggota_aktif: row.anggota_aktif,
        jadwal_hari_ini: row.jadwal_hari_ini,
        rencana: row.rencana,
        berhasil: row.berhasil,
        gagal: row.gagal,
        dilewati: row.dilewati,
        menunggu: row.menunggu,
    }))
}

async fn jalankan_sekarang(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<mesin::RingkasanRobot>> {
    pastikan_superuser(&user)?;
    Ok(Json(mesin::jalankan_sekali(&state).await?))
}

#[derive(Debug, Serialize)]
pub struct PersonelRingkasDto {
    pub personel_id: Uuid,
    pub nrp: Option<String>,
    pub nama: String,
    pub pangkat: String,
    pub jabatan: String,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub personel_aktif: bool,
    pub sedang_pendidikan: bool,
    pub aktif: bool,
    pub jam_masuk_mulai: String,
    pub jam_masuk_selesai: String,
    pub jam_pulang_mulai: String,
    pub jam_pulang_selesai: String,
    pub kanal_absensi: String,
    pub jumlah_foto: i64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PersonelRingkasDto {
    fn dari(row: RobotPersonelRow, jumlah_foto: i64) -> Self {
        Self {
            personel_id: row.personel_id,
            nrp: row.nrp,
            nama: row.nama,
            pangkat: row.pangkat,
            jabatan: row.jabatan,
            satker_id: row.satker_id,
            satker_nama: row.satker_nama,
            personel_aktif: row.personel_aktif,
            sedang_pendidikan: row.sedang_pendidikan,
            aktif: row.aktif,
            jam_masuk_mulai: fmt_jam(row.jam_masuk_mulai),
            jam_masuk_selesai: fmt_jam(row.jam_masuk_selesai),
            jam_pulang_mulai: fmt_jam(row.jam_pulang_mulai),
            jam_pulang_selesai: fmt_jam(row.jam_pulang_selesai),
            kanal_absensi: row.kanal_absensi,
            jumlah_foto,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct TitikRingkasDto {
    pub id: Uuid,
    pub nama: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_m: i32,
    pub jenis: Option<TitikDinasJenis>,
    pub is_active: bool,
}

#[derive(Debug, Serialize)]
pub struct FotoWajahRobotDto {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub foto_url: String,
    pub nama_berkas: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl From<RobotFotoRow> for FotoWajahRobotDto {
    fn from(row: RobotFotoRow) -> Self {
        Self {
            id: row.id,
            personel_id: row.personel_id,
            foto_url: format!("/api/v1/robot/foto-wajah/{}", row.id),
            nama_berkas: row.nama_berkas,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct PersonelDetailDto {
    #[serde(flatten)]
    pub ringkas: PersonelRingkasDto,
    pub foto_wajah: Vec<FotoWajahRobotDto>,
    pub titik_dinas: Vec<TitikRingkasDto>,
    pub penempatan: Vec<TitikRingkasDto>,
    pub siap: bool,
    pub peringatan: Vec<String>,
}

async fn bangun_detail(state: &AppState, row: RobotPersonelRow) -> AppResult<PersonelDetailDto> {
    let fotos = robot::list_foto(&state.pool, row.personel_id).await?;
    let jumlah = fotos.len() as i64;
    let titik = titik_dinas::list_aktif_for_satker(&state.pool, row.satker_id).await?;
    let penempatan = robot::list_penempatan(&state.pool, row.personel_id).await?;

    let mut peringatan = Vec::new();
    if !row.personel_aktif {
        peringatan.push("Akun personel nonaktif".to_string());
    }
    if fotos.is_empty() {
        peringatan.push("Belum ada foto wajah referensi robot".to_string());
    }
    if !titik.iter().any(|t| t.jenis == TitikDinasJenis::Kantor) && titik.is_empty() {
        peringatan.push("Satker belum memiliki titik dinas aktif".to_string());
    }
    let siap = peringatan.is_empty();

    Ok(PersonelDetailDto {
        ringkas: PersonelRingkasDto::dari(row, jumlah),
        foto_wajah: fotos.into_iter().map(FotoWajahRobotDto::from).collect(),
        titik_dinas: titik
            .into_iter()
            .map(|t| TitikRingkasDto {
                id: t.id,
                nama: t.nama,
                latitude: t.latitude,
                longitude: t.longitude,
                radius_m: t.radius_m,
                jenis: Some(t.jenis),
                is_active: t.is_active,
            })
            .collect(),
        penempatan: penempatan
            .into_iter()
            .map(|t| TitikRingkasDto {
                id: t.id,
                nama: t.nama,
                latitude: t.latitude,
                longitude: t.longitude,
                radius_m: t.radius_m,
                jenis: None,
                is_active: t.is_active,
            })
            .collect(),
        siap,
        peringatan,
    })
}

// -------------------------------------------------------------- personel CRUD

#[derive(Debug, Deserialize)]
pub struct PersonelQuery {
    pub q: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

pub async fn list_personel(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<PersonelQuery>,
) -> AppResult<Json<ListResponse<PersonelRingkasDto>>> {
    pastikan_superuser(&user)?;
    let (page, per_page, offset) = pagination(query.page, query.per_page);
    let q = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|nilai| !nilai.is_empty());
    let (rows, total) = robot::list_personel(&state.pool, q, per_page, offset).await?;
    let ids: Vec<Uuid> = rows.iter().map(|row| row.personel_id).collect();
    let jumlah = robot::jumlah_foto_per_personel(&state.pool, &ids).await?;
    let data = rows
        .into_iter()
        .map(|row| {
            let jumlah_foto = jumlah.get(&row.personel_id).copied().unwrap_or(0);
            PersonelRingkasDto::dari(row, jumlah_foto)
        })
        .collect();
    Ok(Json(ListResponse::new(data, page, per_page, total)))
}

#[derive(Debug, Deserialize)]
pub struct TersediaQuery {
    pub q: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct TersediaDto {
    pub id: Uuid,
    pub nrp: Option<String>,
    pub nama: String,
    pub pangkat: String,
    pub jabatan: String,
    pub satker_id: Uuid,
    pub satker_nama: String,
}

pub async fn list_personel_tersedia(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<TersediaQuery>,
) -> AppResult<Json<ListResponse<TersediaDto>>> {
    pastikan_superuser(&user)?;
    let (page, per_page, offset) = pagination(query.page, query.per_page);
    let q = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|nilai| !nilai.is_empty());
    let (rows, total) = robot::list_tersedia(&state.pool, q, per_page, offset).await?;
    let data = rows
        .into_iter()
        .map(|row| TersediaDto {
            id: row.id,
            nrp: row.nrp,
            nama: row.nama,
            pangkat: row.pangkat,
            jabatan: row.jabatan,
            satker_id: row.satker_id,
            satker_nama: row.satker_nama,
        })
        .collect();
    Ok(Json(ListResponse::new(data, page, per_page, total)))
}

#[derive(Debug, Deserialize)]
pub struct TambahPersonelRequest {
    pub personel_id: Uuid,
}

pub async fn tambah_personel(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<TambahPersonelRequest>,
) -> AppResult<Json<PersonelDetailDto>> {
    pastikan_superuser(&user)?;
    let orang = personel::find_by_id(&state.pool, req.personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Personel tidak ditemukan".into()))?;
    if orang.jenis_akun != JenisAkun::Personel {
        return Err(AppError::Unprocessable(
            "Hanya akun personel yang dapat ditambahkan ke Robot Absensi".into(),
        ));
    }
    if !orang.is_active {
        return Err(AppError::Unprocessable("Personel nonaktif".into()));
    }
    if robot::find_personel(&state.pool, req.personel_id)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "Personel sudah ada dalam daftar Robot Absensi".into(),
        ));
    }
    if !robot::tambah_personel(&state.pool, req.personel_id, user.id()).await? {
        return Err(AppError::Conflict(
            "Personel sudah ada dalam daftar Robot Absensi".into(),
        ));
    }
    let row = robot::find_personel(&state.pool, req.personel_id)
        .await?
        .ok_or_else(|| AppError::Internal("Personel robot gagal dibaca".into()))?;
    Ok(Json(bangun_detail(&state, row).await?))
}

pub async fn detail_personel(
    State(state): State<AppState>,
    user: AuthUser,
    Path(personel_id): Path<Uuid>,
) -> AppResult<Json<PersonelDetailDto>> {
    pastikan_superuser(&user)?;
    let row = robot::find_personel(&state.pool, personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Anggota robot tidak ditemukan".into()))?;
    Ok(Json(bangun_detail(&state, row).await?))
}

#[derive(Debug, Deserialize)]
pub struct UbahPersonelRequest {
    pub aktif: Option<bool>,
    pub jam_masuk_mulai: Option<String>,
    pub jam_masuk_selesai: Option<String>,
    pub jam_pulang_mulai: Option<String>,
    pub jam_pulang_selesai: Option<String>,
    /// Kanal yang dicatat pada absensi robot: `android` atau `ios`.
    pub kanal_absensi: Option<String>,
}

pub async fn ubah_personel(
    State(state): State<AppState>,
    user: AuthUser,
    Path(personel_id): Path<Uuid>,
    Json(req): Json<UbahPersonelRequest>,
) -> AppResult<Json<PersonelDetailDto>> {
    pastikan_superuser(&user)?;
    let cari = robot::find_personel(&state.pool, personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Anggota robot tidak ditemukan".into()))?;

    let aktif = req.aktif.unwrap_or(cari.aktif);
    let jam_masuk_mulai = match req.jam_masuk_mulai.as_deref() {
        Some(teks) => parse_jam(teks, "jam masuk mulai")?,
        None => cari.jam_masuk_mulai,
    };
    let jam_masuk_selesai = match req.jam_masuk_selesai.as_deref() {
        Some(teks) => parse_jam(teks, "jam masuk selesai")?,
        None => cari.jam_masuk_selesai,
    };
    let jam_pulang_mulai = match req.jam_pulang_mulai.as_deref() {
        Some(teks) => parse_jam(teks, "jam pulang mulai")?,
        None => cari.jam_pulang_mulai,
    };
    let jam_pulang_selesai = match req.jam_pulang_selesai.as_deref() {
        Some(teks) => parse_jam(teks, "jam pulang selesai")?,
        None => cari.jam_pulang_selesai,
    };
    let kanal_absensi = match req.kanal_absensi.as_deref() {
        Some(teks) => parse_kanal_absensi(teks)?,
        None => cari.kanal_absensi.clone(),
    };
    if jam_masuk_selesai < jam_masuk_mulai {
        return Err(AppError::Unprocessable(
            "Jam selesai rentang masuk harus setelah atau sama dengan jam mulai".into(),
        ));
    }
    if jam_pulang_selesai < jam_pulang_mulai {
        return Err(AppError::Unprocessable(
            "Jam selesai rentang pulang harus setelah atau sama dengan jam mulai".into(),
        ));
    }
    if jam_pulang_mulai < jam_masuk_selesai {
        return Err(AppError::Unprocessable(
            "Rentang jam pulang harus setelah rentang jam masuk".into(),
        ));
    }

    robot::update_personel(
        &state.pool,
        personel_id,
        aktif,
        jam_masuk_mulai,
        jam_masuk_selesai,
        jam_pulang_mulai,
        jam_pulang_selesai,
        &kanal_absensi,
    )
    .await?;
    robot::hapus_rencana_menunggu_mulai(&state.pool, personel_id, tanggal_hari_ini()).await?;

    let row = robot::find_personel(&state.pool, personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Anggota robot tidak ditemukan".into()))?;
    Ok(Json(bangun_detail(&state, row).await?))
}

pub async fn hapus_personel(
    State(state): State<AppState>,
    user: AuthUser,
    Path(personel_id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    pastikan_superuser(&user)?;
    let _ = robot::find_personel(&state.pool, personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Anggota robot tidak ditemukan".into()))?;

    let fotos = robot::list_foto(&state.pool, personel_id).await?;
    let jadwal = robot::list_jadwal(
        &state.pool,
        Some(personel_id),
        NaiveDate::from_ymd_opt(2000, 1, 1).expect("tanggal valid"),
        NaiveDate::from_ymd_opt(2100, 12, 31).expect("tanggal valid"),
    )
    .await?;
    for item in jadwal {
        if let Some(jadwal_ph_id) = item.jadwal_ph_id {
            // Jadwal strong point yang sudah memiliki absensi dibiarkan utuh
            // agar riwayat rekap Strong Point tetap memuat personel tersebut.
            if robot::count_absensi_ph_jadwal(&state.pool, jadwal_ph_id).await? == 0 {
                robot::hapus_personel_jadwal_ph(&state.pool, jadwal_ph_id, personel_id).await?;
                robot::hapus_jadwal_ph_kosong(&state.pool, jadwal_ph_id).await?;
            }
        }
    }
    robot::hapus_personel(&state.pool, personel_id).await?;
    for foto in fotos {
        state.storage.remove(&foto.foto_path).await.ok();
    }
    Ok(Json(json!({
        "message": "Anggota dihapus dari Robot Absensi. Data personel dan absensi lama tidak dihapus."
    })))
}

// ------------------------------------------------------------------- foto wajah

async fn daftar_foto_dto(state: &AppState, personel_id: Uuid) -> AppResult<Vec<FotoWajahRobotDto>> {
    Ok(robot::list_foto(&state.pool, personel_id)
        .await?
        .into_iter()
        .map(FotoWajahRobotDto::from)
        .collect())
}

pub async fn list_foto(
    State(state): State<AppState>,
    user: AuthUser,
    Path(personel_id): Path<Uuid>,
) -> AppResult<Json<Vec<FotoWajahRobotDto>>> {
    pastikan_superuser(&user)?;
    let _ = robot::find_personel(&state.pool, personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Anggota robot tidak ditemukan".into()))?;
    Ok(Json(daftar_foto_dto(&state, personel_id).await?))
}

pub async fn unggah_foto(
    State(state): State<AppState>,
    user: AuthUser,
    Path(personel_id): Path<Uuid>,
    mut multipart: Multipart,
) -> AppResult<Json<Vec<FotoWajahRobotDto>>> {
    pastikan_superuser(&user)?;
    let _ = robot::find_personel(&state.pool, personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Anggota robot tidak ditemukan".into()))?;

    let sudah_ada = robot::count_foto(&state.pool, personel_id).await?;
    let sisa = MAKS_FOTO_ROBOT - sudah_ada;
    if sisa <= 0 {
        return Err(AppError::Unprocessable(format!(
            "Maksimal {MAKS_FOTO_ROBOT} foto wajah per anggota robot"
        )));
    }
    let batas = (sisa as usize).min(MAKS_FOTO_PER_UNGGAH);

    let mut berkas: Vec<(String, Vec<u8>)> = Vec::new();
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::BadRequest("Formulir unggahan tidak valid".into()))?
    {
        let nama = field.name().unwrap_or_default().to_string();
        if nama != "foto" && nama != "file" {
            continue;
        }
        let nama_berkas = field.file_name().map(str::to_string);
        let bytes = field
            .bytes()
            .await
            .map_err(|_| AppError::BadRequest("Berkas foto gagal dibaca".into()))?
            .to_vec();
        if bytes.is_empty() {
            return Err(AppError::BadRequest("Berkas foto kosong".into()));
        }
        if bytes.len() > storage::MAX_FOTO_BYTES {
            return Err(AppError::PayloadTooLarge(
                "Ukuran tiap foto maksimal 5 MB".into(),
            ));
        }
        let Some((ext, _)) = storage::deteksi_berkas(&bytes) else {
            return Err(AppError::Unprocessable(
                "Foto wajah harus berformat JPG atau PNG".into(),
            ));
        };
        if ext != "jpg" && ext != "png" {
            return Err(AppError::Unprocessable(
                "Foto wajah harus berformat JPG atau PNG".into(),
            ));
        }
        if berkas.len() >= batas {
            return Err(AppError::Unprocessable(format!(
                "Maksimal {batas} foto per unggahan dan {MAKS_FOTO_ROBOT} foto per anggota"
            )));
        }
        let normal = mesin::normalisasi_foto_wajah(&bytes)?;
        berkas.push((
            nama_berkas.unwrap_or_else(|| "foto-wajah.jpg".into()),
            normal,
        ));
    }

    if berkas.is_empty() {
        return Err(AppError::BadRequest(
            "Pilih minimal satu foto wajah untuk diunggah".into(),
        ));
    }

    let mut tersimpan: Vec<(Uuid, String)> = Vec::new();
    let proses: AppResult<()> = async {
        for (nama_berkas, bytes) in &berkas {
            let id = Uuid::now_v7();
            let key = format!("robot-wajah/{personel_id}/{id}.jpg");
            state.storage.save(&key, bytes).await?;
            match robot::tambah_foto(
                &state.pool,
                id,
                personel_id,
                &key,
                Some(nama_berkas.as_str()),
                user.id(),
            )
            .await
            {
                Ok(_) => tersimpan.push((id, key)),
                Err(err) => {
                    state.storage.remove(&key).await.ok();
                    return Err(err);
                }
            }
        }
        Ok(())
    }
    .await;
    if let Err(err) = proses {
        for (id, key) in &tersimpan {
            robot::hapus_foto(&state.pool, *id).await.ok();
            state.storage.remove(key).await.ok();
        }
        return Err(err);
    }

    Ok(Json(daftar_foto_dto(&state, personel_id).await?))
}

pub async fn baca_foto(
    State(state): State<AppState>,
    user: AuthUser,
    Path(foto_id): Path<Uuid>,
) -> AppResult<Response> {
    pastikan_superuser(&user)?;
    let foto = robot::find_foto(&state.pool, foto_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Foto wajah robot tidak ditemukan".into()))?;
    let bytes = state.storage.read(&foto.foto_path).await?;
    let mime = mime_guess::from_path(&foto.foto_path).first_or_octet_stream();
    let mut response = Response::new(Body::from(bytes));
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(mime.as_ref())
            .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=600"),
    );
    Ok(response)
}

pub async fn hapus_foto(
    State(state): State<AppState>,
    user: AuthUser,
    Path(foto_id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    pastikan_superuser(&user)?;
    let foto = robot::hapus_foto(&state.pool, foto_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Foto wajah robot tidak ditemukan".into()))?;
    state.storage.remove(&foto.foto_path).await.ok();
    Ok(Json(json!({ "message": "Foto wajah robot dihapus" })))
}

// --------------------------------------------------------------------- jadwal

#[derive(Debug, Serialize)]
pub struct JadwalDto {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub personel_nama: String,
    pub personel_nrp: Option<String>,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub tanggal: NaiveDate,
    pub status: StatusKehadiran,
    pub jam_mulai: Option<String>,
    pub jam_selesai: Option<String>,
    pub strong_point_id: Option<Uuid>,
    pub strong_point_nama: Option<String>,
    pub titik_operasi_id: Option<Uuid>,
    pub titik_operasi_nama: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub jadwal_ph_id: Option<Uuid>,
    pub catatan: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<RobotJadwalRow> for JadwalDto {
    fn from(row: RobotJadwalRow) -> Self {
        Self {
            id: row.id,
            personel_id: row.personel_id,
            personel_nama: row.personel_nama,
            personel_nrp: row.personel_nrp,
            satker_id: row.satker_id,
            satker_nama: row.satker_nama,
            tanggal: row.tanggal,
            status: row.status,
            jam_mulai: row.jam_mulai.map(fmt_jam),
            jam_selesai: row.jam_selesai.map(fmt_jam),
            strong_point_id: row.strong_point_id,
            strong_point_nama: row.strong_point_nama,
            titik_operasi_id: row.titik_operasi_id,
            titik_operasi_nama: row.titik_operasi_nama,
            latitude: row.latitude,
            longitude: row.longitude,
            jadwal_ph_id: row.jadwal_ph_id,
            catatan: row.catatan,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct JadwalQuery {
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
    pub personel_id: Option<Uuid>,
}

pub async fn list_jadwal(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<JadwalQuery>,
) -> AppResult<Json<Vec<JadwalDto>>> {
    pastikan_superuser(&user)?;
    let hari_ini = tanggal_hari_ini();
    let (dari, sampai) = match (query.dari, query.sampai) {
        (Some(dari), Some(sampai)) => (dari, sampai),
        (Some(dari), None) => (dari, dari + chrono::Duration::days(31)),
        (None, Some(sampai)) => (sampai - chrono::Duration::days(31), sampai),
        (None, None) => (waktu::awal_bulan(hari_ini), waktu::akhir_bulan(hari_ini)),
    };
    if sampai < dari {
        return Err(AppError::Unprocessable(
            "Tanggal selesai tidak boleh sebelum tanggal mulai".into(),
        ));
    }
    if (sampai - dari).num_days() > 366 {
        return Err(AppError::Unprocessable(
            "Rentang jadwal maksimal 366 hari".into(),
        ));
    }
    let rows = robot::list_jadwal(&state.pool, query.personel_id, dari, sampai).await?;
    Ok(Json(rows.into_iter().map(JadwalDto::from).collect()))
}

#[derive(Debug, Deserialize)]
pub struct JadwalRequest {
    pub personel_id: Uuid,
    pub tanggal: NaiveDate,
    pub status: StatusKehadiran,
    pub jam_mulai: Option<String>,
    pub jam_selesai: Option<String>,
    pub strong_point_id: Option<Uuid>,
    pub titik_operasi_id: Option<Uuid>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub catatan: Option<String>,
}

struct NilaiJadwal {
    orang: RobotPersonelRow,
    tanggal: NaiveDate,
    status: StatusKehadiran,
    jam_mulai: Option<NaiveTime>,
    jam_selesai: Option<NaiveTime>,
    strong_point_id: Option<Uuid>,
    titik_operasi_id: Option<Uuid>,
    latitude: Option<f64>,
    longitude: Option<f64>,
    catatan: Option<String>,
}

fn status_jadwal_diizinkan(status: StatusKehadiran) -> bool {
    matches!(
        status,
        StatusKehadiran::Ph
            | StatusKehadiran::Operasi
            | StatusKehadiran::DinasLuar
            | StatusKehadiran::Izin
            | StatusKehadiran::Cuti
            | StatusKehadiran::Sakit
    )
}

fn validasi_koordinat(lat: f64, lng: f64) -> AppResult<()> {
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lng) {
        return Err(AppError::Unprocessable(
            "Koordinat latitude/longitude tidak valid".into(),
        ));
    }
    Ok(())
}

fn sesi_dari_jam(jam_mulai: NaiveTime) -> &'static str {
    if jam_mulai < NaiveTime::from_hms_opt(12, 0, 0).expect("jam valid") {
        "pagi"
    } else {
        "sore"
    }
}

async fn validasi_jadwal(
    state: &AppState,
    req: &JadwalRequest,
    existing: Option<&RobotJadwalRow>,
) -> AppResult<NilaiJadwal> {
    let orang = robot::find_personel(&state.pool, req.personel_id)
        .await?
        .ok_or_else(|| {
            AppError::Unprocessable("Personel belum terdaftar dalam daftar Robot Absensi".into())
        })?;
    if !orang.personel_aktif {
        return Err(AppError::Unprocessable("Personel nonaktif".into()));
    }
    if !status_jadwal_diizinkan(req.status) {
        return Err(AppError::Unprocessable(
            "Status jadwal harus PH, Operasi, Dinas Luar, Izin, Cuti, atau Sakit".into(),
        ));
    }

    let lain = robot::list_jadwal_tanggal(&state.pool, req.personel_id, req.tanggal).await?;
    let lain: Vec<&RobotJadwalRow> = lain
        .iter()
        .filter(|row| existing.is_none_or(|lama| row.id != lama.id))
        .collect();
    let catatan = req
        .catatan
        .as_deref()
        .map(str::trim)
        .filter(|nilai| !nilai.is_empty())
        .map(str::to_string);

    match req.status {
        StatusKehadiran::Ph => {
            if lain.iter().any(|row| row.status != StatusKehadiran::Ph) {
                return Err(AppError::Conflict(
                    "Sudah ada jadwal status lain pada tanggal tersebut".into(),
                ));
            }
            let jam_mulai = parse_jam_opsional(req.jam_mulai.as_deref(), "jam mulai PH")?
                .ok_or_else(|| AppError::Unprocessable("Jam mulai PH wajib diisi".into()))?;
            let jam_selesai = parse_jam_opsional(req.jam_selesai.as_deref(), "jam selesai PH")?
                .ok_or_else(|| AppError::Unprocessable("Jam selesai PH wajib diisi".into()))?;
            if jam_selesai <= jam_mulai {
                return Err(AppError::Unprocessable(
                    "Jam selesai PH harus setelah jam mulai".into(),
                ));
            }
            for row in &lain {
                if let (Some(mulai), Some(selesai)) = (row.jam_mulai, row.jam_selesai)
                    && jam_mulai < selesai
                    && jam_selesai > mulai
                {
                    return Err(AppError::Conflict(
                        "Jadwal PH robot lain pada tanggal tersebut saling tumpang tindih".into(),
                    ));
                }
            }

            let penempatan = robot::list_penempatan(&state.pool, req.personel_id).await?;
            let titik = match req.strong_point_id {
                Some(id) => penempatan
                    .iter()
                    .find(|titik| titik.id == id)
                    .ok_or_else(|| {
                        AppError::Unprocessable(
                            "Titik strong point bukan penempatan anggota ini".into(),
                        )
                    })?,
                None => match penempatan.as_slice() {
                    [tetap] => tetap,
                    [] => {
                        return Err(AppError::Unprocessable(
                            "Tempatkan anggota pada titik strong point terlebih dahulu (menu Penempatan Anggota)"
                                .into(),
                        ));
                    }
                    _ => {
                        return Err(AppError::Unprocessable(
                            "Anggota memiliki lebih dari satu titik strong point; pilih salah satu"
                                .into(),
                        ));
                    }
                },
            };
            if !titik.is_active {
                return Err(AppError::Unprocessable(
                    "Titik strong point yang dipilih tidak aktif".into(),
                ));
            }

            let kecuali = existing.and_then(|row| row.jadwal_ph_id);
            if ph::ada_bentrok(
                &state.pool,
                &[req.personel_id],
                req.tanggal,
                jam_mulai,
                jam_selesai,
                kecuali,
            )
            .await?
            {
                return Err(AppError::Conflict(
                    "Personel sudah memiliki jadwal strong point lain yang beririsan".into(),
                ));
            }

            Ok(NilaiJadwal {
                orang,
                tanggal: req.tanggal,
                status: req.status,
                jam_mulai: Some(jam_mulai),
                jam_selesai: Some(jam_selesai),
                strong_point_id: Some(titik.id),
                titik_operasi_id: None,
                latitude: None,
                longitude: None,
                catatan,
            })
        }
        StatusKehadiran::Operasi => {
            if !lain.is_empty() {
                return Err(AppError::Conflict(
                    "Sudah ada jadwal lain pada tanggal tersebut".into(),
                ));
            }
            let jam_mulai = parse_jam_opsional(req.jam_mulai.as_deref(), "jam check-in operasi")?
                .ok_or_else(|| {
                AppError::Unprocessable("Jam check-in operasi wajib diisi".into())
            })?;
            let jam_selesai =
                parse_jam_opsional(req.jam_selesai.as_deref(), "jam check-out operasi")?
                    .ok_or_else(|| {
                        AppError::Unprocessable("Jam check-out operasi wajib diisi".into())
                    })?;
            if jam_selesai <= jam_mulai {
                return Err(AppError::Unprocessable(
                    "Jam check-out operasi harus setelah jam check-in".into(),
                ));
            }

            let titik_operasi = match req.titik_operasi_id {
                Some(id) => Some(
                    operasi::find_titik_operasi(&state.pool, id)
                        .await?
                        .ok_or_else(|| {
                            AppError::NotFound("Titik operasi tidak ditemukan".into())
                        })?,
                ),
                None => None,
            };
            if let Some(titik) = &titik_operasi
                && !titik.is_active
            {
                return Err(AppError::Unprocessable(
                    "Titik operasi yang dipilih tidak aktif".into(),
                ));
            }
            let (latitude, longitude) = match (req.latitude, req.longitude) {
                (Some(lat), Some(lng)) => {
                    validasi_koordinat(lat, lng)?;
                    (lat, lng)
                }
                (None, None) => match &titik_operasi {
                    Some(titik) => (titik.latitude, titik.longitude),
                    None => {
                        return Err(AppError::Unprocessable(
                            "Latitude dan longitude operasi wajib diisi".into(),
                        ));
                    }
                },
                _ => {
                    return Err(AppError::Unprocessable(
                        "Isi latitude dan longitude sekaligus".into(),
                    ));
                }
            };

            Ok(NilaiJadwal {
                orang,
                tanggal: req.tanggal,
                status: req.status,
                jam_mulai: Some(jam_mulai),
                jam_selesai: Some(jam_selesai),
                strong_point_id: None,
                titik_operasi_id: titik_operasi.map(|titik| titik.id),
                latitude: Some(latitude),
                longitude: Some(longitude),
                catatan,
            })
        }
        StatusKehadiran::DinasLuar => {
            if !lain.is_empty() {
                return Err(AppError::Conflict(
                    "Sudah ada jadwal lain pada tanggal tersebut".into(),
                ));
            }
            let jam_mulai =
                parse_jam_opsional(req.jam_mulai.as_deref(), "jam check-in dinas luar")?
                    .ok_or_else(|| {
                        AppError::Unprocessable("Jam check-in dinas luar wajib diisi".into())
                    })?;
            let jam_selesai =
                parse_jam_opsional(req.jam_selesai.as_deref(), "jam check-out dinas luar")?
                    .ok_or_else(|| {
                        AppError::Unprocessable("Jam check-out dinas luar wajib diisi".into())
                    })?;
            if jam_selesai <= jam_mulai {
                return Err(AppError::Unprocessable(
                    "Jam check-out dinas luar harus setelah jam check-in".into(),
                ));
            }
            let (latitude, longitude) = match (req.latitude, req.longitude) {
                (Some(lat), Some(lng)) => {
                    validasi_koordinat(lat, lng)?;
                    (lat, lng)
                }
                (None, None) => {
                    return Err(AppError::Unprocessable(
                        "Latitude dan longitude dinas luar wajib diisi".into(),
                    ));
                }
                _ => {
                    return Err(AppError::Unprocessable(
                        "Isi latitude dan longitude sekaligus".into(),
                    ));
                }
            };

            Ok(NilaiJadwal {
                orang,
                tanggal: req.tanggal,
                status: req.status,
                jam_mulai: Some(jam_mulai),
                jam_selesai: Some(jam_selesai),
                strong_point_id: None,
                titik_operasi_id: None,
                latitude: Some(latitude),
                longitude: Some(longitude),
                catatan,
            })
        }
        StatusKehadiran::Izin | StatusKehadiran::Cuti | StatusKehadiran::Sakit => {
            if !lain.is_empty() {
                return Err(AppError::Conflict(
                    "Sudah ada jadwal lain pada tanggal tersebut".into(),
                ));
            }
            let jam_mulai = parse_jam_opsional(req.jam_mulai.as_deref(), "jam absen")?;
            Ok(NilaiJadwal {
                orang,
                tanggal: req.tanggal,
                status: req.status,
                jam_mulai,
                jam_selesai: None,
                strong_point_id: None,
                titik_operasi_id: None,
                latitude: None,
                longitude: None,
                catatan,
            })
        }
        _ => unreachable!("status sudah divalidasi"),
    }
}

async fn buat_jadwal_ph_untuk(
    state: &AppState,
    nilai: &NilaiJadwal,
    robot_jadwal_id: Uuid,
    dibuat_oleh: Uuid,
) -> AppResult<Uuid> {
    let jam_mulai = nilai
        .jam_mulai
        .ok_or_else(|| AppError::Unprocessable("Jam mulai PH wajib diisi".into()))?;
    let jam_selesai = nilai
        .jam_selesai
        .ok_or_else(|| AppError::Unprocessable("Jam selesai PH wajib diisi".into()))?;
    let strong_point_id = nilai
        .strong_point_id
        .ok_or_else(|| AppError::Unprocessable("Titik strong point wajib dipilih".into()))?;
    let jadwal_ph_id = Uuid::now_v7();
    let anggota = [(nilai.orang.personel_id, None::<String>)];
    ph::create_jadwal(
        &state.pool,
        &JadwalBaru {
            id: jadwal_ph_id,
            satker_id: nilai.orang.satker_id,
            strong_point_id,
            tanggal: nilai.tanggal,
            jam_mulai,
            jam_selesai,
            sesi: sesi_dari_jam(jam_mulai),
            regu: None,
            catatan: nilai
                .catatan
                .as_deref()
                .or(Some("Dibuat otomatis oleh Robot Absensi")),
            disalin_dari_bulan: None,
            created_by: dibuat_oleh,
            personel: &anggota,
        },
    )
    .await?;
    robot::set_jadwal_ph_id(&state.pool, robot_jadwal_id, Some(jadwal_ph_id)).await?;
    Ok(jadwal_ph_id)
}

pub async fn tambah_jadwal(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<JadwalRequest>,
) -> AppResult<Json<JadwalDto>> {
    pastikan_superuser(&user)?;
    let nilai = validasi_jadwal(&state, &req, None).await?;
    let id = Uuid::now_v7();
    robot::tambah_jadwal(
        &state.pool,
        &robot::RobotJadwalBaru {
            id,
            personel_id: nilai.orang.personel_id,
            tanggal: nilai.tanggal,
            status: nilai.status,
            jam_mulai: nilai.jam_mulai,
            jam_selesai: nilai.jam_selesai,
            strong_point_id: nilai.strong_point_id,
            titik_operasi_id: nilai.titik_operasi_id,
            latitude: nilai.latitude,
            longitude: nilai.longitude,
            jadwal_ph_id: None,
            catatan: nilai.catatan.as_deref(),
            dibuat_oleh: user.id(),
        },
    )
    .await?;

    if nilai.status == StatusKehadiran::Ph
        && let Err(err) = buat_jadwal_ph_untuk(&state, &nilai, id, user.id()).await
    {
        robot::hapus_jadwal(&state.pool, id).await.ok();
        return Err(err);
    }

    robot::hapus_rencana_menunggu(&state.pool, nilai.orang.personel_id, nilai.tanggal).await?;
    let row = robot::find_jadwal(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::Internal("Jadwal robot gagal dibaca".into()))?;
    Ok(Json(JadwalDto::from(row)))
}

pub async fn ubah_jadwal(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<JadwalRequest>,
) -> AppResult<Json<JadwalDto>> {
    pastikan_superuser(&user)?;
    let existing = robot::find_jadwal(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Jadwal robot tidak ditemukan".into()))?;
    if req.personel_id != existing.personel_id {
        return Err(AppError::Unprocessable(
            "Personel jadwal tidak dapat dipindah; hapus lalu buat jadwal baru".into(),
        ));
    }
    if existing.status == StatusKehadiran::Ph
        && let Some(jadwal_ph_id) = existing.jadwal_ph_id
        && robot::count_absensi_ph_jadwal(&state.pool, jadwal_ph_id).await? > 0
    {
        return Err(AppError::Unprocessable(
            "Jadwal PH yang sudah memiliki absensi tidak dapat diubah".into(),
        ));
    }

    let nilai = validasi_jadwal(&state, &req, Some(&existing)).await?;
    let mut jadwal_ph_id = existing.jadwal_ph_id;
    if existing.status == StatusKehadiran::Ph
        && let Some(lama_id) = existing.jadwal_ph_id
    {
        if nilai.status == StatusKehadiran::Ph {
            robot::update_jadwal_ph(
                &state.pool,
                lama_id,
                nilai.orang.satker_id,
                nilai.strong_point_id.expect("sudah divalidasi"),
                nilai.tanggal,
                nilai.jam_mulai.expect("sudah divalidasi"),
                nilai.jam_selesai.expect("sudah divalidasi"),
                sesi_dari_jam(nilai.jam_mulai.expect("sudah divalidasi")),
                nilai.catatan.as_deref(),
            )
            .await?;
            robot::tambah_personel_jadwal_ph(&state.pool, lama_id, nilai.orang.personel_id).await?;
            jadwal_ph_id = Some(lama_id);
        } else {
            robot::hapus_personel_jadwal_ph(&state.pool, lama_id, existing.personel_id).await?;
            robot::hapus_jadwal_ph_kosong(&state.pool, lama_id).await?;
            jadwal_ph_id = None;
        }
    }

    robot::update_jadwal(
        &state.pool,
        id,
        &robot::RobotJadwalBaru {
            id,
            personel_id: nilai.orang.personel_id,
            tanggal: nilai.tanggal,
            status: nilai.status,
            jam_mulai: nilai.jam_mulai,
            jam_selesai: nilai.jam_selesai,
            strong_point_id: nilai.strong_point_id,
            titik_operasi_id: nilai.titik_operasi_id,
            latitude: nilai.latitude,
            longitude: nilai.longitude,
            jadwal_ph_id,
            catatan: nilai.catatan.as_deref(),
            dibuat_oleh: user.id(),
        },
    )
    .await?;

    if nilai.status == StatusKehadiran::Ph && jadwal_ph_id.is_none() {
        buat_jadwal_ph_untuk(&state, &nilai, id, user.id()).await?;
    }

    if existing.tanggal >= tanggal_hari_ini() {
        robot::hapus_rencana_menunggu(&state.pool, existing.personel_id, existing.tanggal).await?;
    }
    if nilai.tanggal >= tanggal_hari_ini() {
        robot::hapus_rencana_menunggu(&state.pool, nilai.orang.personel_id, nilai.tanggal).await?;
    }

    let row = robot::find_jadwal(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Jadwal robot tidak ditemukan".into()))?;
    Ok(Json(JadwalDto::from(row)))
}

pub async fn hapus_jadwal(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    pastikan_superuser(&user)?;
    let existing = robot::find_jadwal(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Jadwal robot tidak ditemukan".into()))?;
    if let Some(jadwal_ph_id) = existing.jadwal_ph_id {
        // Bila jadwal strong point sudah memiliki absensi, biarkan penugasan
        // personel tetap ada agar rekap Strong Point historis tidak hilang.
        if robot::count_absensi_ph_jadwal(&state.pool, jadwal_ph_id).await? == 0 {
            robot::hapus_personel_jadwal_ph(&state.pool, jadwal_ph_id, existing.personel_id)
                .await?;
            robot::hapus_jadwal_ph_kosong(&state.pool, jadwal_ph_id).await?;
        }
    }
    robot::hapus_jadwal(&state.pool, id).await?;
    if existing.tanggal >= tanggal_hari_ini() {
        robot::hapus_rencana_menunggu(&state.pool, existing.personel_id, existing.tanggal).await?;
    }
    Ok(Json(json!({ "message": "Jadwal robot dihapus" })))
}

// -------------------------------------------------------------------- absensi

#[derive(Debug, Serialize)]
pub struct AbsensiGrupDto {
    pub personel_id: Uuid,
    pub grup_id: Uuid,
    pub tanggal: NaiveDate,
    pub status_kehadiran: StatusKehadiran,
    pub piket_jenis: Option<PiketJenis>,
    pub jadwal_ph_id: Option<Uuid>,
    pub strong_point_id: Option<Uuid>,
    pub strong_point_nama: Option<String>,
    pub personel_nama: String,
    pub personel_nrp: Option<String>,
    pub personel_pangkat: String,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub pertama_at: DateTime<Utc>,
    pub terakhir_at: DateTime<Utc>,
    pub jumlah_baris: i64,
    pub masuk: Option<AbsensiDto>,
    pub pulang: Option<AbsensiDto>,
}

#[derive(Debug, Deserialize)]
pub struct AbsensiQuery {
    pub personel_id: Option<Uuid>,
    pub status: Option<StatusKehadiran>,
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
    pub q: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

pub async fn list_absensi(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<AbsensiQuery>,
) -> AppResult<Json<ListResponse<AbsensiGrupDto>>> {
    pastikan_superuser(&user)?;
    let hari_ini = tanggal_hari_ini();
    let sampai = query.sampai.unwrap_or(hari_ini);
    let dari = query.dari.unwrap_or(sampai - chrono::Duration::days(29));
    if sampai < dari {
        return Err(AppError::Unprocessable(
            "Tanggal selesai tidak boleh sebelum tanggal mulai".into(),
        ));
    }
    if (sampai - dari).num_days() > 366 {
        return Err(AppError::Unprocessable(
            "Rentang absensi maksimal 366 hari".into(),
        ));
    }
    let (page, per_page, offset) = pagination(query.page, query.per_page);
    let q = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|nilai| !nilai.is_empty());
    let (meta, total) = robot::list_grup_absensi(
        &state.pool,
        &FilterGrupAbsensi {
            personel_id: query.personel_id,
            status: query.status,
            dari,
            sampai,
            q,
            limit: per_page,
            offset,
        },
    )
    .await?;

    let kunci: Vec<(Uuid, Uuid)> = meta
        .iter()
        .map(|row| (row.personel_id, row.grup_id))
        .collect();
    let kunci_ph: Vec<(Uuid, Uuid)> = meta
        .iter()
        .filter_map(|row| row.jadwal_ph_id.map(|id| (row.personel_id, id)))
        .collect();
    let peta_strong = robot::peta_strong_point_grup(&state.pool, &kunci_ph).await?;
    let rows = robot::list_absensi_grup_banyak(&state.pool, &kunci).await?;
    let mut peta: HashMap<(Uuid, Uuid), Vec<AbsensiRow>> = HashMap::new();
    for row in rows {
        peta.entry((row.personel_id, row.grup_id))
            .or_default()
            .push(row);
    }
    let data = meta
        .into_iter()
        .map(|row| {
            let baris = peta
                .remove(&(row.personel_id, row.grup_id))
                .unwrap_or_default();
            let masuk = baris
                .iter()
                .find(|item| item.jenis == AbsensiJenis::Masuk)
                .cloned()
                .map(AbsensiDto::from);
            let pulang = baris
                .iter()
                .find(|item| item.jenis == AbsensiJenis::Pulang)
                .cloned()
                .map(AbsensiDto::from);
            let strong = row
                .jadwal_ph_id
                .and_then(|id| peta_strong.get(&(row.personel_id, id)))
                .map(|item| {
                    (
                        Some(item.strong_point_id),
                        Some(item.strong_point_nama.clone()),
                    )
                })
                .unwrap_or((None, None));
            AbsensiGrupDto {
                personel_id: row.personel_id,
                grup_id: row.grup_id,
                tanggal: row.tanggal,
                status_kehadiran: row.status_kehadiran,
                piket_jenis: row.piket_jenis,
                jadwal_ph_id: row.jadwal_ph_id,
                strong_point_id: strong.0,
                strong_point_nama: strong.1,
                personel_nama: row.personel_nama,
                personel_nrp: row.personel_nrp,
                personel_pangkat: row.personel_pangkat,
                satker_id: row.satker_id,
                satker_nama: row.satker_nama,
                pertama_at: row.pertama_at,
                terakhir_at: row.terakhir_at,
                jumlah_baris: row.jumlah_baris,
                masuk,
                pulang,
            }
        })
        .collect();
    Ok(Json(ListResponse::new(data, page, per_page, total)))
}

#[derive(Debug, Clone, Copy)]
struct LokasiHasil {
    latitude: Option<f64>,
    longitude: Option<f64>,
    akurasi_m: Option<f64>,
    jarak_m: Option<f64>,
    dalam_radius: bool,
}

fn status_butuh_lokasi(status: StatusKehadiran) -> bool {
    status.dihitung_hadir()
        && !matches!(
            status,
            StatusKehadiran::Pendidikan | StatusKehadiran::LepasDinas
        )
}

fn status_manual_diizinkan(status: StatusKehadiran) -> bool {
    matches!(
        status,
        StatusKehadiran::DinasKantor
            | StatusKehadiran::DinasLuar
            | StatusKehadiran::Piket
            | StatusKehadiran::Operasi
            | StatusKehadiran::Izin
            | StatusKehadiran::Cuti
            | StatusKehadiran::Sakit
            | StatusKehadiran::Pendidikan
            | StatusKehadiran::LepasDinas
    )
}

async fn evaluasi_titik_dinas(
    state: &AppState,
    satker_id: Uuid,
    lat: f64,
    lng: f64,
    akurasi: Option<f64>,
) -> AppResult<(Option<f64>, bool)> {
    let rows = titik_dinas::list_aktif_for_satker(&state.pool, satker_id).await?;
    let titik: Vec<geofence::Titik> = rows
        .iter()
        .map(|row| geofence::Titik {
            id: row.id,
            nama: row.nama.clone(),
            latitude: row.latitude,
            longitude: row.longitude,
            radius_m: row.radius_m,
            jenis: row.jenis,
        })
        .collect();
    if titik.is_empty() {
        return Ok((None, false));
    }
    let hasil = geofence::evaluasi(&titik, lat, lng, akurasi.unwrap_or(0.0));
    Ok((hasil.jarak_m, hasil.dalam_radius))
}

#[allow(clippy::too_many_arguments)]
async fn hitung_lokasi(
    state: &AppState,
    satker_id: Uuid,
    status: StatusKehadiran,
    lat_req: Option<f64>,
    lng_req: Option<f64>,
    lat_lama: Option<f64>,
    lng_lama: Option<f64>,
    akurasi_lama: Option<f64>,
) -> AppResult<LokasiHasil> {
    if !status_butuh_lokasi(status) {
        return Ok(LokasiHasil {
            latitude: None,
            longitude: None,
            akurasi_m: None,
            jarak_m: None,
            dalam_radius: false,
        });
    }

    let (lat, lng, akurasi) = match (lat_req, lng_req) {
        (Some(lat), Some(lng)) => {
            validasi_koordinat(lat, lng)?;
            (lat, lng, Some(mesin::akurasi_acak()))
        }
        (None, None) if lat_lama.is_some() && lng_lama.is_some() => {
            let lat = lat_lama.expect("sudah dicek");
            let lng = lng_lama.expect("sudah dicek");
            (lat, lng, akurasi_lama)
        }
        (None, None) => {
            if status == StatusKehadiran::Operasi {
                return Err(AppError::Unprocessable(
                    "Latitude dan longitude operasi wajib diisi".into(),
                ));
            }
            let titik = titik_dinas::list_aktif_for_satker(&state.pool, satker_id).await?;
            let terpilih = titik
                .iter()
                .find(|t| t.jenis == TitikDinasJenis::Kantor)
                .or_else(|| titik.first())
                .ok_or_else(|| {
                    AppError::Unprocessable("Satker belum memiliki titik dinas aktif".into())
                })?;
            let (lat, lng) = mesin::acak_lokasi_dalam_radius(
                terpilih.latitude,
                terpilih.longitude,
                terpilih.radius_m,
            );
            (lat, lng, Some(mesin::akurasi_acak()))
        }
        _ => {
            return Err(AppError::Unprocessable(
                "Isi latitude dan longitude sekaligus".into(),
            ));
        }
    };

    let (jarak_m, dalam_radius) = evaluasi_titik_dinas(state, satker_id, lat, lng, akurasi).await?;
    Ok(LokasiHasil {
        latitude: Some(lat),
        longitude: Some(lng),
        akurasi_m: akurasi,
        jarak_m,
        dalam_radius,
    })
}

#[allow(clippy::too_many_arguments)]
async fn simpan_baris_manual(
    state: &AppState,
    orang: &RobotPersonelRow,
    id: Uuid,
    grup_id: Uuid,
    tanggal: NaiveDate,
    jenis: AbsensiJenis,
    status: StatusKehadiran,
    piket_jenis: Option<PiketJenis>,
    jam: NaiveTime,
    lokasi: LokasiHasil,
    catatan: Option<&str>,
    foto_bytes: &[u8],
    liveness_skor: f64,
    face_skor: f64,
) -> AppResult<Uuid> {
    let key = storage::kunci_absensi(orang.satker_id, tanggal, id, "jpg");
    state.storage.save(&key, foto_bytes).await?;
    let captured_at = mesin::waktu_lokal_ke_utc(tanggal, jam);
    let model = state.settings.face_model.clone();
    let baru = NewAbsensi {
        id,
        grup_id,
        jadwal_ph_id: None,
        titik_apel_id: None,
        client_uuid: Uuid::now_v7(),
        personel_id: orang.personel_id,
        satker_id: orang.satker_id,
        tanggal,
        jenis,
        status_kehadiran: status,
        piket_jenis,
        captured_at,
        jam,
        latitude: lokasi.latitude,
        longitude: lokasi.longitude,
        akurasi_m: lokasi.akurasi_m,
        jarak_m: lokasi.jarak_m,
        dalam_radius: lokasi.dalam_radius,
        tugas_luar: false,
        lanjut_dari_ph: false,
        kanal: Some(orang.kanal_absensi.as_str()),
        is_mock_suspect: false,
        is_offline: false,
        foto_path: Some(&key),
        device_id: Some("robot"),
        perlu_verifikasi: false,
        liveness_passed: Some(true),
        liveness_challenge: Some("kedip_tengok"),
        liveness_skor: Some(liveness_skor),
        face_match_skor: Some(face_skor),
        face_match_lulus: Some(true),
        face_match_model: Some(&model),
        face_match_foto_id: None,
    };
    if let Err(err) = absensi::insert(&state.pool, &baru).await {
        state.storage.remove(&key).await.ok();
        return Err(err);
    }
    robot::set_catatan_absensi(&state.pool, id, catatan).await?;
    Ok(id)
}

fn pilih_strong_point_manual(
    penempatan: &[StrongPointRow],
    strong_point_id: Option<Uuid>,
) -> AppResult<StrongPointRow> {
    let titik = match strong_point_id {
        Some(id) => penempatan
            .iter()
            .find(|titik| titik.id == id)
            .cloned()
            .ok_or_else(|| {
                AppError::Unprocessable("Titik strong point bukan penempatan anggota ini".into())
            })?,
        None => match penempatan {
            [tetap] => tetap.clone(),
            [] => {
                return Err(AppError::Unprocessable(
                    "Tempatkan anggota pada titik strong point terlebih dahulu (menu Penempatan Anggota)"
                        .into(),
                ));
            }
            _ => {
                return Err(AppError::Unprocessable(
                    "Anggota memiliki lebih dari satu titik strong point; pilih salah satu".into(),
                ));
            }
        },
    };
    if !titik.is_active {
        return Err(AppError::Unprocessable(
            "Titik strong point yang dipilih tidak aktif".into(),
        ));
    }
    Ok(titik)
}

struct LokasiPhManual {
    latitude: f64,
    longitude: f64,
    akurasi_m: f64,
    jarak_m: f64,
    dalam_radius: bool,
}

fn lokasi_ph_manual(
    strong: &StrongPointRow,
    lat_req: Option<f64>,
    lng_req: Option<f64>,
) -> AppResult<LokasiPhManual> {
    let (lat, lng) = match (lat_req, lng_req) {
        (Some(lat), Some(lng)) => {
            validasi_koordinat(lat, lng)?;
            (lat, lng)
        }
        (None, None) => {
            mesin::acak_lokasi_dalam_radius(strong.latitude, strong.longitude, strong.radius_m)
        }
        _ => {
            return Err(AppError::Unprocessable(
                "Isi latitude dan longitude sekaligus".into(),
            ));
        }
    };
    let jarak = mesin::bulat_dua(geofence::haversine_m(
        lat,
        lng,
        strong.latitude,
        strong.longitude,
    ));
    Ok(LokasiPhManual {
        latitude: lat,
        longitude: lng,
        akurasi_m: mesin::akurasi_acak(),
        jarak_m: jarak,
        dalam_radius: jarak <= f64::from(strong.radius_m),
    })
}

async fn pastikan_jadwal_ph_manual(
    state: &AppState,
    orang: &RobotPersonelRow,
    strong: &StrongPointRow,
    tanggal: NaiveDate,
    jam_mulai: NaiveTime,
    jam_selesai: NaiveTime,
    dibuat_oleh: Uuid,
) -> AppResult<JadwalPhRow> {
    let sesi = sesi_dari_jam(jam_mulai);
    if let Some(row) = robot::cari_jadwal_ph_untuk(&state.pool, strong.id, tanggal, sesi).await? {
        if !robot::ada_personel_jadwal_ph(&state.pool, row.id, orang.personel_id).await? {
            robot::tambah_personel_jadwal_ph(&state.pool, row.id, orang.personel_id).await?;
        }
        return Ok(row);
    }

    let id = Uuid::now_v7();
    let anggota = [(orang.personel_id, None::<String>)];
    ph::create_jadwal(
        &state.pool,
        &JadwalBaru {
            id,
            satker_id: orang.satker_id,
            strong_point_id: strong.id,
            tanggal,
            jam_mulai,
            jam_selesai,
            sesi,
            regu: None,
            catatan: Some("Dibuat manual melalui Robot Absensi"),
            disalin_dari_bulan: None,
            created_by: dibuat_oleh,
            personel: &anggota,
        },
    )
    .await?;
    robot::find_jadwal_ph(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::Internal("Jadwal PH manual gagal dibaca".into()))
}

#[allow(clippy::too_many_arguments)]
async fn simpan_baris_ph_manual(
    state: &AppState,
    orang: &RobotPersonelRow,
    jadwal_ph: &JadwalPhRow,
    strong: &StrongPointRow,
    tanggal: NaiveDate,
    jenis: AbsensiJenis,
    jam: NaiveTime,
    lokasi: &LokasiPhManual,
    catatan: Option<&str>,
) -> AppResult<(Uuid, Uuid, String)> {
    let bytes = mesin::foto_absensi_acak(state, orang.personel_id).await?;
    let (liveness_skor, face_skor) = mesin::metadata_foto_acak(state.settings.face_match_threshold);
    let face_model = state.settings.face_model.clone();
    let captured_at = mesin::waktu_lokal_ke_utc(tanggal, jam);
    let id = Uuid::now_v7();
    let key = storage::kunci_ph(strong.satker_id, tanggal, id, "jpg");
    state.storage.save(&key, &bytes).await?;
    let menit_telat = if jenis == AbsensiJenis::Masuk && jam > jadwal_ph.jam_mulai {
        (jam - jadwal_ph.jam_mulai).num_minutes().max(0) as i32
    } else {
        0
    };
    let menit_pulang_cepat = if jenis == AbsensiJenis::Pulang && jam < jadwal_ph.jam_selesai {
        (jadwal_ph.jam_selesai - jam).num_minutes().max(0) as i32
    } else {
        0
    };

    let new_ph = NewAbsensiPh {
        id,
        client_uuid: Uuid::now_v7(),
        jadwal_ph_id: jadwal_ph.id,
        personel_id: orang.personel_id,
        strong_point_id: strong.id,
        satker_id: jadwal_ph.satker_id,
        jenis,
        captured_at,
        jam,
        latitude: Some(lokasi.latitude),
        longitude: Some(lokasi.longitude),
        akurasi_m: Some(lokasi.akurasi_m),
        jarak_m: Some(lokasi.jarak_m),
        dalam_radius: lokasi.dalam_radius,
        foto_path: Some(key.clone()),
        is_offline: false,
        is_mock_suspect: false,
        perlu_verifikasi: false,
        menit_telat,
        menit_pulang_cepat,
        lanjut_status: None,
        liveness_passed: Some(true),
        liveness_challenge: Some("kedip_tengok".into()),
        liveness_skor: Some(liveness_skor),
        kanal: Some(orang.kanal_absensi.clone()),
        face_match_skor: Some(face_skor),
        face_match_lulus: Some(true),
        face_match_model: Some(face_model.clone()),
        face_match_foto_id: None,
    };
    let inserted = match ph::insert_absensi_ph(&state.pool, &new_ph).await {
        Ok(jumlah) => jumlah,
        Err(err) => {
            state.storage.remove(&key).await.ok();
            return Err(err);
        }
    };
    if inserted == 0 {
        state.storage.remove(&key).await.ok();
        return Err(AppError::Conflict(
            "Absensi PH pada jadwal ini sudah tercatat".into(),
        ));
    }

    let mirror_id = Uuid::new_v5(&Uuid::NAMESPACE_OID, format!("absensi-ph-{id}").as_bytes());
    let mirror = NewAbsensi {
        id: mirror_id,
        grup_id: jadwal_ph.id,
        jadwal_ph_id: Some(jadwal_ph.id),
        titik_apel_id: None,
        client_uuid: Uuid::new_v5(
            &Uuid::NAMESPACE_OID,
            format!("absensi-ph-client-{id}").as_bytes(),
        ),
        personel_id: orang.personel_id,
        satker_id: jadwal_ph.satker_id,
        tanggal,
        jenis,
        status_kehadiran: StatusKehadiran::Ph,
        piket_jenis: None,
        captured_at,
        jam,
        latitude: Some(lokasi.latitude),
        longitude: Some(lokasi.longitude),
        akurasi_m: Some(lokasi.akurasi_m),
        jarak_m: Some(lokasi.jarak_m),
        dalam_radius: lokasi.dalam_radius,
        tugas_luar: false,
        lanjut_dari_ph: false,
        kanal: Some(orang.kanal_absensi.as_str()),
        is_mock_suspect: false,
        is_offline: false,
        foto_path: Some(&key),
        device_id: Some("robot"),
        perlu_verifikasi: false,
        liveness_passed: Some(true),
        liveness_challenge: Some("kedip_tengok"),
        liveness_skor: Some(liveness_skor),
        face_match_skor: Some(face_skor),
        face_match_lulus: Some(true),
        face_match_model: Some(&face_model),
        face_match_foto_id: None,
    };
    if let Err(err) = absensi::insert(&state.pool, &mirror).await {
        robot::hapus_absensi_ph_id(&state.pool, id).await.ok();
        state.storage.remove(&key).await.ok();
        return Err(err);
    }
    robot::set_catatan_absensi(&state.pool, mirror_id, catatan).await?;
    robot::set_catatan_absensi_ph(&state.pool, id, catatan).await?;
    Ok((id, mirror_id, key))
}

#[derive(Debug, Deserialize)]
pub struct BuatAbsensiRequest {
    pub personel_id: Uuid,
    pub tanggal: NaiveDate,
    pub status_kehadiran: StatusKehadiran,
    pub piket_jenis: Option<PiketJenis>,
    pub jam_masuk: String,
    pub jam_pulang: Option<String>,
    pub latitude_masuk: Option<f64>,
    pub longitude_masuk: Option<f64>,
    pub latitude_pulang: Option<f64>,
    pub longitude_pulang: Option<f64>,
    /// Titik strong point penempatan anggota (wajib untuk status PH; bila kosong
    /// dipilih otomatis bila anggota hanya punya satu penempatan).
    pub strong_point_id: Option<Uuid>,
    pub catatan_verifikator: Option<String>,
}

async fn tambah_absensi_ph(
    state: &AppState,
    orang: &RobotPersonelRow,
    req: &BuatAbsensiRequest,
    dibuat_oleh: Uuid,
) -> AppResult<Json<serde_json::Value>> {
    let jam_masuk = parse_jam(&req.jam_masuk, "jam masuk")?;
    let jam_pulang = parse_jam_opsional(req.jam_pulang.as_deref(), "jam pulang")?
        .ok_or_else(|| AppError::Unprocessable("Jam pulang wajib diisi untuk status PH".into()))?;
    if jam_pulang <= jam_masuk {
        return Err(AppError::Unprocessable(
            "Jam pulang harus setelah jam masuk".into(),
        ));
    }
    let penempatan = robot::list_penempatan(&state.pool, orang.personel_id).await?;
    let strong = pilih_strong_point_manual(&penempatan, req.strong_point_id)?;
    let lokasi_masuk = lokasi_ph_manual(&strong, req.latitude_masuk, req.longitude_masuk)?;
    let lokasi_pulang = lokasi_ph_manual(&strong, req.latitude_pulang, req.longitude_pulang)?;
    let catatan = req
        .catatan_verifikator
        .as_deref()
        .map(str::trim)
        .filter(|nilai| !nilai.is_empty());

    let jadwal_ph = pastikan_jadwal_ph_manual(
        state,
        orang,
        &strong,
        req.tanggal,
        jam_masuk,
        jam_pulang,
        dibuat_oleh,
    )
    .await?;
    if ph::exists_absensi_ph(
        &state.pool,
        jadwal_ph.id,
        orang.personel_id,
        AbsensiJenis::Masuk,
    )
    .await?
    {
        return Err(AppError::Conflict(
            "Absensi PH masuk pada jadwal ini sudah tercatat".into(),
        ));
    }
    if ph::exists_absensi_ph(
        &state.pool,
        jadwal_ph.id,
        orang.personel_id,
        AbsensiJenis::Pulang,
    )
    .await?
    {
        return Err(AppError::Conflict(
            "Absensi PH pulang pada jadwal ini sudah tercatat".into(),
        ));
    }

    let (id_ph_masuk, id_absensi_masuk, key_masuk) = simpan_baris_ph_manual(
        state,
        orang,
        &jadwal_ph,
        &strong,
        req.tanggal,
        AbsensiJenis::Masuk,
        jam_masuk,
        &lokasi_masuk,
        catatan,
    )
    .await?;
    if let Err(err) = simpan_baris_ph_manual(
        state,
        orang,
        &jadwal_ph,
        &strong,
        req.tanggal,
        AbsensiJenis::Pulang,
        jam_pulang,
        &lokasi_pulang,
        catatan,
    )
    .await
    {
        robot::hapus_absensi_ph_id(&state.pool, id_ph_masuk)
            .await
            .ok();
        robot::hapus_absensi_id(&state.pool, id_absensi_masuk)
            .await
            .ok();
        state.storage.remove(&key_masuk).await.ok();
        return Err(err);
    }

    Ok(Json(json!({
        "message": "Absensi PH ditambahkan",
        "grup_id": jadwal_ph.id,
        "jadwal_ph_id": jadwal_ph.id,
        "strong_point_id": strong.id,
        "personel_id": orang.personel_id,
        "tanggal": req.tanggal,
    })))
}

pub async fn tambah_absensi(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<BuatAbsensiRequest>,
) -> AppResult<Json<serde_json::Value>> {
    pastikan_superuser(&user)?;
    let orang = robot::find_personel(&state.pool, req.personel_id)
        .await?
        .ok_or_else(|| {
            AppError::Unprocessable("Personel belum terdaftar dalam daftar Robot Absensi".into())
        })?;
    if !orang.personel_aktif {
        return Err(AppError::Unprocessable("Personel nonaktif".into()));
    }
    if req.status_kehadiran == StatusKehadiran::Ph {
        return tambah_absensi_ph(&state, &orang, &req, user.id()).await;
    }
    if !status_manual_diizinkan(req.status_kehadiran) {
        return Err(AppError::Unprocessable(
            "Status absensi tidak didukung untuk tambah manual".into(),
        ));
    }
    if req.status_kehadiran == StatusKehadiran::Pendidikan && !orang.sedang_pendidikan {
        return Err(AppError::Unprocessable(
            "Status Pendidikan hanya untuk personel yang ditandai sedang pendidikan".into(),
        ));
    }

    let jam_masuk = parse_jam(&req.jam_masuk, "jam masuk")?;
    let jam_pulang = parse_jam_opsional(req.jam_pulang.as_deref(), "jam pulang")?;
    let piket_jenis = if req.status_kehadiran == StatusKehadiran::Piket {
        Some(req.piket_jenis.unwrap_or(PiketJenis::DuaPuluhEmpatJam))
    } else {
        None
    };
    let piket_bebas =
        req.status_kehadiran == StatusKehadiran::Piket && piket_jenis == Some(PiketJenis::Bebas);
    let perlu_checkout = req.status_kehadiran.butuh_checkout() && !piket_bebas;
    if let Some(jp) = jam_pulang
        && perlu_checkout
        && jp <= jam_masuk
    {
        return Err(AppError::Unprocessable(
            "Jam pulang harus setelah jam masuk".into(),
        ));
    }
    let jam_pulang = if perlu_checkout { jam_pulang } else { None };

    let lokasi_masuk = hitung_lokasi(
        &state,
        orang.satker_id,
        req.status_kehadiran,
        req.latitude_masuk,
        req.longitude_masuk,
        None,
        None,
        None,
    )
    .await?;
    let lokasi_pulang = hitung_lokasi(
        &state,
        orang.satker_id,
        req.status_kehadiran,
        req.latitude_pulang,
        req.longitude_pulang,
        None,
        None,
        None,
    )
    .await?;

    let foto_masuk = mesin::foto_absensi_acak(&state, orang.personel_id).await?;
    let (live_m, face_m) = mesin::metadata_foto_acak(state.settings.face_match_threshold);
    let grup_id = Uuid::now_v7();
    let id_masuk = Uuid::now_v7();
    let catatan = req
        .catatan_verifikator
        .as_deref()
        .map(str::trim)
        .filter(|nilai| !nilai.is_empty());
    let id_masuk = simpan_baris_manual(
        &state,
        &orang,
        id_masuk,
        grup_id,
        req.tanggal,
        AbsensiJenis::Masuk,
        req.status_kehadiran,
        piket_jenis,
        jam_masuk,
        lokasi_masuk,
        catatan,
        &foto_masuk,
        live_m,
        face_m,
    )
    .await?;

    if let Some(jp) = jam_pulang {
        let foto_pulang = mesin::foto_absensi_acak(&state, orang.personel_id).await?;
        let (live_p, face_p) = mesin::metadata_foto_acak(state.settings.face_match_threshold);
        let id_pulang = Uuid::now_v7();
        if let Err(err) = simpan_baris_manual(
            &state,
            &orang,
            id_pulang,
            grup_id,
            req.tanggal,
            AbsensiJenis::Pulang,
            req.status_kehadiran,
            piket_jenis,
            jp,
            lokasi_pulang,
            catatan,
            &foto_pulang,
            live_p,
            face_p,
        )
        .await
        {
            robot::hapus_absensi_id(&state.pool, id_masuk).await.ok();
            return Err(err);
        }
    }

    Ok(Json(json!({
        "message": "Absensi ditambahkan",
        "grup_id": grup_id,
        "personel_id": orang.personel_id,
        "tanggal": req.tanggal,
    })))
}

#[derive(Debug, Deserialize)]
pub struct UbahAbsensiRequest {
    pub tanggal: Option<NaiveDate>,
    pub status_kehadiran: Option<StatusKehadiran>,
    pub piket_jenis: Option<PiketJenis>,
    pub jam_masuk: Option<String>,
    pub jam_pulang: Option<String>,
    pub latitude_masuk: Option<f64>,
    pub longitude_masuk: Option<f64>,
    pub latitude_pulang: Option<f64>,
    pub longitude_pulang: Option<f64>,
    /// Titik strong point penempatan anggota (untuk absensi PH).
    pub strong_point_id: Option<Uuid>,
    pub ganti_foto: Option<bool>,
    pub catatan_verifikator: Option<String>,
}

fn baris_jenis(rows: &[AbsensiRow], jenis: AbsensiJenis) -> Option<&AbsensiRow> {
    rows.iter().find(|row| row.jenis == jenis)
}

pub async fn ubah_absensi(
    State(state): State<AppState>,
    user: AuthUser,
    Path((personel_id, grup_id)): Path<(Uuid, Uuid)>,
    Json(req): Json<UbahAbsensiRequest>,
) -> AppResult<Json<serde_json::Value>> {
    pastikan_superuser(&user)?;
    let orang = robot::find_personel(&state.pool, personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Anggota robot tidak ditemukan".into()))?;
    let rows = robot::list_absensi_grup(&state.pool, personel_id, grup_id).await?;
    if rows.is_empty() {
        return Err(AppError::NotFound("Absensi tidak ditemukan".into()));
    }
    let is_ph = rows
        .iter()
        .any(|row| row.status_kehadiran == StatusKehadiran::Ph || row.jadwal_ph_id.is_some());
    let tanggal_lama = rows[0].tanggal;
    let status_lama = rows[0].status_kehadiran;

    if is_ph {
        if let Some(tgl) = req.tanggal
            && tgl != tanggal_lama
        {
            return Err(AppError::Unprocessable(
                "Tanggal absensi PH mengikuti jadwal strong point dan tidak dapat diubah".into(),
            ));
        }
        if let Some(status) = req.status_kehadiran
            && status != StatusKehadiran::Ph
        {
            return Err(AppError::Unprocessable(
                "Status absensi PH tidak dapat diubah".into(),
            ));
        }
        return ubah_absensi_ph(&state, &orang, &rows, grup_id, &req).await;
    }

    let tanggal = req.tanggal.unwrap_or(tanggal_lama);
    let status = req.status_kehadiran.unwrap_or(status_lama);
    if !status_manual_diizinkan(status) {
        return Err(AppError::Unprocessable(
            "Status PH / Strong Point tidak dapat dipilih saat mengubah absensi ini; hapus lalu tambahkan absensi baru dengan status PH / Strong Point".into(),
        ));
    }
    if status == StatusKehadiran::Pendidikan && !orang.sedang_pendidikan {
        return Err(AppError::Unprocessable(
            "Status Pendidikan hanya untuk personel yang ditandai sedang pendidikan".into(),
        ));
    }
    let piket_jenis = if status == StatusKehadiran::Piket {
        Some(
            req.piket_jenis
                .or_else(|| rows[0].piket_jenis)
                .unwrap_or(PiketJenis::DuaPuluhEmpatJam),
        )
    } else {
        None
    };
    let piket_bebas = status == StatusKehadiran::Piket && piket_jenis == Some(PiketJenis::Bebas);
    let perlu_checkout = status.butuh_checkout() && !piket_bebas;
    let catatan = req
        .catatan_verifikator
        .as_deref()
        .map(str::trim)
        .filter(|nilai| !nilai.is_empty());

    let ganti_foto = req.ganti_foto.unwrap_or(false);
    let mut ada_masuk = false;
    for row in &rows {
        if row.jenis == AbsensiJenis::Pulang && !perlu_checkout {
            continue;
        }
        if row.jenis == AbsensiJenis::Masuk {
            ada_masuk = true;
        }
        let jam = match row.jenis {
            AbsensiJenis::Masuk => match req.jam_masuk.as_deref() {
                Some(teks) => parse_jam(teks, "jam masuk")?,
                None => row.jam,
            },
            AbsensiJenis::Pulang => match req.jam_pulang.as_deref() {
                Some(teks) if !teks.trim().is_empty() => parse_jam(teks, "jam pulang")?,
                _ => row.jam,
            },
        };
        let (lat_req, lng_req) = match row.jenis {
            AbsensiJenis::Masuk => (req.latitude_masuk, req.longitude_masuk),
            AbsensiJenis::Pulang => (req.latitude_pulang, req.longitude_pulang),
        };
        let lokasi = hitung_lokasi(
            &state,
            orang.satker_id,
            status,
            lat_req,
            lng_req,
            row.latitude,
            row.longitude,
            row.akurasi_m,
        )
        .await?;
        let captured_at = mesin::waktu_lokal_ke_utc(tanggal, jam);
        let (foto_baru, live_baru, face_baru) = if ganti_foto {
            let bytes = mesin::foto_absensi_acak(&state, personel_id).await?;
            let key = storage::kunci_absensi(orang.satker_id, tanggal, row.id, "jpg");
            state.storage.save(&key, &bytes).await?;
            let (live, face) = mesin::metadata_foto_acak(state.settings.face_match_threshold);
            (Some(key), Some(live), Some(face))
        } else {
            (None, None, None)
        };
        robot::update_absensi_manual(
            &state.pool,
            row.id,
            tanggal,
            status,
            piket_jenis,
            captured_at,
            jam,
            lokasi.latitude,
            lokasi.longitude,
            lokasi.akurasi_m,
            lokasi.jarak_m,
            lokasi.dalam_radius,
            foto_baru.as_deref(),
            catatan,
            ganti_foto,
            live_baru.map(|_| true),
            live_baru.map(|_| "kedip_tengok"),
            live_baru,
            face_baru,
            face_baru.map(|_| true),
            Some(&state.settings.face_model),
        )
        .await?;
    }

    // Hapus baris pulang bila status baru tidak membutuhkan check-out.
    if !perlu_checkout && let Some(pulang) = baris_jenis(&rows, AbsensiJenis::Pulang) {
        robot::hapus_absensi_id(&state.pool, pulang.id).await?;
    }

    // Buat baris pulang baru bila diminta dan belum ada.
    if perlu_checkout
        && baris_jenis(&rows, AbsensiJenis::Pulang).is_none()
        && let Some(teks) = req
            .jam_pulang
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
    {
        let jam_pulang = parse_jam(teks, "jam pulang")?;
        let masuk = baris_jenis(&rows, AbsensiJenis::Masuk);
        if let Some(masuk) = masuk
            && jam_pulang <= masuk.jam
        {
            return Err(AppError::Unprocessable(
                "Jam pulang harus setelah jam masuk".into(),
            ));
        }
        let lokasi_pulang = hitung_lokasi(
            &state,
            orang.satker_id,
            status,
            req.latitude_pulang,
            req.longitude_pulang,
            None,
            None,
            None,
        )
        .await?;
        let bytes = mesin::foto_absensi_acak(&state, personel_id).await?;
        let (live, face) = mesin::metadata_foto_acak(state.settings.face_match_threshold);
        simpan_baris_manual(
            &state,
            &orang,
            Uuid::now_v7(),
            grup_id,
            tanggal,
            AbsensiJenis::Pulang,
            status,
            piket_jenis,
            jam_pulang,
            lokasi_pulang,
            catatan,
            &bytes,
            live,
            face,
        )
        .await?;
    }
    let _ = ada_masuk;

    Ok(Json(json!({ "message": "Absensi diperbarui" })))
}

async fn ubah_absensi_ph(
    state: &AppState,
    orang: &RobotPersonelRow,
    rows: &[AbsensiRow],
    _grup_id: Uuid,
    req: &UbahAbsensiRequest,
) -> AppResult<Json<serde_json::Value>> {
    let jadwal_ph_id = rows
        .iter()
        .find_map(|row| row.jadwal_ph_id)
        .ok_or_else(|| {
            AppError::Unprocessable("Absensi PH tidak memiliki jadwal strong point".into())
        })?;
    let jadwal_ph = robot::find_jadwal_ph(&state.pool, jadwal_ph_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Jadwal PH strong point tidak ditemukan".into()))?;
    let penempatan = robot::list_penempatan(&state.pool, orang.personel_id).await?;
    let strong_dipilih = match req.strong_point_id {
        Some(id) => Some(pilih_strong_point_manual(&penempatan, Some(id))?),
        None => None,
    };
    if let Some(titik_baru) = &strong_dipilih
        && titik_baru.id != jadwal_ph.strong_point_id
    {
        if jadwal_ph.jumlah_personel > 1 {
            return Err(AppError::Unprocessable(
                "Jadwal PH dipakai lebih dari satu personel; titik strong point tidak dapat diubah dari sini"
                    .into(),
            ));
        }
        let sesi = jadwal_ph
            .sesi
            .clone()
            .unwrap_or_else(|| sesi_dari_jam(jadwal_ph.jam_mulai).to_string());
        robot::update_jadwal_ph(
            &state.pool,
            jadwal_ph.id,
            jadwal_ph.satker_id,
            titik_baru.id,
            jadwal_ph.tanggal,
            jadwal_ph.jam_mulai,
            jadwal_ph.jam_selesai,
            &sesi,
            jadwal_ph.catatan.as_deref(),
        )
        .await?;
    }
    let ganti_foto = req.ganti_foto.unwrap_or(false);
    let catatan = req
        .catatan_verifikator
        .as_deref()
        .map(str::trim)
        .filter(|nilai| !nilai.is_empty());

    for row in rows {
        let jam = match row.jenis {
            AbsensiJenis::Masuk => match req.jam_masuk.as_deref() {
                Some(teks) => parse_jam(teks, "jam masuk")?,
                None => row.jam,
            },
            AbsensiJenis::Pulang => match req.jam_pulang.as_deref() {
                Some(teks) if !teks.trim().is_empty() => parse_jam(teks, "jam pulang")?,
                _ => row.jam,
            },
        };
        let (lat_lama, lng_lama, akurasi_lama) = (row.latitude, row.longitude, row.akurasi_m);
        let (lat_req, lng_req) = match row.jenis {
            AbsensiJenis::Masuk => (req.latitude_masuk, req.longitude_masuk),
            AbsensiJenis::Pulang => (req.latitude_pulang, req.longitude_pulang),
        };
        let strong_lama_id =
            robot::strong_point_absensi_ph(&state.pool, jadwal_ph_id, orang.personel_id, row.jenis)
                .await?
                .unwrap_or(jadwal_ph.strong_point_id);
        let strong_id = strong_dipilih
            .as_ref()
            .map(|titik| titik.id)
            .unwrap_or(strong_lama_id);
        let strong = match &strong_dipilih {
            Some(titik) => titik.clone(),
            None => ph::find_strong_point(&state.pool, strong_id)
                .await?
                .ok_or_else(|| AppError::NotFound("Titik strong point tidak ditemukan".into()))?,
        };
        let (lat, lng, akurasi) = match (lat_req, lng_req) {
            (Some(lat), Some(lng)) => {
                validasi_koordinat(lat, lng)?;
                (Some(lat), Some(lng), Some(mesin::akurasi_acak()))
            }
            (None, None) if strong_id != strong_lama_id => {
                let (lat, lng) = mesin::acak_lokasi_dalam_radius(
                    strong.latitude,
                    strong.longitude,
                    strong.radius_m,
                );
                (Some(lat), Some(lng), Some(mesin::akurasi_acak()))
            }
            (None, None) => (lat_lama, lng_lama, akurasi_lama),
            _ => {
                return Err(AppError::Unprocessable(
                    "Isi latitude dan longitude sekaligus".into(),
                ));
            }
        };
        let (jarak_m, dalam_radius) = match (lat, lng) {
            (Some(lat), Some(lng)) => {
                let jarak = mesin::bulat_dua(geofence::haversine_m(
                    lat,
                    lng,
                    strong.latitude,
                    strong.longitude,
                ));
                (Some(jarak), jarak <= f64::from(strong.radius_m))
            }
            _ => (None, false),
        };
        let captured_at = mesin::waktu_lokal_ke_utc(row.tanggal, jam);
        let (foto_baru, live_baru, face_baru) = if ganti_foto {
            let bytes = mesin::foto_absensi_acak(state, orang.personel_id).await?;
            let key = storage::kunci_absensi(orang.satker_id, row.tanggal, row.id, "jpg");
            state.storage.save(&key, &bytes).await?;
            let (live, face) = mesin::metadata_foto_acak(state.settings.face_match_threshold);
            (Some(key), Some(live), Some(face))
        } else {
            (None, None, None)
        };
        let menit_telat = if row.jenis == AbsensiJenis::Masuk && jam > jadwal_ph.jam_mulai {
            (jam - jadwal_ph.jam_mulai).num_minutes().max(0) as i32
        } else {
            0
        };
        let menit_pulang_cepat = if row.jenis == AbsensiJenis::Pulang && jam < jadwal_ph.jam_selesai
        {
            (jadwal_ph.jam_selesai - jam).num_minutes().max(0) as i32
        } else {
            0
        };

        robot::update_absensi_manual(
            &state.pool,
            row.id,
            row.tanggal,
            StatusKehadiran::Ph,
            None,
            captured_at,
            jam,
            lat,
            lng,
            akurasi,
            jarak_m,
            dalam_radius,
            foto_baru.as_deref(),
            catatan,
            ganti_foto,
            live_baru.map(|_| true),
            live_baru.map(|_| "kedip_tengok"),
            live_baru,
            face_baru,
            face_baru.map(|_| true),
            Some(&state.settings.face_model),
        )
        .await?;

        if let Some(ap_id) =
            robot::cari_absensi_ph_id(&state.pool, jadwal_ph_id, orang.personel_id, row.jenis)
                .await?
        {
            robot::update_absensi_ph_manual(
                &state.pool,
                ap_id,
                strong_id,
                captured_at,
                jam,
                lat,
                lng,
                akurasi,
                jarak_m,
                dalam_radius,
                foto_baru.as_deref(),
                catatan,
                menit_telat,
                menit_pulang_cepat,
                ganti_foto,
                live_baru.map(|_| true),
                live_baru.map(|_| "kedip_tengok"),
                live_baru,
                face_baru,
                face_baru.map(|_| true),
                Some(&state.settings.face_model),
            )
            .await?;
        }
    }
    Ok(Json(json!({ "message": "Absensi PH diperbarui" })))
}

pub async fn hapus_absensi(
    State(state): State<AppState>,
    user: AuthUser,
    Path((personel_id, grup_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<serde_json::Value>> {
    pastikan_superuser(&user)?;
    let _ = robot::find_personel(&state.pool, personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Anggota robot tidak ditemukan".into()))?;
    let rows = robot::list_absensi_grup(&state.pool, personel_id, grup_id).await?;
    if rows.is_empty() {
        return Err(AppError::NotFound("Absensi tidak ditemukan".into()));
    }
    for row in &rows {
        if let Some(jadwal_ph_id) = row.jadwal_ph_id {
            robot::hapus_absensi_ph_jadwal_personel(&state.pool, jadwal_ph_id, personel_id).await?;
        }
    }
    let jumlah = robot::hapus_absensi_grup(&state.pool, personel_id, grup_id).await?;
    Ok(Json(json!({
        "message": format!("{jumlah} baris absensi dihapus")
    })))
}

// ------------------------------------------------------------------ aktivitas

#[derive(Debug, Deserialize)]
pub struct AktivitasQuery {
    pub tanggal: Option<NaiveDate>,
    pub personel_id: Option<Uuid>,
    pub limit: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct AktivitasDto {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub personel_nama: String,
    pub personel_nrp: Option<String>,
    pub satker_nama: String,
    pub tanggal: NaiveDate,
    pub sesi_key: String,
    pub sumber: String,
    pub status: StatusKehadiran,
    pub jenis: AbsensiJenis,
    pub rencana_at: DateTime<Utc>,
    pub dijalankan_at: Option<DateTime<Utc>>,
    pub hasil: String,
    pub pesan: Option<String>,
    pub data: serde_json::Value,
}

pub async fn list_aktivitas(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<AktivitasQuery>,
) -> AppResult<Json<Vec<AktivitasDto>>> {
    pastikan_superuser(&user)?;
    let limit = query.limit.unwrap_or(100).clamp(1, 300);
    let rows = robot::list_aktivitas(&state.pool, query.tanggal, query.personel_id, limit).await?;
    Ok(Json(
        rows.into_iter()
            .map(|row| AktivitasDto {
                id: row.id,
                personel_id: row.personel_id,
                personel_nama: row.personel_nama,
                personel_nrp: row.personel_nrp,
                satker_nama: row.satker_nama,
                tanggal: row.tanggal,
                sesi_key: row.sesi_key,
                sumber: row.sumber,
                status: row.status,
                jenis: row.jenis,
                rencana_at: row.rencana_at,
                dijalankan_at: row.dijalankan_at,
                hasil: row.hasil,
                pesan: row.pesan,
                data: row.data,
            })
            .collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::{parse_kanal_absensi, status_jadwal_diizinkan};
    use crate::domain::enums::StatusKehadiran;

    #[test]
    fn kanal_absensi_hanya_android_atau_ios() {
        assert_eq!(
            parse_kanal_absensi(" android ").expect("android"),
            "android"
        );
        assert_eq!(parse_kanal_absensi("iOS").expect("ios"), "ios");
        assert!(parse_kanal_absensi("robot").is_err());
        assert!(parse_kanal_absensi("web").is_err());
    }

    #[test]
    fn status_jadwal_robot_termasuk_dinas_luar() {
        for status in [
            StatusKehadiran::Ph,
            StatusKehadiran::Operasi,
            StatusKehadiran::DinasLuar,
            StatusKehadiran::Izin,
            StatusKehadiran::Cuti,
            StatusKehadiran::Sakit,
        ] {
            assert!(status_jadwal_diizinkan(status), "{status:?}");
        }
        for status in [
            StatusKehadiran::DinasKantor,
            StatusKehadiran::Piket,
            StatusKehadiran::Pendidikan,
            StatusKehadiran::LepasDinas,
            StatusKehadiran::LiburNasional,
            StatusKehadiran::TanpaKeterangan,
        ] {
            assert!(!status_jadwal_diizinkan(status), "{status:?}");
        }
    }
}
