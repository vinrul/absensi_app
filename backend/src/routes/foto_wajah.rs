use axum::extract::{Multipart, Path, Query, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::error::{AppError, AppResult};
use crate::repo::face::{self as face_repo, FotoDitolakRow};
use crate::repo::personel_foto::{self, FotoWajahRow};
use crate::repo::{ListResponse, pagination};
use crate::service::{akses, face, storage};
use crate::state::AppState;

pub const MAX_FOTO_WAJAH: i64 = 20;
pub const MAX_FOTO_WAJAH_PER_UNGGAH: usize = 10;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_saya).post(unggah))
        .route("/ditolak", get(list_ditolak))
        .route("/{foto_id}", delete(hapus))
}

#[derive(Debug, Serialize)]
pub struct FotoWajahDto {
    pub id: Uuid,
    pub foto_url: String,
    pub created_at: DateTime<Utc>,
}

impl From<FotoWajahRow> for FotoWajahDto {
    fn from(row: FotoWajahRow) -> Self {
        Self {
            id: row.id,
            foto_url: format!("/api/v1/files/{}", row.foto_path),
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct FotoDitolakDto {
    pub foto_id: Uuid,
    pub personel_id: Uuid,
    pub nrp: String,
    pub nama: String,
    pub pangkat: String,
    pub jabatan: String,
    pub unit: Option<String>,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub personel_is_active: bool,
    pub foto_url: String,
    pub alasan: Option<String>,
    pub model: String,
    pub jumlah_wajah: i32,
    pub det_score: Option<f64>,
    pub lebar: Option<i32>,
    pub tinggi: Option<i32>,
    pub bbox: Vec<f64>,
    pub pengunggah_nama: Option<String>,
    pub diunggah_at: DateTime<Utc>,
    pub ditolak_at: DateTime<Utc>,
}

impl From<FotoDitolakRow> for FotoDitolakDto {
    fn from(row: FotoDitolakRow) -> Self {
        Self {
            foto_id: row.foto_id,
            personel_id: row.personel_id,
            nrp: row.nrp,
            nama: row.nama,
            pangkat: row.pangkat,
            jabatan: row.jabatan,
            unit: row.unit,
            satker_id: row.satker_id,
            satker_nama: row.satker_nama,
            personel_is_active: row.personel_is_active,
            foto_url: format!("/api/v1/files/{}", row.foto_path),
            alasan: row.alasan,
            model: row.model,
            jumlah_wajah: row.jumlah_wajah,
            det_score: row.det_score,
            lebar: row.lebar,
            tinggi: row.tinggi,
            bbox: row.bbox,
            pengunggah_nama: row.pengunggah_nama,
            diunggah_at: row.diunggah_at,
            ditolak_at: row.ditolak_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct DitolakQuery {
    pub q: Option<String>,
    pub satker_id: Option<Uuid>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

/// Daftar foto wajah milik seorang personel (terbaru lebih dulu).
pub async fn daftar(state: &AppState, personel_id: Uuid) -> AppResult<Vec<FotoWajahDto>> {
    let rows = personel_foto::list(&state.pool, personel_id).await?;
    Ok(rows.into_iter().map(FotoWajahDto::from).collect())
}

/// Simpan unggahan multipart (`foto`/`file`) sebagai foto wajah personel.
///
/// Dipakai bersama oleh endpoint admin `/personel/{id}/foto-wajah` dan
/// self-service `/foto-wajah` agar validasi dan batas jumlah selalu sama.
pub async fn simpan_unggahan(
    state: &AppState,
    personel_id: Uuid,
    pengunggah_id: Uuid,
    mut multipart: Multipart,
) -> AppResult<Vec<FotoWajahDto>> {
    let sudah_ada = personel_foto::count(&state.pool, personel_id).await?;
    let sisa = MAX_FOTO_WAJAH - sudah_ada;
    if sisa <= 0 {
        return Err(AppError::Unprocessable(format!(
            "Maksimal {MAX_FOTO_WAJAH} foto wajah per personel"
        )));
    }
    let batas = (sisa as usize).min(MAX_FOTO_WAJAH_PER_UNGGAH);

    let mut berkas: Vec<(String, Vec<u8>)> = Vec::new();
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::BadRequest("Formulir unggahan tidak valid".into()))?
    {
        let nama = field.name().unwrap_or_default().to_string();
        let bytes = field
            .bytes()
            .await
            .map_err(|_| AppError::BadRequest("Berkas foto gagal dibaca".into()))?
            .to_vec();
        if nama != "foto" && nama != "file" {
            continue;
        }
        if bytes.is_empty() {
            return Err(AppError::BadRequest("Berkas foto kosong".into()));
        }
        if bytes.len() > storage::MAX_FOTO_BYTES {
            return Err(AppError::PayloadTooLarge(
                "Ukuran tiap foto maksimal 5 MB".into(),
            ));
        }
        let Some((ext, _mime)) = storage::deteksi_berkas(&bytes) else {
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
                "Maksimal {batas} foto per unggahan dan {MAX_FOTO_WAJAH} foto per personel"
            )));
        }
        berkas.push((ext.to_string(), bytes));
    }

    if berkas.is_empty() {
        return Err(AppError::BadRequest(
            "Pilih minimal satu foto wajah untuk diunggah".into(),
        ));
    }

    // Saat face match aktif, validasi kualitas dan hitung embedding semua foto
    // lebih dulu agar penolakan tidak meninggalkan berkas/baris setengah jadi.
    let mut hasil_embed: Vec<Option<face::HasilEmbed>> = Vec::with_capacity(berkas.len());
    if state.settings.face_match_policy.aktif() {
        for (_ext, bytes) in &berkas {
            hasil_embed.push(Some(face::embed_referensi(state, bytes).await?));
        }
    }

    let mut tersimpan: Vec<(Uuid, String)> = Vec::new();
    let proses: AppResult<()> = async {
        for (indeks, (ext, bytes)) in berkas.iter().enumerate() {
            let key = format!("foto-wajah/{personel_id}/{}.{ext}", Uuid::now_v7());
            state.storage.save(&key, bytes).await?;
            let row =
                match personel_foto::create(&state.pool, personel_id, &key, pengunggah_id).await {
                    Ok(row) => row,
                    Err(err) => {
                        state.storage.remove(&key).await.ok();
                        return Err(err);
                    }
                };
            tersimpan.push((row.id, key));
            if let Some(hasil) = hasil_embed.get(indeks).and_then(|item| item.as_ref()) {
                face::simpan_referensi(&state.pool, personel_id, row.id, hasil).await?;
            }
        }
        Ok(())
    }
    .await;
    if let Err(err) = proses {
        for (foto_id, key) in &tersimpan {
            personel_foto::delete(&state.pool, *foto_id).await.ok();
            state.storage.remove(key).await.ok();
        }
        return Err(err);
    }

    daftar(state, personel_id).await
}

/// Hapus satu foto wajah milik personel (baris database + berkas penyimpanan).
pub async fn hapus_satu(state: &AppState, personel_id: Uuid, foto_id: Uuid) -> AppResult<()> {
    let foto = personel_foto::find(&state.pool, foto_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Foto wajah tidak ditemukan".into()))?;
    if foto.personel_id != personel_id {
        return Err(AppError::NotFound("Foto wajah tidak ditemukan".into()));
    }
    personel_foto::delete(&state.pool, foto_id).await?;
    state.storage.remove(&foto.foto_path).await.ok();
    Ok(())
}

pub async fn list_saya(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<Vec<FotoWajahDto>>> {
    Ok(Json(daftar(&state, user.id()).await?))
}

/// Daftar foto wajah yang ditolak face match (khusus admin dalam cakupan satker).
pub async fn list_ditolak(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<DitolakQuery>,
) -> AppResult<Json<ListResponse<FotoDitolakDto>>> {
    if !user.is_admin_any() {
        return Err(AppError::Forbidden(
            "Hanya admin yang dapat melihat foto wajah ditolak".into(),
        ));
    }
    let (page, per_page, offset) = pagination(query.page, query.per_page);
    let base = crate::routes::personel::scope_for(&state, &user).await?;
    let scope = akses::scope_filter(
        &state.pool,
        base,
        query.satker_id,
        "Anda tidak berhak melihat satker tersebut",
    )
    .await?;
    let q = query
        .q
        .as_deref()
        .map(str::trim)
        .filter(|teks| !teks.is_empty());
    let (rows, total) = face_repo::list_foto_ditolak(
        &state.pool,
        &state.settings.face_model,
        &scope,
        q,
        per_page,
        offset,
    )
    .await?;
    let data = rows.into_iter().map(FotoDitolakDto::from).collect();
    Ok(Json(ListResponse::new(data, page, per_page, total)))
}

/// Unggah foto wajah milik sendiri untuk kebutuhan face match.
pub async fn unggah(
    State(state): State<AppState>,
    user: AuthUser,
    multipart: Multipart,
) -> AppResult<Json<Vec<FotoWajahDto>>> {
    let pengunggah = user.id();
    Ok(Json(
        simpan_unggahan(&state, pengunggah, pengunggah, multipart).await?,
    ))
}

pub async fn hapus(
    State(state): State<AppState>,
    user: AuthUser,
    Path(foto_id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    hapus_satu(&state, user.id(), foto_id).await?;
    Ok(Json(serde_json::json!({ "message": "Foto wajah dihapus" })))
}
