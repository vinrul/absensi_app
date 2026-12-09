use axum::Json;
use axum::Router;
use axum::extract::{Query, State};
use axum::routing::{get, post};
use chrono::{DateTime, Duration, NaiveTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::domain::enums::{AppRole, TitikDinasJenis};
use crate::error::{AppError, AppResult};
use crate::repo::absensi;
use crate::repo::lokasi::{self, LokasiBaru, LokasiTerakhirRow};
use crate::repo::personel;
use crate::repo::ph;
use crate::service::geofence;
use crate::service::waktu;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(simpan))
        .route("/terakhir", get(terakhir))
}

#[derive(Debug, Deserialize)]
pub struct LokasiRequest {
    pub latitude: f64,
    pub longitude: f64,
    pub akurasi_m: Option<f64>,
    pub captured_at: Option<DateTime<Utc>>,
    pub is_mock_suspect: Option<bool>,
}

/// Titik lokasi dari aplikasi Android.
///
/// Tracking berkala biasa dibatasi satu titik per jam. Saat personel strong
/// point, aplikasi mengirim titik tiap ±30 detik agar dashboard dapat memantau
/// posisi dan status radius secara realtime.
pub async fn simpan(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<LokasiRequest>,
) -> AppResult<Json<serde_json::Value>> {
    let personel = personel::active_personel(&state.pool, user.id()).await?;
    if personel.jenis_akun.is_admin() {
        return Err(AppError::Forbidden(
            "Tracking lokasi hanya untuk akun personel".into(),
        ));
    }

    if !(-90.0..=90.0).contains(&req.latitude) || !(-180.0..=180.0).contains(&req.longitude) {
        return Err(AppError::Unprocessable(
            "Koordinat lokasi tidak valid".into(),
        ));
    }

    let sekarang = waktu::sekarang_utc();
    // Waktu perangkat dipakai bila masih wajar; selain itu memakai jam server.
    let captured_at = req
        .captured_at
        .filter(|waktu| {
            *waktu <= sekarang + Duration::minutes(5) && *waktu >= sekarang - Duration::hours(24)
        })
        .unwrap_or(sekarang);

    let lokal = waktu::ke_wita(sekarang);
    let hari_ini = lokal.date_naive();
    let sesi_ph = ph::sesi_ph_aktif(&state.pool, personel.id, hari_ini).await?;

    // Tracking kantor hanya aktif sampai pukul 17:00 WITA. Sesi strong point
    // sore dapat berjalan lebih lama, jadi batasnya memakai jam selesai sesi.
    if sesi_ph.is_none() && lokal.time() >= NaiveTime::from_hms_opt(17, 0, 0).expect("jam valid") {
        return Err(AppError::Unprocessable(
            "Tracking lokasi hanya aktif sampai pukul 17:00 WITA".into(),
        ));
    }
    if let Some(sesi) = &sesi_ph {
        let batas = sesi.jam_selesai + Duration::minutes(30);
        // Bila batas melewati tengah malam, +30 menit membungkus ke jam kecil;
        // dalam kasus itu biarkan sesi berjalan sampai pergantian hari.
        if batas >= sesi.jam_selesai && lokal.time() > batas {
            return Err(AppError::Unprocessable(
                "Sesi strong point sudah berakhir; pemantauan lokasi dihentikan".into(),
            ));
        }
    }

    let batas_cari = hari_ini - Duration::days(2);
    let absensi_terbuka = absensi::catatan_terbuka(&state.pool, personel.id, batas_cari).await?;
    if absensi_terbuka.is_none() && sesi_ph.is_none() {
        return Err(AppError::Unprocessable(
            "Tracking lokasi hanya aktif setelah Anda check-in dan berhenti pukul 17:00 WITA"
                .into(),
        ));
    }

    // Cegah duplikasi. Saat strong point, jeda dipersingkat agar posisi realtime
    // tetap masuk; di luar strong point tetap satu titik per lima menit.
    let baru_saja: i64 = if sesi_ph.is_some() {
        sqlx::query_scalar(
            "SELECT count(*) FROM lokasi_personel
              WHERE personel_id = $1 AND diterima_at > now() - interval '20 seconds'",
        )
        .bind(personel.id)
        .fetch_one(&state.pool)
        .await?
    } else {
        sqlx::query_scalar(
            "SELECT count(*) FROM lokasi_personel
              WHERE personel_id = $1 AND diterima_at > now() - interval '5 minutes'",
        )
        .bind(personel.id)
        .fetch_one(&state.pool)
        .await?
    };
    if baru_saja > 0 {
        return Ok(Json(json!({ "message": "Lokasi terbaru sudah tercatat" })));
    }

    let akurasi = req
        .akurasi_m
        .filter(|nilai| nilai.is_finite() && *nilai >= 0.0);

    lokasi::insert(
        &state.pool,
        &LokasiBaru {
            id: Uuid::now_v7(),
            personel_id: personel.id,
            satker_id: personel.satker_id,
            captured_at,
            latitude: req.latitude,
            longitude: req.longitude,
            akurasi_m: akurasi,
            is_mock_suspect: req.is_mock_suspect.unwrap_or(false),
        },
    )
    .await?;

    let mut payload = json!({ "message": "Lokasi tersimpan" });
    if let Some(sesi) = &sesi_ph {
        let hasil = geofence::evaluasi(
            &[geofence::Titik {
                id: sesi.strong_point_id,
                nama: sesi.strong_point_nama.clone(),
                latitude: sesi.latitude,
                longitude: sesi.longitude,
                radius_m: sesi.radius_m,
                jenis: TitikDinasJenis::Kantor,
            }],
            req.latitude,
            req.longitude,
            akurasi.unwrap_or(0.0),
        );
        payload["strong_point"] = json!({
            "jadwal_ph_id": sesi.jadwal_ph_id,
            "strong_point_id": sesi.strong_point_id,
            "strong_point_nama": sesi.strong_point_nama,
            "radius_m": sesi.radius_m,
            "jarak_m": hasil.jarak_m,
            "dalam_radius": hasil.dalam_radius,
        });
    }

    Ok(Json(payload))
}

