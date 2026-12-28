//! Klien sidecar embedding wajah (InsightFace/SCRFD/ArcFace) dan aturan face match.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde::Deserialize;
use uuid::Uuid;

use crate::config::{FaceMatchPolicy, Settings};
use crate::error::{AppError, AppResult};
use crate::repo::face::{self, EmbeddingBaru, EmbeddingReferensiRow};
use crate::state::AppState;

#[derive(Debug, Clone, Deserialize)]
pub struct HasilEmbed {
    #[serde(default)]
    pub model: String,
    pub jumlah_wajah: i32,
    pub det_score: f64,
    #[serde(default)]
    pub bbox: Vec<f64>,
    #[serde(default)]
    pub lebar: Option<i32>,
    #[serde(default)]
    pub tinggi: Option<i32>,
    #[serde(default)]
    pub embedding: Vec<f64>,
}

#[derive(Debug)]
pub enum FaceError {
    /// Sidecar menolak gambar (422): tidak ada wajah, base64/gambar tidak valid.
    TidakValid(String),
    /// Sidecar mati / error jaringan / respons rusak.
    TidakTersedia(String),
}

#[derive(Clone)]
pub struct FaceClient {
    http: reqwest::Client,
    url: String,
    model_bawaan: String,
}

impl FaceClient {
    pub fn dari_settings(settings: &Settings) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .unwrap_or_else(|err| {
                tracing::warn!(error = %err, "gagal membangun klien HTTP face service; memakai bawaan");
                reqwest::Client::new()
            });
        Self {
            http,
            url: settings.face_service_url.clone(),
            model_bawaan: settings.face_model.clone(),
        }
    }

    pub async fn embed_bytes(&self, bytes: &[u8]) -> Result<HasilEmbed, FaceError> {
        let url = format!("{}/embed", self.url);
        let data = BASE64.encode(bytes);
        let respons = self
            .http
            .post(&url)
            .json(&serde_json::json!({ "image_base64": data }))
            .send()
            .await
            .map_err(|err| {
                FaceError::TidakTersedia(format!("tidak dapat menghubungi face service: {err}"))
            })?;

        let status = respons.status();
        let teks = respons.text().await.unwrap_or_default();
        if status == reqwest::StatusCode::UNPROCESSABLE_ENTITY {
            return Err(FaceError::TidakValid(detail_error(&teks)));
        }
        if !status.is_success() {
            return Err(FaceError::TidakTersedia(format!(
                "face service HTTP {}: {}",
                status.as_u16(),
                teks.chars().take(300).collect::<String>()
            )));
        }
        let mut hasil: HasilEmbed = serde_json::from_str(&teks).map_err(|err| {
            FaceError::TidakTersedia(format!("respons face service tidak valid: {err}"))
        })?;
        if hasil.embedding.is_empty() {
            return Err(FaceError::TidakValid("embedding wajah kosong".into()));
        }
        if hasil.model.trim().is_empty() {
            hasil.model = self.model_bawaan.clone();
        }
        Ok(hasil)
    }
}

