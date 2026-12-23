use axum::extract::{Multipart, Path, State};
use axum::routing::{delete, get};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::error::{AppError, AppResult};
use crate::repo::personel_foto::{self, FotoWajahRow};
use crate::service::face;
use crate::service::storage;
use crate::state::AppState;

pub const MAX_FOTO_WAJAH: i64 = 20;
pub const MAX_FOTO_WAJAH_PER_UNGGAH: usize = 10;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_saya).post(unggah))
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