#[derive(Debug, Deserialize)]
pub struct FilterTerakhir {
    pub satker_id: Option<Uuid>,
    pub personel_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct LokasiTerakhirDto {
    pub personel_id: Uuid,
    pub nama: String,
    pub nrp: String,
    pub pangkat: String,
    pub unit: Option<String>,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub akurasi_m: Option<f64>,
    pub captured_at: Option<DateTime<Utc>>,
    pub diterima_at: Option<DateTime<Utc>>,
    pub is_mock_suspect: bool,
    /// Sesi strong point yang sedang terbuka (bila ada).
    pub jadwal_ph_id: Option<Uuid>,
    pub strong_point_id: Option<Uuid>,
    pub strong_point_nama: Option<String>,
    pub sesi: Option<String>,
    pub strong_point_latitude: Option<f64>,
    pub strong_point_longitude: Option<f64>,
    pub radius_m: Option<i32>,
    pub jarak_m: Option<f64>,
    pub dalam_radius: Option<bool>,
}

impl From<LokasiTerakhirRow> for LokasiTerakhirDto {
    fn from(row: LokasiTerakhirRow) -> Self {
        let (jarak_m, dalam_radius) = match (
            row.latitude,
            row.longitude,
            row.strong_point_latitude,
            row.strong_point_longitude,
            row.radius_m,
        ) {
            (Some(lat), Some(lng), Some(titik_lat), Some(titik_lng), Some(radius)) => {
                let jarak = geofence::haversine_m(lat, lng, titik_lat, titik_lng);
                let toleransi = row.akurasi_m.unwrap_or(0.0).clamp(0.0, 100.0);
                (
                    Some((jarak * 100.0).round() / 100.0),
                    Some((jarak - toleransi) <= f64::from(radius)),
                )
            }
            _ => (None, None),
        };

        Self {
            personel_id: row.personel_id,
            nama: row.nama,
            nrp: row.nrp,
            pangkat: row.pangkat,
            unit: row.unit,
            satker_id: row.satker_id,
            satker_nama: row.satker_nama,
            latitude: row.latitude,
            longitude: row.longitude,
            akurasi_m: row.akurasi_m,
            captured_at: row.captured_at,
            diterima_at: row.diterima_at,
            is_mock_suspect: row.is_mock_suspect,
            jadwal_ph_id: row.jadwal_ph_id,
            strong_point_id: row.strong_point_id,
            strong_point_nama: row.strong_point_nama,
            sesi: row.sesi,
            strong_point_latitude: row.strong_point_latitude,
            strong_point_longitude: row.strong_point_longitude,
            radius_m: row.radius_m,
            jarak_m,
            dalam_radius,
        }
    }
}

/// Lokasi terakhir anggota untuk halaman Tracking di dashboard.
pub async fn terakhir(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<FilterTerakhir>,
) -> AppResult<Json<Vec<LokasiTerakhirDto>>> {
    if !(user.is_admin_global()
        || user.role_scopes().iter().any(|r| {
            matches!(r.role, AppRole::AdminPolda | AppRole::Atasan) || r.role.pimpinan_any()
        }))
    {
        return Err(AppError::Forbidden(
            "Tracking hanya untuk pimpinan, atasan, admin global, dan admin Polda".into(),
        ));
    }

    let mut scope = crate::routes::personel::scope_for(&state, &user).await?;
    if let Some(satker_id) = query.satker_id {
        if !scope.contains(&satker_id) {
            return Err(AppError::Forbidden(
                "Anda tidak berhak melihat satker tersebut".into(),
            ));
        }
        scope = vec![satker_id];
    }

    let lokal = waktu::ke_wita(waktu::sekarang_utc());
    let rows = lokasi::terakhir(
        &state.pool,
        &scope,
        query.personel_id,
        lokal.date_naive(),
        lokal.time(),
    )
    .await?;
    Ok(Json(rows.into_iter().map(Into::into).collect()))
}