fn detail_error(teks: &str) -> String {
    serde_json::from_str::<serde_json::Value>(teks)
        .ok()
        .and_then(|nilai| {
            nilai
                .get("detail")
                .and_then(|v| v.as_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| {
            let ringkas: String = teks.chars().take(300).collect();
            if ringkas.is_empty() {
                "wajah tidak terdeteksi".into()
            } else {
                ringkas
            }
        })
}

/// Validasi kualitas foto referensi: tepat satu wajah, skor deteksi cukup, wajah tidak terlalu kecil.
pub fn periksa_kualitas_referensi(settings: &Settings, hasil: &HasilEmbed) -> Result<(), String> {
    if hasil.jumlah_wajah != 1 {
        return Err(format!(
            "foto harus berisi tepat satu wajah (terdeteksi {} wajah)",
            hasil.jumlah_wajah
        ));
    }
    if hasil.det_score < settings.face_min_det_score {
        return Err(format!(
            "kualitas wajah rendah (skor deteksi {:.2}, minimal {:.2})",
            hasil.det_score, settings.face_min_det_score
        ));
    }
    if settings.face_min_face_px > 0 {
        let [x1, y1, x2, y2] = match hasil.bbox.as_slice() {
            [x1, y1, x2, y2, ..] => [*x1, *y1, *x2, *y2],
            _ => return Err("posisi wajah tidak terbaca".into()),
        };
        let lebar = (x2 - x1).abs();
        let tinggi = (y2 - y1).abs();
        let sisi = lebar.min(tinggi);
        if sisi < f64::from(settings.face_min_face_px) {
            return Err(format!(
                "wajah terlalu kecil ({sisi:.0} px, minimal {} px)",
                settings.face_min_face_px
            ));
        }
    }
    Ok(())
}

/// Panggil sidecar untuk foto referensi dan validasi kualitasnya.
pub async fn embed_referensi(state: &AppState, bytes: &[u8]) -> AppResult<HasilEmbed> {
    match state.face.embed_bytes(bytes).await {
        Ok(hasil) => {
            periksa_kualitas_referensi(&state.settings, &hasil).map_err(|alasan| {
                AppError::Unprocessable(format!("Foto wajah tidak valid: {alasan}"))
            })?;
            Ok(hasil)
        }
        Err(FaceError::TidakValid(alasan)) => Err(AppError::Unprocessable(format!(
            "Foto wajah tidak valid: {alasan}"
        ))),
        Err(FaceError::TidakTersedia(alasan)) => {
            tracing::error!(error = %alasan, "face service tidak tersedia saat unggah foto wajah");
            Err(AppError::ServiceUnavailable(
                "Layanan pencocokan wajah sedang tidak tersedia. Coba lagi beberapa saat.".into(),
            ))
        }
    }
}

/// Simpan embedding foto referensi yang sudah lolos validasi dengan status `siap`.
pub async fn simpan_referensi(
    pool: &sqlx::PgPool,
    personel_id: Uuid,
    foto_id: Uuid,
    hasil: &HasilEmbed,
) -> AppResult<()> {
    simpan_embedding(pool, personel_id, foto_id, hasil, "siap", None).await
}

pub async fn simpan_embedding(
    pool: &sqlx::PgPool,
    personel_id: Uuid,
    foto_id: Uuid,
    hasil: &HasilEmbed,
    status: &str,
    alasan: Option<&str>,
) -> AppResult<()> {
    let embedding = if status == "siap" {
        hasil.embedding.as_slice()
    } else {
        &[]
    };
    face::simpan_embedding(
        pool,
        &EmbeddingBaru {
            foto_id,
            personel_id,
            model: &hasil.model,
            embedding,
            jumlah_wajah: hasil.jumlah_wajah,
            det_score: hasil.det_score,
            bbox: &hasil.bbox,
            lebar: hasil.lebar,
            tinggi: hasil.tinggi,
            status,
            alasan,
        },
    )
    .await
}

#[derive(Debug, Clone, Default)]
pub struct HasilFaceMatch {
    pub skor: Option<f64>,
    pub lulus: Option<bool>,
    pub model: Option<String>,
    pub foto_id: Option<Uuid>,
    pub perlu_verifikasi: bool,
}

/// Bandingkan selfie dengan embedding referensi personel sesuai kebijakan server.
pub async fn verifikasi_selfie(
    state: &AppState,
    personel_id: Uuid,
    bytes: &[u8],
) -> AppResult<HasilFaceMatch> {
    let policy = state.settings.face_match_policy;
    if !policy.aktif() {
        return Ok(HasilFaceMatch::default());
    }

    let hasil = match state.face.embed_bytes(bytes).await {
        Ok(hasil) => hasil,
        Err(FaceError::TidakValid(alasan)) => {
            if policy == FaceMatchPolicy::Reject {
                return Err(AppError::Unprocessable(format!(
                    "Verifikasi wajah gagal: {alasan}. Ulangi pengambilan selfie dengan wajah yang jelas."
                )));
            }
            return Ok(HasilFaceMatch {
                lulus: Some(false),
                perlu_verifikasi: true,
                ..Default::default()
            });
        }
        Err(FaceError::TidakTersedia(alasan)) => {
            tracing::warn!(error = %alasan, "face service tidak tersedia saat verifikasi selfie");
            if policy == FaceMatchPolicy::Reject {
                return Err(AppError::ServiceUnavailable(
                    "Layanan verifikasi wajah sedang tidak tersedia. Coba lagi beberapa saat."
                        .into(),
                ));
            }
            return Ok(HasilFaceMatch {
                perlu_verifikasi: true,
                ..Default::default()
            });
        }
    };

    let referensi: Vec<EmbeddingReferensiRow> =
        face::embedding_siap(&state.pool, personel_id, &hasil.model).await?;
    if referensi.is_empty() {
        if policy == FaceMatchPolicy::Reject {
            return Err(AppError::Unprocessable(
                "Data foto wajah referensi belum tersedia. Hubungi admin satker untuk mengunggah foto wajah.".into(),
            ));
        }
        return Ok(HasilFaceMatch {
            model: Some(hasil.model),
            perlu_verifikasi: true,
            ..Default::default()
        });
    }

    let mut skor = f64::NEG_INFINITY;
    let mut foto_terbaik = None;
    for row in &referensi {
        if let Some(nilai) = cosine(&hasil.embedding, &row.embedding)
            && nilai > skor
        {
            skor = nilai;
            foto_terbaik = Some(row.foto_id);
        }
    }
    if !skor.is_finite() {
        if policy == FaceMatchPolicy::Reject {
            return Err(AppError::Unprocessable(
                "Embedding wajah referensi tidak valid. Hubungi admin satker.".into(),
            ));
        }
        return Ok(HasilFaceMatch {
            model: Some(hasil.model),
            perlu_verifikasi: true,
            ..Default::default()
        });
    }

    let lulus = skor >= state.settings.face_match_threshold;
    if !lulus && policy == FaceMatchPolicy::Reject {
        return Err(AppError::Unprocessable(format!(
            "Wajah tidak cocok dengan foto referensi (skor {:.2}). Pastikan pencahayaan baik dan wajah terlihat jelas.",
            skor
        )));
    }
    let kualitas_rendah = hasil.det_score < state.settings.face_min_det_score;
    Ok(HasilFaceMatch {
        skor: Some(skor),
        lulus: Some(lulus),
        model: Some(hasil.model),
        foto_id: foto_terbaik,
        perlu_verifikasi: !lulus || kualitas_rendah,
    })
}

pub fn cosine(a: &[f64], b: &[f64]) -> Option<f64> {
    if a.len() != b.len() || a.is_empty() {
        return None;
    }
    let mut dot = 0.0;
    let mut na = 0.0;
    let mut nb = 0.0;
    for (x, y) in a.iter().zip(b) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    if na <= 0.0 || nb <= 0.0 {
        return None;
    }
    Some(dot / (na.sqrt() * nb.sqrt()))
}

#[cfg(test)]
mod tests {
    use super::{HasilEmbed, cosine, periksa_kualitas_referensi};
    use crate::config::Settings;
    use std::path::PathBuf;

    fn settings_uji() -> Settings {
        Settings {
            database_url: String::new(),
            host: String::new(),
            port: 0,
            jwt_secret: String::new(),
            access_token_ttl_minutes: 15,
            refresh_token_ttl_days: 30,
            upload_dir: PathBuf::new(),
            run_migrations: false,
            cors_origins: Vec::new(),
            cookie_secure: false,
            allow_fake_time: false,
            mock_location_policy: crate::config::MockLocationPolicy::Flag,
            rate_limit_enabled: false,
            absensi_require_liveness: false,
            strong_point_require_liveness: false,
            push_enabled: false,
            push_dry_run: false,
            push_interval_detik: 300,
            fcm_project_id: None,
            fcm_service_account_path: None,
            face_match_policy: crate::config::FaceMatchPolicy::Flag,
            face_service_url: String::new(),
            face_model: "buffalo_sc".into(),
            face_match_threshold: 0.45,
            face_min_det_score: 0.5,
            face_min_face_px: 80,
            web_personel_allowlist_enabled: false,
            version_gate_enabled: false,
            robot_enabled: true,
            robot_interval_detik: 30,
        }
    }

    fn hasil_uji() -> HasilEmbed {
        HasilEmbed {
            model: "buffalo_sc".into(),
            jumlah_wajah: 1,
            det_score: 0.8,
            bbox: vec![10.0, 20.0, 150.0, 180.0],
            lebar: Some(640),
            tinggi: Some(640),
            embedding: vec![0.6, 0.8],
        }
    }

    #[test]
    fn cosine_identik_dan_berlawanan() {
        let a = [1.0, 0.0];
        let b = [0.0, 1.0];
        assert!((cosine(&a, &a).unwrap_or(0.0) - 1.0).abs() < 1e-9);
        assert!(cosine(&a, &b).unwrap_or(1.0).abs() < 1e-9);
        assert!(cosine(&a, &[1.0]).is_none());
    }

    #[test]
    fn kualitas_referensi_menolak_wajah_banyak_atau_kecil() {
        let settings = settings_uji();
        let valid = hasil_uji();
        assert!(periksa_kualitas_referensi(&settings, &valid).is_ok());

        let mut banyak = valid.clone();
        banyak.jumlah_wajah = 2;
        assert!(periksa_kualitas_referensi(&settings, &banyak).is_err());

        let mut kecil = valid.clone();
        kecil.bbox = vec![0.0, 0.0, 40.0, 40.0];
        assert!(periksa_kualitas_referensi(&settings, &kecil).is_err());

        let mut rendah = valid.clone();
        rendah.det_score = 0.2;
        assert!(periksa_kualitas_referensi(&settings, &rendah).is_err());
    }
}
