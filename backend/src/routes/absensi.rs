use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use axum::routing::{get, post};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveTime, Timelike, Utc, Weekday};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::domain::enums::{AbsensiJenis, KanalLogin, PiketJenis, StatusKehadiran};
use crate::error::{AppError, AppResult};
use crate::repo::absensi::{
    self, AbsensiHarianRow, AbsensiRow, ListFilter, ListHarianFilter, NewAbsensi,
};
use crate::repo::libur;
use crate::repo::pengaturan;
use crate::repo::personel;
use crate::repo::ph;
use crate::repo::satker;
use crate::repo::titik_dinas;
use crate::repo::{ListResponse, pagination};
use crate::service::akses;
use crate::service::face;
use crate::service::geofence;
use crate::service::storage;
use crate::service::waktu::{self, ke_wita};
use crate::service::{laporan, pdf};
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_absensi).post(create_absensi))
        .route("/saya", get(list_saya))
        .route("/hari-ini", get(hari_ini))
        .route("/konteks", get(konteks_absensi))
        .route("/harian", get(list_harian))
        .route("/matriks", get(matriks_absensi))
        .route("/matriks/ekspor", get(ekspor_matriks_pdf))
        .route("/rekap", get(rekap_absensi))
        .route("/rekap/ekspor", get(ekspor_rekap_pdf))
        .route("/foto", get(list_foto))
        .route("/verifikasi/ekspor", get(ekspor_verifikasi_pdf))
        .route("/detail/ekspor", get(ekspor_detail_pdf))
        .route("/titik-terdekat", get(titik_terdekat))
        .route("/{id}/verifikasi", post(verifikasi_absensi))
}

// ---------------------------------------------------------------------- DTO

#[derive(Debug, Serialize)]
pub struct AbsensiDto {
    pub id: Uuid,
    pub client_uuid: Uuid,
    pub personel_id: Uuid,
    pub tanggal: NaiveDate,
    pub jenis: AbsensiJenis,
    pub status_kehadiran: StatusKehadiran,
    pub piket_jenis: Option<PiketJenis>,
    pub via_apel: bool,
    pub titik_apel_id: Option<Uuid>,
    pub jam: String,
    pub captured_at: DateTime<Utc>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub akurasi_m: Option<f64>,
    pub jarak_m: Option<f64>,
    pub dalam_radius: bool,
    pub tugas_luar: bool,
    /// Baris lanjutan setelah check-out strong point pagi.
    pub lanjut_dari_ph: bool,
    pub is_offline: bool,
    pub is_mock_suspect: bool,
    pub perlu_verifikasi: bool,
    pub liveness_passed: Option<bool>,
    pub liveness_challenge: Option<String>,
    pub liveness_skor: Option<f64>,
    pub verified_at: Option<DateTime<Utc>>,
    pub catatan_verifikator: Option<String>,
    pub foto_url: Option<String>,
    /// Kanal klien saat absensi dicatat (web/android/personel_web/ios).
    pub kanal: Option<String>,
    /// Hasil face match selfie terhadap foto referensi personel.
    pub face_match_skor: Option<f64>,
    pub face_match_lulus: Option<bool>,
    pub face_match_model: Option<String>,
    pub face_match_foto_id: Option<Uuid>,
}

impl From<AbsensiRow> for AbsensiDto {
    fn from(row: AbsensiRow) -> Self {
        Self {
            id: row.id,
            client_uuid: row.client_uuid,
            personel_id: row.personel_id,
            tanggal: row.tanggal,
            jenis: row.jenis,
            status_kehadiran: row.status_kehadiran,
            piket_jenis: row.piket_jenis,
            via_apel: row.titik_apel_id.is_some(),
            titik_apel_id: row.titik_apel_id,
            jam: row.jam.format("%H:%M").to_string(),
            captured_at: row.captured_at,
            latitude: row.latitude,
            longitude: row.longitude,
            akurasi_m: row.akurasi_m,
            jarak_m: row.jarak_m,
            dalam_radius: row.dalam_radius,
            tugas_luar: row.tugas_luar,
            lanjut_dari_ph: row.lanjut_dari_ph,
            is_offline: row.is_offline,
            is_mock_suspect: row.is_mock_suspect,
            perlu_verifikasi: row.perlu_verifikasi,
            liveness_passed: row.liveness_passed,
            liveness_challenge: row.liveness_challenge,
            liveness_skor: row.liveness_skor,
            verified_at: row.verified_at,
            catatan_verifikator: row.catatan_verifikator,
            foto_url: row.foto_path.map(|key| format!("/api/v1/files/{key}")),
            kanal: row.kanal,
            face_match_skor: row.face_match_skor,
            face_match_lulus: row.face_match_lulus,
            face_match_model: row.face_match_model,
            face_match_foto_id: row.face_match_foto_id,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct GeofenceInfo {
    pub titik_id: Option<Uuid>,
    pub titik_nama: Option<String>,
    pub jarak_m: Option<f64>,
    pub radius_m: Option<i32>,
    pub dalam_radius: bool,
}

#[derive(Debug, Serialize)]
pub struct AbsensiResponse {
    pub data: AbsensiDto,
    pub geofence: GeofenceInfo,
    pub server_time: DateTime<Utc>,
    /// `checkin` atau `checkout` — ditentukan server, bukan klien.
    pub aksi: String,
}

#[derive(Debug, Serialize)]
pub struct KonteksAbsensiDto {
    pub tanggal: NaiveDate,
    pub jam: String,
    /// `checkin`, `checkout`, atau `selesai`.
    pub aksi: String,
    pub jenis: Option<AbsensiJenis>,
    pub status_terkunci: Option<StatusKehadiran>,
    /// Sub-jenis piket terkunci saat check-out (8/12/24 jam); `bebas` tidak checkout.
    pub piket_jenis_terkunci: Option<PiketJenis>,
    /// Personel ditandai admin sedang pendidikan sehingga status `pendidikan` tersedia.
    pub boleh_pendidikan: bool,
    /// Masih ada check-in Dinas Kantor terbuka sehingga dapat check-out di luar kantor (tugas luar).
    pub bisa_checkout_luar: bool,
    /// Alias lama untuk klien yang belum diperbarui; nilainya sama dengan `bisa_checkout_luar`.
    pub bisa_alih_dinas_luar: bool,
    pub catatan: Option<String>,
    pub buka_kantor: String,
    pub tutup_kantor: String,
    pub ada_jadwal_strong: bool,
    pub ada_jadwal_strong_pagi: bool,
    pub strong_terbuka: bool,
    pub jadwal_strong: Vec<KonteksStrongDto>,
}

#[derive(Debug, Serialize)]
pub struct KonteksStrongDto {
    pub jadwal_ph_id: Uuid,
    pub strong_point_nama: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_m: i32,
    pub jam_mulai: String,
    pub jam_selesai: String,
    pub sesi: Option<String>,
    pub sudah_masuk: bool,
    pub sudah_pulang: bool,
    pub bisa_masuk: bool,
    pub bisa_pulang: bool,
    pub sesuai_penempatan: bool,
    pub titik_penempatan: Vec<TitikPenempatanKonteksDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TitikPenempatanKonteksDto {
    pub id: Uuid,
    pub nama: String,
    pub latitude: f64,
    pub longitude: f64,
    pub radius_m: i32,
}

// ------------------------------------------------------------------- create

#[derive(Debug, Deserialize)]
pub struct AbsensiRequest {
    pub client_uuid: Uuid,
    pub jenis: AbsensiJenis,
    pub status_kehadiran: StatusKehadiran,
    /// Wajib untuk check-in Piket berdurasi (8/12/24 jam); `bebas` = check-in saja.
    /// Klien lama tanpa field ini dianggap Piket 24 jam.
    pub piket_jenis: Option<PiketJenis>,
    pub captured_at: DateTime<Utc>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub akurasi_m: Option<f64>,
    pub is_mock_suspect: Option<bool>,
    pub is_offline: Option<bool>,
    pub device_id: Option<String>,
    pub foto_base64: Option<String>,
    /// Kode QR titik dinas; wajib untuk Dinas Kantor online.
    pub kode_titik: Option<String>,
    /// Kode QR titik apel; hanya untuk check-in Dinas Kantor.
    pub kode_apel: Option<String>,
    /// Check-out Dinas Kantor di luar kantor (tugas luar): tetap satu siklus
    /// Dinas Kantor, boleh di luar radius tanpa QR.
    pub checkout_luar: Option<bool>,
    /// Hasil active liveness di perangkat; `None` = klien lama/tidak tersedia.
    /// `Some(false)` (gagal/fallback) menandai absensi `perlu_verifikasi`.
    pub liveness_passed: Option<bool>,
    /// Nama tantangan liveness, mis. `kedip_tengok` (maks. 40 karakter).
    pub liveness_challenge: Option<String>,
    /// Skor keyakinan liveness 0..1.
    pub liveness_skor: Option<f64>,
}

pub(crate) fn validasi_liveness(challenge: Option<&str>, skor: Option<f64>) -> AppResult<()> {
    if challenge.is_some_and(|nilai| nilai.chars().count() > 40) {
        return Err(AppError::Unprocessable(
            "Nama tantangan liveness maksimal 40 karakter".into(),
        ));
    }
    if let Some(skor) = skor
        && !(0.0..=1.0).contains(&skor)
    {
        return Err(AppError::Unprocessable(
            "Skor liveness harus antara 0 dan 1".into(),
        ));
    }
    Ok(())
}

/// Metadata liveness dianggap terverifikasi hanya bila lulus dan menyertakan
/// nama tantangan. Dipakai mode ketat (`APP__ABSENSI_REQUIRE_LIVENESS` /
/// `APP__STRONG_POINT_REQUIRE_LIVENESS`).
pub(crate) fn liveness_terverifikasi(passed: Option<bool>, challenge: Option<&str>) -> bool {
    passed == Some(true) && challenge.is_some()
}

fn koordinat_valid(lat: Option<f64>, lng: Option<f64>) -> Option<(f64, f64)> {
    match (lat, lng) {
        (Some(lat), Some(lng))
            if (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lng) =>
        {
            Some((lat, lng))
        }
        _ => None,
    }
}

fn geser_menit_absensi(jam: NaiveTime, menit: i64) -> NaiveTime {
    let detik = (jam.num_seconds_from_midnight() as i64 + menit * 60).clamp(0, 86_399) as u32;
    NaiveTime::from_num_seconds_from_midnight_opt(detik, 0).unwrap_or(jam)
}

fn batas_checkout_piket(piket: Option<PiketJenis>) -> Option<i64> {
    match piket.unwrap_or(PiketJenis::DuaPuluhEmpatJam) {
        PiketJenis::Bebas => None,
        lain => lain.menit_batas_checkout(),
    }
}

/// Apakah catatan check-in masih dianggap terbuka sehingga permintaan
/// berikutnya menjadi check-out. Piket berdurasi memakai batas durasi + 1 jam;
/// Piket Bebas tidak pernah terbuka karena cukup check-in.
fn catatan_masih_terbuka(
    row: &absensi::AbsensiTerbukaRow,
    acuan: DateTime<Utc>,
    tanggal: NaiveDate,
) -> bool {
    let selisih = acuan.signed_duration_since(row.captured_at);
    match row.status_kehadiran {
        StatusKehadiran::Piket => match batas_checkout_piket(row.piket_jenis) {
            Some(menit) => selisih >= Duration::zero() && selisih <= Duration::minutes(menit),
            None => false,
        },
        StatusKehadiran::Operasi => {
            selisih >= Duration::zero()
                && (row.tanggal == tanggal
                    || (row.tanggal == tanggal - Duration::days(1)
                        && selisih <= Duration::hours(25)))
        }
        StatusKehadiran::DinasKantor | StatusKehadiran::DinasLuar => row.tanggal == tanggal,
        _ => false,
    }
}

fn label_status_lengkap(status: StatusKehadiran, piket: Option<PiketJenis>) -> String {
    if status == StatusKehadiran::Piket {
        piket
            .unwrap_or(PiketJenis::DuaPuluhEmpatJam)
            .label()
            .to_string()
    } else {
        label_status_kehadiran(status).to_string()
    }
}

/// Jadwal PH pagi memblokir Dinas Kantor/Apel. Jika `sesi` kosong, pakai jam
/// mulai sebagai penentu (sebelum 12.00 dianggap pagi).
fn punya_ph_pagi(jadwal: &[crate::repo::ph::JadwalPhSayaRow]) -> bool {
    jadwal.iter().any(|item| {
        item.sesi.as_deref() == Some("pagi")
            || (item.sesi.is_none()
                && item.jam_mulai < NaiveTime::from_hms_opt(12, 0, 0).expect("jam valid"))
    })
}

pub async fn create_absensi(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<AbsensiRequest>,
) -> AppResult<Json<AbsensiResponse>> {
    let personel = personel::active_personel(&state.pool, user.id()).await?;
    let satker = satker::find(&state.pool, personel.satker_id)
        .await?
        .ok_or_else(|| AppError::Unprocessable("Satker personel tidak ditemukan".into()))?;

    // Idempotensi: antrean offline boleh mencoba ulang berkali-kali.
    if let Some(existing) = absensi::find_by_client_uuid(&state.pool, req.client_uuid).await? {
        let geofence = GeofenceInfo {
            titik_id: None,
            titik_nama: None,
            jarak_m: existing.jarak_m,
            radius_m: None,
            dalam_radius: existing.dalam_radius,
        };
        return Ok(Json(AbsensiResponse {
            data: existing.into(),
            geofence,
            server_time: waktu::sekarang_utc(),
            aksi: "ulang".into(),
        }));
    }

    // Saat jam palsu aktif (development), tanggal/jam absensi mengikuti jam palsu
    // agar skenario uji tidak bergantung pada jam perangkat.
    let acuan = waktu::override_aktif().unwrap_or(req.captured_at);
    let lokal = ke_wita(acuan);
    let tanggal = lokal.date_naive();
    let jam = lokal.time();
    let hari_ini = waktu::hari_ini_wita();

    if tanggal > hari_ini + Duration::days(1) {
        return Err(AppError::Unprocessable(
            "Tanggal absensi tidak boleh di masa depan".into(),
        ));
    }
    if tanggal < hari_ini - Duration::days(7) {
        return Err(AppError::Unprocessable(
            "Absensi hanya dapat dikirim maksimal 7 hari ke belakang".into(),
        ));
    }

    let id = Uuid::now_v7();
    let batas_cari = hari_ini - Duration::days(2);
    let terbuka = absensi::catatan_terbuka(&state.pool, personel.id, batas_cari).await?;
    let open = terbuka.filter(|row| catatan_masih_terbuka(row, acuan, tanggal));
    // Check-out Dinas Kantor di luar kantor (tugas luar) tetap satu siklus DK.
    // Klien lama yang mengirim status dinas_luar saat DK masih terbuka
    // diperlakukan sebagai check-out luar agar tidak membuat sesi DL baru.
    let open_dk = open
        .as_ref()
        .is_some_and(|row| row.status_kehadiran == StatusKehadiran::DinasKantor);
    let checkout_luar = req.checkout_luar.unwrap_or(false)
        || (open_dk && req.status_kehadiran == StatusKehadiran::DinasLuar);
    if checkout_luar && !(open.is_some() && open_dk) {
        return Err(AppError::Unprocessable(
            "Check-out di luar kantor hanya untuk check-out Dinas Kantor.".into(),
        ));
    }
    let is_checkout = open.is_some();
    let status = open
        .as_ref()
        .map(|row| row.status_kehadiran)
        .unwrap_or(req.status_kehadiran);
    let piket_jenis = if is_checkout {
        open.as_ref().and_then(|row| {
            if row.status_kehadiran == StatusKehadiran::Piket {
                Some(row.piket_jenis.unwrap_or(PiketJenis::DuaPuluhEmpatJam))
            } else {
                None
            }
        })
    } else if status == StatusKehadiran::Piket {
        Some(req.piket_jenis.unwrap_or(PiketJenis::DuaPuluhEmpatJam))
    } else {
        None
    };

    // Selfie wajib untuk status presensi agar titip absen lebih sulit.
    let liveness_challenge = req
        .liveness_challenge
        .as_deref()
        .map(str::trim)
        .filter(|nilai| !nilai.is_empty());
    validasi_liveness(liveness_challenge, req.liveness_skor)?;
    let ada_foto = req
        .foto_base64
        .as_deref()
        .is_some_and(|nilai| !nilai.trim().is_empty());
    if status.wajib_foto_selfie() && !ada_foto {
        return Err(AppError::Unprocessable(
            "Foto selfie wajib dilampirkan untuk status kehadiran ini".into(),
        ));
    }
    if state.settings.absensi_require_liveness
        && status.wajib_foto_selfie()
        && !liveness_terverifikasi(req.liveness_passed, liveness_challenge)
    {
        return Err(AppError::Unprocessable(
            "Verifikasi liveness wajib untuk status kehadiran ini. Perbarui aplikasi lalu ambil selfie ulang."
                .into(),
        ));
    }

    let jenis = if is_checkout {
        AbsensiJenis::Pulang
    } else {
        AbsensiJenis::Masuk
    };
    let tanggal_absensi = if is_checkout {
        open.as_ref().map(|row| row.tanggal).unwrap_or(tanggal)
    } else {
        tanggal
    };
    let grup_id = if is_checkout {
        open.as_ref().map(|row| row.grup_id).unwrap_or(id)
    } else {
        id
    };

    if !is_checkout {
        if status == StatusKehadiran::Ph {
            return Err(AppError::Unprocessable(
                "Absensi PH/strong point dilakukan melalui menu Strong Point.".into(),
            ));
        }
        if matches!(
            status,
            StatusKehadiran::TanpaKeterangan | StatusKehadiran::LiburNasional
        ) {
            return Err(AppError::Unprocessable(
                "Status tersebut tidak dapat dipilih dari aplikasi.".into(),
            ));
        }
        if status == StatusKehadiran::Pendidikan && !personel.sedang_pendidikan {
            return Err(AppError::Unprocessable(
                "Status Pendidikan hanya untuk personel yang ditandai admin sedang pendidikan."
                    .into(),
            ));
        }
        let jadwal_hari = ph::jadwal_saya(&state.pool, personel.id, hari_ini, hari_ini).await?;
        if status == StatusKehadiran::DinasKantor && punya_ph_pagi(&jadwal_hari) {
            return Err(AppError::Unprocessable(
                "Hari ini Anda memiliki jadwal PH pagi. Absensi kantor/Apel tidak dapat dipakai."
                    .into(),
            ));
        }
        if ph::sesi_ph_terbuka(&state.pool, personel.id, hari_ini).await? {
            return Err(AppError::Unprocessable(
                "Selesaikan check-out strong point terlebih dahulu.".into(),
            ));
        }
        if status == StatusKehadiran::DinasKantor {
            let aturan = pengaturan::ambil(&state.pool).await?;
            let buka = geser_menit_absensi(satker.jam_masuk, -i64::from(aturan.menit_buka_absensi));
            if jam < buka {
                return Err(AppError::Unprocessable(format!(
                    "Absensi kantor dibuka pukul {}.",
                    buka.format("%H:%M")
                )));
            }
            if jam > satker.jam_pulang {
                return Err(AppError::Unprocessable(
                    "Jam kerja sudah berakhir. Pilih Dinas Luar, Piket/Shift, Cuti, Izin, Sakit, atau Operasi/Pam."
                        .into(),
                ));
            }
        }

        let status_hari = absensi::status_hari_ini(&state.pool, personel.id, hari_ini).await?;
        if status_hari.iter().any(|nilai| nilai.sekali_sehari()) {
            return Err(AppError::Conflict(
                "Anda sudah mencatat absensi hari ini.".into(),
            ));
        }
        if status.sekali_sehari() && !status_hari.is_empty() {
            return Err(AppError::Conflict(
                "Status ini hanya dapat dicatat sekali per hari.".into(),
            ));
        }
        if status == StatusKehadiran::DinasKantor
            && status_hari.contains(&StatusKehadiran::DinasKantor)
        {
            return Err(AppError::Conflict(
                "Absensi kantor hari ini sudah lengkap.".into(),
            ));
        }
        if status == StatusKehadiran::Piket
            && piket_jenis == Some(PiketJenis::Bebas)
            && absensi::ada_piket_bebas_hari_ini(&state.pool, personel.id, hari_ini).await?
        {
            return Err(AppError::Conflict(
                "Piket bebas hari ini sudah tercatat.".into(),
            ));
        }
    } else if let Some(open) = &open
        && open.status_kehadiran == StatusKehadiran::DinasKantor
        && open.tanggal != hari_ini
    {
        return Err(AppError::Unprocessable(
            "Batas check-out kantor sudah lewat.".into(),
        ));
    }

    // ------------------------------------------------ titik apel (check-in saja)
    let kode_apel = req
        .kode_apel
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    if is_checkout && kode_apel.is_some() {
        return Err(AppError::Unprocessable(
            "Check-out harus dilakukan di titik dinas, bukan titik apel.".into(),
        ));
    }
    let apel = if !is_checkout && status == StatusKehadiran::DinasKantor {
        match kode_apel {
            Some(kode) => {
                let kode = kode.to_uppercase();
                let rows = crate::repo::titik_apel::list_aktif(&state.pool).await?;
                Some(
                    rows.into_iter()
                        .find(|row| crate::routes::titik_dinas::kode_titik(row.id) == kode)
                        .ok_or_else(|| {
                            AppError::Unprocessable(
                                "QR titik apel tidak dikenal atau tidak aktif".into(),
                            )
                        })?,
                )
            }
            None => None,
        }
    } else {
        if kode_apel.is_some() {
            return Err(AppError::Unprocessable(
                "QR titik apel hanya untuk absensi Dinas Kantor.".into(),
            ));
        }
        None
    };

    // Kebijakan server: development menandai, produksi menolak lokasi tiruan.
    let is_mock = req.is_mock_suspect.unwrap_or(false);
    if state.settings.mock_location_policy.menolak(is_mock) {
        return Err(AppError::Unprocessable(
            "Lokasi tiruan (mock GPS) terdeteksi. Matikan aplikasi lokasi tiruan/Developer Options lalu coba lagi."
                .into(),
        ));
    }

    // ------------------------------------------------------------- geofence
    let titik_rows = titik_dinas::list_aktif_for_satker(&state.pool, personel.satker_id).await?;
    let titik: Vec<geofence::Titik> = titik_rows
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
    let titik_radius: Vec<geofence::Titik> = if let Some(apel) = &apel {
        vec![geofence::Titik {
            id: apel.id,
            nama: apel.nama.clone(),
            latitude: apel.latitude,
            longitude: apel.longitude,
            radius_m: apel.radius_m,
            jenis: crate::domain::enums::TitikDinasJenis::Kantor,
        }]
    } else {
        titik
    };

    let piket_bebas = status == StatusKehadiran::Piket && piket_jenis == Some(PiketJenis::Bebas);
    let butuh_radius = status.butuh_radius() && !piket_bebas && !checkout_luar;
    let tanpa_lokasi = matches!(
        status,
        StatusKehadiran::Pendidikan | StatusKehadiran::LepasDinas
    );
    let butuh_gps = status.dihitung_hadir() && !tanpa_lokasi;
    let koordinat = koordinat_valid(req.latitude, req.longitude);

    if butuh_gps && koordinat.is_none() {
        return Err(AppError::Unprocessable(
            "Lokasi GPS wajib diambil untuk status kehadiran ini".into(),
        ));
    }

    if butuh_radius && titik_radius.is_empty() {
        return Err(AppError::Unprocessable(
            "Satker belum memiliki titik dinas aktif, hubungi admin".into(),
        ));
    }

    let akurasi = req.akurasi_m.unwrap_or(0.0).max(0.0);
    let hasil = match koordinat {
        Some((lat, lng)) => geofence::evaluasi(&titik_radius, lat, lng, akurasi),
        None => geofence::evaluasi(&[], 0.0, 0.0, 0.0),
    };

    if butuh_radius && !hasil.dalam_radius {
        let jarak = hasil.jarak_m.unwrap_or(0.0);
        let radius = hasil.radius_m.unwrap_or(20);
        return Err(AppError::Unprocessable(format!(
            "Anda berada {jarak:.0} m dari titik dinas (radius {radius} m). Absensi wajib di dalam radius."
        )));
    }

    // QR hanya untuk Dinas Kantor. Mode offline dan klien lama tanpa kode tetap
    // diterima; kode yang dikirim harus cocok dengan titik dinas terdekat.
    if status == StatusKehadiran::DinasKantor
        && apel.is_none()
        && !checkout_luar
        && !req.is_offline.unwrap_or(false)
        && let Some(kode) = req
            .kode_titik
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
    {
        let kode = kode.to_uppercase();
        let cocok = hasil.titik_id.is_some_and(|id| {
            titik_rows
                .iter()
                .find(|row| row.id == id)
                .is_some_and(|row| crate::routes::titik_dinas::kode_titik(row.id) == kode)
        });
        if !cocok {
            return Err(AppError::Unprocessable(
                "QR bukan untuk titik dinas ini. Pindai QR yang terpasang di titik dinas.".into(),
            ));
        }
    }

    if status == StatusKehadiran::DinasLuar && hasil.dalam_radius {
        // Dinas luar yang ternyata di dalam radius kantor tetap dicatat apa adanya.
        tracing::info!(personel = %personel.nrp.as_deref().unwrap_or("-"), "dinas luar tercatat di dalam radius kantor");
    }

    // ----------------------------------------------------------------- foto
    let mut foto_path: Option<String> = None;
    let mut face_match = face::HasilFaceMatch::default();
    if let Some(raw) = req.foto_base64.as_deref().filter(|v| !v.is_empty()) {
        let payload = raw
            .split_once(',')
            .filter(|(prefix, _)| prefix.starts_with("data:"))
            .map(|(_, data)| data)
            .unwrap_or(raw);

        let bytes = BASE64
            .decode(payload)
            .map_err(|_| AppError::BadRequest("Data foto tidak valid".into()))?;

        if bytes.len() > storage::MAX_FOTO_BYTES {
            return Err(AppError::PayloadTooLarge(
                "Ukuran foto maksimal 5 MB".into(),
            ));
        }

        let (ext, _mime) = storage::deteksi_berkas(&bytes)
            .ok_or_else(|| AppError::Unprocessable("Format foto harus JPG atau PNG".into()))?;

        if !matches!(ext, "jpg" | "png") {
            return Err(AppError::Unprocessable(
                "Format foto harus JPG atau PNG".into(),
            ));
        }

        face_match = face::verifikasi_selfie(&state, personel.id, &bytes).await?;

        let key = storage::kunci_absensi(personel.satker_id, tanggal_absensi, Uuid::now_v7(), ext);
        state.storage.save(&key, &bytes).await?;
        foto_path = Some(key);
    }

    // ---------------------------------------------------------------- simpan
    let perlu_verifikasi = req.is_offline.unwrap_or(false)
        || is_mock
        || akurasi > 100.0
        || (butuh_radius && !hasil.dalam_radius)
        || req.liveness_passed == Some(false)
        || face_match.perlu_verifikasi;

    let baru = NewAbsensi {
        id,
        grup_id,
        jadwal_ph_id: None,
        titik_apel_id: apel.as_ref().map(|point| point.id),
        client_uuid: req.client_uuid,
        personel_id: personel.id,
        satker_id: personel.satker_id,
        tanggal: tanggal_absensi,
        jenis,
        status_kehadiran: status,
        piket_jenis,
        captured_at: acuan,
        jam,
        latitude: koordinat.map(|(lat, _)| lat),
        longitude: koordinat.map(|(_, lng)| lng),
        akurasi_m: req.akurasi_m,
        jarak_m: hasil.jarak_m,
        dalam_radius: hasil.dalam_radius,
        tugas_luar: checkout_luar,
        lanjut_dari_ph: open.as_ref().is_some_and(|row| row.lanjut_dari_ph),
        kanal: user.kanal().map(KanalLogin::as_str),
        is_mock_suspect: is_mock,
        is_offline: req.is_offline.unwrap_or(false),
        foto_path: foto_path.as_deref(),
        device_id: req.device_id.as_deref(),
        perlu_verifikasi,
        liveness_passed: req.liveness_passed,
        liveness_challenge,
        liveness_skor: req.liveness_skor,
        face_match_skor: face_match.skor,
        face_match_lulus: face_match.lulus,
        face_match_model: face_match.model.as_deref(),
        face_match_foto_id: face_match.foto_id,
    };
    let inserted = absensi::insert(&state.pool, &baru).await?;

    let row = if inserted == 0 {
        absensi::find_by_client_uuid(&state.pool, req.client_uuid)
            .await?
            .ok_or_else(|| AppError::Internal("absensi gagal disimpan".into()))?
    } else {
        absensi::find(&state.pool, id)
            .await?
            .ok_or_else(|| AppError::Internal("absensi gagal dibaca".into()))?
    };

    Ok(Json(AbsensiResponse {
        data: row.into(),
        geofence: GeofenceInfo {
            titik_id: hasil.titik_id,
            titik_nama: hasil.titik_nama,
            jarak_m: hasil.jarak_m,
            radius_m: hasil.radius_m,
            dalam_radius: hasil.dalam_radius,
        },
        server_time: waktu::sekarang_utc(),
        aksi: if is_checkout { "checkout" } else { "checkin" }.into(),
    }))
}

#[derive(Debug, Serialize)]
pub struct AbsensiHariIniResponse {
    pub tanggal: NaiveDate,
    pub masuk: Option<AbsensiDto>,
    pub pulang: Option<AbsensiDto>,
}

/// Status absensi personel untuk tanggal server hari ini (termasuk jam palsu).
pub async fn hari_ini(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<AbsensiHariIniResponse>> {
    let tanggal = waktu::hari_ini_wita();
    let mut rows = absensi::list_personel(&state.pool, user.id(), tanggal, tanggal).await?;
    rows.sort_by_key(|row| row.captured_at);
    // Ambil check-in terakhir dan pasangan check-out pada grup yang sama
    // agar tidak menampilkan pasangan segmen lama.
    let masuk_row = rows
        .iter()
        .rev()
        .find(|row| row.jenis == AbsensiJenis::Masuk)
        .cloned();
    let pulang_row = masuk_row.as_ref().and_then(|masuk| {
        rows.iter()
            .rev()
            .find(|row| row.jenis == AbsensiJenis::Pulang && row.grup_id == masuk.grup_id)
            .cloned()
    });
    let masuk = masuk_row.map(AbsensiDto::from);
    let pulang = pulang_row.map(AbsensiDto::from);

    Ok(Json(AbsensiHariIniResponse {
        tanggal,
        masuk,
        pulang,
    }))
}

/// Konteks tombol Absensi: apakah check-in/check-out dan sesi strong point mana
/// yang sedang aktif. Ditentukan server agar klien tidak menebak.
pub async fn konteks_absensi(
    State(state): State<AppState>,
    user: AuthUser,
) -> AppResult<Json<KonteksAbsensiDto>> {
    let personel = personel::active_personel(&state.pool, user.id()).await?;
    let satker = satker::find(&state.pool, personel.satker_id)
        .await?
        .ok_or_else(|| AppError::Unprocessable("Satker personel tidak ditemukan".into()))?;
    let acuan = waktu::sekarang_utc();
    let lokal = ke_wita(acuan);
    let tanggal = lokal.date_naive();
    let jam = lokal.time();
    let hari_ini = waktu::hari_ini_wita();

    let batas_cari = hari_ini - Duration::days(2);
    let terbuka = absensi::catatan_terbuka(&state.pool, personel.id, batas_cari).await?;
    let open = terbuka.filter(|row| catatan_masih_terbuka(row, acuan, tanggal));
    let piket_terkunci = open.as_ref().and_then(|row| {
        if row.status_kehadiran == StatusKehadiran::Piket {
            Some(row.piket_jenis.unwrap_or(PiketJenis::DuaPuluhEmpatJam))
        } else {
            None
        }
    });
    let bisa_checkout_luar = open
        .as_ref()
        .is_some_and(|row| row.status_kehadiran == StatusKehadiran::DinasKantor);
    let bisa_alih_dinas_luar = bisa_checkout_luar;

    let status_hari = absensi::status_hari_ini(&state.pool, personel.id, hari_ini).await?;
    let (mut aksi, mut jenis, mut status_terkunci, mut catatan) = if let Some(open) = &open {
        (
            "checkout".to_string(),
            Some(AbsensiJenis::Pulang),
            Some(open.status_kehadiran),
            Some(format!(
                "Check-out {} yang dimulai pukul {}.",
                label_status_lengkap(open.status_kehadiran, open.piket_jenis),
                open.jam.format("%H:%M")
            )),
        )
    } else if status_hari
        .iter()
        .any(|nilai| nilai.sekali_sehari() || *nilai == StatusKehadiran::DinasKantor)
    {
        (
            "selesai".to_string(),
            None,
            None,
            Some("Absensi hari ini sudah tercatat.".to_string()),
        )
    } else {
        ("checkin".to_string(), Some(AbsensiJenis::Masuk), None, None)
    };

    let jadwal = ph::jadwal_saya(&state.pool, personel.id, hari_ini, hari_ini).await?;
    let titik_penempatan: Vec<TitikPenempatanKonteksDto> = {
        let mut data: Vec<_> = ph::titik_penempatan_aktif(&state.pool, &[personel.id])
            .await?
            .into_iter()
            .map(|row| TitikPenempatanKonteksDto {
                id: row.id,
                nama: row.nama,
                latitude: row.latitude,
                longitude: row.longitude,
                radius_m: row.radius_m,
            })
            .collect();
        data.sort_by(|a, b| a.nama.cmp(&b.nama));
        data
    };
    let aturan = pengaturan::ambil(&state.pool).await?;
    let mut jadwal_strong = Vec::with_capacity(jadwal.len());
    for item in &jadwal {
        let sudah_masuk =
            ph::exists_absensi_ph(&state.pool, item.id, personel.id, AbsensiJenis::Masuk).await?;
        let sudah_pulang =
            ph::exists_absensi_ph(&state.pool, item.id, personel.id, AbsensiJenis::Pulang).await?;
        let buka = geser_menit_absensi(item.jam_mulai, -i64::from(aturan.menit_buka_strong_point));
        let bisa_masuk = !sudah_masuk && jam >= buka && jam <= item.jam_selesai;
        let bisa_pulang = sudah_masuk && !sudah_pulang;
        jadwal_strong.push(KonteksStrongDto {
            jadwal_ph_id: item.id,
            strong_point_nama: if item.sesuai_penempatan {
                "Sesuai penempatan".to_string()
            } else {
                item.strong_point_nama.clone()
            },
            latitude: item.latitude,
            longitude: item.longitude,
            radius_m: item.radius_m,
            jam_mulai: item.jam_mulai.format("%H:%M").to_string(),
            jam_selesai: item.jam_selesai.format("%H:%M").to_string(),
            sesi: item.sesi.clone(),
            sudah_masuk,
            sudah_pulang,
            bisa_masuk,
            bisa_pulang,
            sesuai_penempatan: item.sesuai_penempatan,
            titik_penempatan: titik_penempatan.clone(),
        });
    }

    let strong_terbuka = ph::sesi_ph_terbuka(&state.pool, personel.id, hari_ini).await?;
    let ada_sesi_mendatang = jadwal.iter().any(|item| item.jam_mulai > jam);
    let ada_ph_selesai = jadwal_strong
        .iter()
        .any(|item| item.sudah_masuk && item.sudah_pulang);
    if aksi == "checkin" && ada_ph_selesai && !ada_sesi_mendatang && !strong_terbuka {
        aksi = "selesai".into();
        jenis = None;
        status_terkunci = None;
        catatan = Some("Absensi strong point hari ini sudah lengkap.".into());
    }

    Ok(Json(KonteksAbsensiDto {
        tanggal,
        jam: jam.format("%H:%M").to_string(),
        aksi,
        jenis,
        status_terkunci,
        piket_jenis_terkunci: piket_terkunci,
        boleh_pendidikan: personel.sedang_pendidikan,
        bisa_checkout_luar,
        bisa_alih_dinas_luar,
        catatan,
        buka_kantor: geser_menit_absensi(satker.jam_masuk, -i64::from(aturan.menit_buka_absensi))
            .format("%H:%M")
            .to_string(),
        tutup_kantor: satker.jam_pulang.format("%H:%M").to_string(),
        ada_jadwal_strong: !jadwal.is_empty(),
        ada_jadwal_strong_pagi: punya_ph_pagi(&jadwal),
        strong_terbuka,
        jadwal_strong,
    }))
}

// -------------------------------------------------------------------- query

#[derive(Debug, Deserialize)]
pub struct RiwayatQuery {
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
}

pub async fn list_saya(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<RiwayatQuery>,
) -> AppResult<Json<Vec<AbsensiDto>>> {
    let hari_ini = waktu::hari_ini_wita();
    let sampai = query.sampai.unwrap_or(hari_ini);
    let dari = query.dari.unwrap_or_else(|| {
        NaiveDate::from_ymd_opt(hari_ini.year(), hari_ini.month(), 1).unwrap_or(sampai)
    });

    let rows = absensi::list_personel(&state.pool, user.id(), dari, sampai).await?;
    Ok(Json(rows.into_iter().map(AbsensiDto::from).collect()))
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub satker_id: Option<Uuid>,
    pub tanggal: Option<NaiveDate>,
    pub perlu_verifikasi: Option<bool>,
    pub personel_id: Option<Uuid>,
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
}

#[derive(Debug, Serialize)]
pub struct AbsensiListDto {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub satker_id: Uuid,
    pub personel_nama: String,
    pub personel_nrp: String,
    pub personel_pangkat: String,
    pub unit: Option<String>,
    pub tanggal: NaiveDate,
    pub jenis: AbsensiJenis,
    pub status_kehadiran: StatusKehadiran,
    pub piket_jenis: Option<PiketJenis>,
    pub jam: String,
    pub jarak_m: Option<f64>,
    pub dalam_radius: bool,
    pub is_offline: bool,
    pub is_mock_suspect: bool,
    pub perlu_verifikasi: bool,
    pub liveness_passed: Option<bool>,
    pub liveness_challenge: Option<String>,
    pub liveness_skor: Option<f64>,
    pub verified_at: Option<DateTime<Utc>>,
    pub catatan_verifikator: Option<String>,
    pub foto_url: Option<String>,
    pub kanal: Option<String>,
    pub face_match_skor: Option<f64>,
    pub face_match_lulus: Option<bool>,
    pub face_match_model: Option<String>,
    pub face_match_foto_id: Option<Uuid>,
}

pub async fn list_absensi(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<ListQuery>,
) -> AppResult<Json<ListResponse<AbsensiListDto>>> {
    let scope = akses::scope_filter(
        &state.pool,
        crate::routes::personel::scope_for(&state, &user).await?,
        query.satker_id,
        "Anda tidak berhak melihat absensi satker tersebut",
    )
    .await?;

    let (page, per_page, offset) = pagination(query.page, query.per_page);
    let hanya_pengelola = user.is_admin_any() || user.is_pimpinan_any() || user.is_atasan();
    let personel_id = if hanya_pengelola {
        query.personel_id
    } else {
        Some(user.id())
    };
    let (rows, total) = absensi::list(
        &state.pool,
        &ListFilter {
            satker_ids: scope,
            tanggal: query.tanggal,
            perlu_verifikasi: query.perlu_verifikasi,
            personel_id,
            dari: query.dari,
            sampai: query.sampai,
            limit: per_page,
            offset,
        },
    )
    .await?;

    let data = rows
        .into_iter()
        .map(|row| AbsensiListDto {
            id: row.id,
            personel_id: row.personel_id,
            satker_id: row.satker_id,
            personel_nama: row.personel_nama,
            personel_nrp: row.personel_nrp,
            personel_pangkat: row.personel_pangkat,
            unit: row.unit,
            tanggal: row.tanggal,
            jenis: row.jenis,
            status_kehadiran: row.status_kehadiran,
            piket_jenis: row.piket_jenis,
            jam: row.jam.format("%H:%M").to_string(),
            jarak_m: row.jarak_m,
            dalam_radius: row.dalam_radius,
            is_offline: row.is_offline,
            is_mock_suspect: row.is_mock_suspect,
            perlu_verifikasi: row.perlu_verifikasi,
            liveness_passed: row.liveness_passed,
            liveness_challenge: row.liveness_challenge,
            liveness_skor: row.liveness_skor,
            verified_at: row.verified_at,
            catatan_verifikator: row.catatan_verifikator,
            foto_url: row.foto_path.map(|key| format!("/api/v1/files/{key}")),
            kanal: row.kanal,
            face_match_skor: row.face_match_skor,
            face_match_lulus: row.face_match_lulus,
            face_match_model: row.face_match_model,
            face_match_foto_id: row.face_match_foto_id,
        })
        .collect();

    Ok(Json(ListResponse::new(data, page, per_page, total)))
}

#[derive(Debug, Deserialize)]
pub struct HarianQuery {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub satker_id: Option<Uuid>,
    pub personel_id: Option<Uuid>,
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
    pub perlu_verifikasi: Option<bool>,
}

/// Absensi per tanggal: absen masuk dan pulang digabung dalam satu baris.
#[derive(Debug, Serialize)]
pub struct AbsensiHarianDto {
    pub personel_id: Uuid,
    pub satker_id: Uuid,
    pub personel_nama: String,
    pub personel_nrp: String,
    pub personel_pangkat: String,
    pub unit: Option<String>,
    pub tanggal: NaiveDate,
    pub masuk_jam: Option<String>,
    pub pulang_jam: Option<String>,
    pub masuk_latitude: Option<f64>,
    pub masuk_longitude: Option<f64>,
    pub pulang_latitude: Option<f64>,
    pub pulang_longitude: Option<f64>,
    pub status_masuk: Option<StatusKehadiran>,
    pub status_pulang: Option<StatusKehadiran>,
    pub piket_jenis: Option<PiketJenis>,
    /// `dinas_kantor` bila hari itu beralih ke Dinas Luar di tengah hari (DK → DL) [data lama].
    pub alih_dari: Option<StatusKehadiran>,
    /// Check-out Dinas Kantor di luar kantor (tugas luar) dalam satu siklus.
    pub tugas_luar: bool,
    /// Lanjutan setelah check-out strong point pagi (`dinas_kantor`/`dinas_luar`).
    pub lanjut_status: Option<StatusKehadiran>,
    /// Kanal klien saat check-in/check-out (web/android/personel_web/ios).
    pub masuk_kanal: Option<String>,
    pub pulang_kanal: Option<String>,
    pub is_offline: bool,
    pub is_mock_suspect: bool,
    pub luar_radius: bool,
    pub perlu_verifikasi: bool,
    pub perlu_verifikasi_ids: Vec<Uuid>,
    /// Hasil liveness terakhir yang tercatat pada hari itu (NULL = tidak ada).
    pub liveness_passed: Option<bool>,
    /// Skor face match terendah pada hari itu (NULL = tidak ada data).
    pub face_match_skor: Option<f64>,
    /// `false` bila ada satu saja face match gagal pada hari itu.
    pub face_match_lulus: Option<bool>,
    pub ph_hadir: bool,
    pub via_apel: bool,
    pub titik_apel_nama: Option<String>,
    pub verified_at: Option<DateTime<Utc>>,
    pub catatan_verifikator: Option<String>,
    pub menit_telat: i64,
    pub menit_pulang_cepat: i64,
    pub foto_url: Option<String>,
    pub foto_masuk_url: Option<String>,
    pub foto_pulang_url: Option<String>,
}

impl From<AbsensiHarianRow> for AbsensiHarianDto {
    fn from(row: AbsensiHarianRow) -> Self {
        Self {
            personel_id: row.personel_id,
            satker_id: row.satker_id,
            personel_nama: row.personel_nama,
            personel_nrp: row.personel_nrp,
            personel_pangkat: row.personel_pangkat,
            unit: row.unit,
            tanggal: row.tanggal,
            masuk_jam: row.masuk_jam.map(|jam| jam.format("%H:%M").to_string()),
            pulang_jam: row.pulang_jam.map(|jam| jam.format("%H:%M").to_string()),
            masuk_latitude: row.masuk_latitude,
            masuk_longitude: row.masuk_longitude,
            pulang_latitude: row.pulang_latitude,
            pulang_longitude: row.pulang_longitude,
            status_masuk: row.status_masuk,
            status_pulang: row.status_pulang,
            piket_jenis: row.piket_jenis,
            alih_dari: row.alih_dari,
            tugas_luar: row.tugas_luar,
            lanjut_status: row.lanjut_status,
            masuk_kanal: row.masuk_kanal,
            pulang_kanal: row.pulang_kanal,
            is_offline: row.is_offline,
            is_mock_suspect: row.is_mock_suspect,
            luar_radius: row.luar_radius,
            perlu_verifikasi: row.perlu_verifikasi,
            perlu_verifikasi_ids: row.perlu_verifikasi_ids,
            liveness_passed: row.liveness_passed,
            face_match_skor: row.face_match_skor,
            face_match_lulus: row.face_match_lulus,
            ph_hadir: row.ph_hadir,
            via_apel: row.via_apel,
            titik_apel_nama: row.titik_apel_nama,
            verified_at: row.verified_at,
            catatan_verifikator: row.catatan_verifikator,
            menit_telat: row.menit_telat,
            menit_pulang_cepat: row.menit_pulang_cepat,
            foto_url: row.foto_path.map(|key| format!("/api/v1/files/{key}")),
            foto_masuk_url: row
                .foto_masuk_path
                .map(|key| format!("/api/v1/files/{key}")),
            foto_pulang_url: row
                .foto_pulang_path
                .map(|key| format!("/api/v1/files/{key}")),
        }
    }
}

pub async fn list_harian(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<HarianQuery>,
) -> AppResult<Json<ListResponse<AbsensiHarianDto>>> {
    let scope = akses::scope_filter(
        &state.pool,
        crate::routes::personel::scope_for(&state, &user).await?,
        query.satker_id,
        "Anda tidak berhak melihat absensi satker tersebut",
    )
    .await?;

    let (page, per_page, offset) = pagination(query.page, query.per_page);
    let hanya_pengelola = user.is_admin_any() || user.is_pimpinan_any() || user.is_atasan();
    let personel_id = if hanya_pengelola {
        query.personel_id
    } else {
        Some(user.id())
    };

    let (rows, total) = absensi::list_harian(
        &state.pool,
        &ListHarianFilter {
            satker_ids: scope,
            personel_id,
            personel_ids: Vec::new(),
            dari: query.dari,
            sampai: query.sampai,
            perlu_verifikasi: query.perlu_verifikasi,
            limit: per_page,
            offset,
        },
    )
    .await?;

    let data = rows.into_iter().map(AbsensiHarianDto::from).collect();
    Ok(Json(ListResponse::new(data, page, per_page, total)))
}

#[derive(Debug, Deserialize)]
pub struct MatriksQuery {
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
    pub satker_id: Option<Uuid>,
    pub personel_id: Option<Uuid>,
    pub pangkat: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct MatriksSesiStrongDto {
    pub jadwal_ph_id: Uuid,
    pub sesi: Option<String>,
    pub strong_point_nama: String,
    pub jam_mulai: String,
    pub jam_selesai: String,
    pub masuk_jam: Option<String>,
    pub pulang_jam: Option<String>,
    pub menit_telat: i64,
    pub menit_pulang_cepat: i64,
    /// Pilihan lanjutan setelah check-out strong point pagi.
    pub lanjut_status: Option<StatusKehadiran>,
    /// Check-in tercatat tanpa check-out pada tanggal yang sudah lewat.
    pub tc: bool,
    /// Sesi sudah lewat tanpa check-in sama sekali.
    pub tidak_absen: bool,
}

#[derive(Debug, Serialize)]
pub struct MatriksHariDto {
    pub status: Option<StatusKehadiran>,
    pub status_masuk: Option<StatusKehadiran>,
    pub status_pulang: Option<StatusKehadiran>,
    pub piket_jenis: Option<PiketJenis>,
    /// `dinas_kantor` bila hari itu beralih ke Dinas Luar di tengah hari (DK → DL).
    pub alih_dari: Option<StatusKehadiran>,
    /// Check-out Dinas Kantor di luar kantor (tugas luar) dalam satu siklus.
    pub tugas_luar: bool,
    /// Lanjutan setelah check-out strong point pagi (`dinas_kantor`/`dinas_luar`).
    pub lanjut_status: Option<StatusKehadiran>,
    /// Kanal klien saat check-in/check-out (web/android/personel_web/ios).
    pub masuk_kanal: Option<String>,
    pub pulang_kanal: Option<String>,
    pub masuk_jam: Option<String>,
    pub pulang_jam: Option<String>,
    pub menit_telat: i64,
    pub menit_pulang_cepat: i64,
    pub masuk_latitude: Option<f64>,
    pub masuk_longitude: Option<f64>,
    pub pulang_latitude: Option<f64>,
    pub pulang_longitude: Option<f64>,
    /// Ada jadwal strong point pada tanggal ini (dulu bernama `ph_hadir`).
    pub ph_hadir: bool,
    /// Ada jadwal strong point pada tanggal ini.
    pub jadwal_strong: bool,
    /// Setidaknya satu sesi strong point sudah check-in.
    pub ph_absen: bool,
    /// Check-in Dinas Kantor dilakukan melalui titik apel.
    pub via_apel: bool,
    pub titik_apel_nama: Option<String>,
    /// Rincian sesi strong point (pagi/sore) beserta realisasinya.
    pub sesi_strong: Vec<MatriksSesiStrongDto>,
    pub luar_radius: bool,
    pub is_offline: bool,
    pub is_mock_suspect: bool,
    pub perlu_verifikasi: bool,
    /// Hasil liveness terakhir yang tercatat pada hari itu (NULL = tidak ada).
    pub liveness_passed: Option<bool>,
    /// Skor face match terendah pada hari itu (NULL = tidak ada data).
    pub face_match_skor: Option<f64>,
    /// `false` bila ada satu saja face match gagal pada hari itu.
    pub face_match_lulus: Option<bool>,
    pub foto_masuk_url: Option<String>,
    pub foto_pulang_url: Option<String>,
    /// Hari kerja efektif tanpa catatan absensi sama sekali.
    pub tidak_absen: bool,
    /// Check-in tanpa check-out pada tanggal yang sudah lewat.
    pub tc: bool,
    /// Hari setelah shift piket/operasi yang diakhiri check-out (lepas dinas).
    pub lepas_dinas: bool,
}

impl MatriksHariDto {
    fn tanpa_absensi() -> Self {
        Self {
            status: None,
            status_masuk: None,
            status_pulang: None,
            piket_jenis: None,
            alih_dari: None,
            tugas_luar: false,
            lanjut_status: None,
            masuk_kanal: None,
            pulang_kanal: None,
            masuk_jam: None,
            pulang_jam: None,
            menit_telat: 0,
            menit_pulang_cepat: 0,
            masuk_latitude: None,
            masuk_longitude: None,
            pulang_latitude: None,
            pulang_longitude: None,
            ph_hadir: false,
            jadwal_strong: false,
            ph_absen: false,
            via_apel: false,
            titik_apel_nama: None,
            sesi_strong: Vec::new(),
            luar_radius: false,
            is_offline: false,
            is_mock_suspect: false,
            perlu_verifikasi: false,
            liveness_passed: None,
            face_match_skor: None,
            face_match_lulus: None,
            foto_masuk_url: None,
            foto_pulang_url: None,
            tidak_absen: true,
            tc: false,
            lepas_dinas: false,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct MatriksPersonelDto {
    pub personel_id: Uuid,
    pub nama: String,
    pub nrp: String,
    pub pangkat: String,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub unit: Option<String>,
    pub is_active: bool,
    /// Peta tanggal (YYYY-MM-DD) ke detail absensi hari itu.
    pub hari: BTreeMap<NaiveDate, MatriksHariDto>,
}

#[derive(Debug, Serialize)]
pub struct MatriksMetaDto {
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
    pub total_pages: i64,
}

#[derive(Debug, Serialize)]
pub struct MatriksResponse {
    pub rentang: MatriksRentangDto,
    pub tanggal: Vec<NaiveDate>,
    pub meta: MatriksMetaDto,
    pub data: Vec<MatriksPersonelDto>,
}

#[derive(Debug, Serialize)]
pub struct MatriksRentangDto {
    pub dari: NaiveDate,
    pub sampai: NaiveDate,
}

/// Matriks kehadiran: satu baris per personel, satu kolom per tanggal (maks. 31 hari).
pub async fn matriks_absensi(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<MatriksQuery>,
) -> AppResult<Json<MatriksResponse>> {
    if !(user.is_admin_any() || user.is_pimpinan_any() || user.is_atasan()) {
        return Err(AppError::Forbidden(
            "Rekap absensi hanya untuk atasan/pimpinan/admin".into(),
        ));
    }

    let (dari, sampai) = tentukan_rentang(query.dari, query.sampai)?;
    validasi_rentang_matriks(dari, sampai)?;

    let scope = akses::scope_filter(
        &state.pool,
        crate::routes::personel::scope_for(&state, &user).await?,
        query.satker_id,
        "Anda tidak berhak melihat absensi satker tersebut",
    )
    .await?;

    let halaman = opsi_halaman_matriks(query.page, query.per_page)?;
    let (data, total) = muat_data_matriks(
        &state,
        scope,
        dari,
        sampai,
        query.personel_id,
        query.pangkat.as_deref(),
        halaman,
    )
    .await?;
    let jumlah_hari = (sampai - dari).num_days() + 1;
    let tanggal = dari.iter_days().take(jumlah_hari as usize).collect();
    let meta = match halaman {
        Some((page, per_page)) => MatriksMetaDto {
            page,
            per_page,
            total,
            total_pages: ((total + per_page - 1) / per_page).max(1),
        },
        None => MatriksMetaDto {
            page: 1,
            per_page: total.max(1),
            total,
            total_pages: 1,
        },
    };

    Ok(Json(MatriksResponse {
        rentang: MatriksRentangDto { dari, sampai },
        tanggal,
        meta,
        data,
    }))
}

/// `None` berarti mode lama (seluruh personel dalam satu respons). Bila `page`
/// atau `per_page` dikirim, respons dibatasi satu halaman agar aman untuk
/// ribuan personel.
fn opsi_halaman_matriks(page: Option<i64>, per_page: Option<i64>) -> AppResult<Option<(i64, i64)>> {
    if page.is_none() && per_page.is_none() {
        return Ok(None);
    }
    let page = page.unwrap_or(1);
    let per_page = per_page.unwrap_or(25);
    if page < 1 {
        return Err(AppError::Unprocessable("Halaman harus minimal 1".into()));
    }
    if !(1..=100).contains(&per_page) {
        return Err(AppError::Unprocessable(
            "Jumlah per halaman harus antara 1 dan 100".into(),
        ));
    }
    Ok(Some((page, per_page)))
}

fn validasi_rentang_matriks(dari: NaiveDate, sampai: NaiveDate) -> AppResult<()> {
    if (sampai - dari).num_days() + 1 > 31 {
        return Err(AppError::Unprocessable(
            "Rentang rekap maksimal 31 hari".into(),
        ));
    }
    Ok(())
}

async fn muat_data_matriks(
    state: &AppState,
    scope: Vec<Uuid>,
    dari: NaiveDate,
    sampai: NaiveDate,
    personel_id: Option<Uuid>,
    pangkat: Option<&str>,
    halaman: Option<(i64, i64)>,
) -> AppResult<(Vec<MatriksPersonelDto>, i64)> {
    let (limit, offset) = match halaman {
        Some((page, per_page)) => (per_page, (page - 1) * per_page),
        None => (100_000, 0),
    };
    let (personel_rows, total_personel) = personel::list(
        &state.pool,
        &personel::ListFilter {
            satker_ids: &scope,
            unit: None,
            q: None,
            personel_id,
            pangkat,
            urut_pangkat: true,
            urut_foto: false,
            urut_siap_face: false,
            face_model: &state.settings.face_model,
            hanya_aktif: true,
            limit,
            offset,
        },
    )
    .await?;
    let personel_halaman: Vec<Uuid> = if halaman.is_some() {
        personel_rows.iter().map(|p| p.id).collect()
    } else {
        Vec::new()
    };
    if halaman.is_some() && personel_rows.is_empty() {
        return Ok((Vec::new(), total_personel));
    }
    let filter_personel: &[Uuid] = &personel_halaman;
    let satker_rows = satker::list_by_ids(&state.pool, &scope).await?;
    let libur_rows = libur::list(&state.pool, dari, sampai, &scope).await?;
    let jadwal_rows = ph::jadwal_matriks(
        &state.pool,
        &scope,
        dari,
        sampai,
        personel_id,
        filter_personel,
    )
    .await?;
    let lepas_dinas_rows = absensi::lepas_dinas_matriks(
        &state.pool,
        &scope,
        dari,
        sampai,
        personel_id,
        filter_personel,
    )
    .await?;
    let (absensi_rows, _) = absensi::list_harian(
        &state.pool,
        &ListHarianFilter {
            satker_ids: scope,
            personel_id,
            personel_ids: filter_personel.to_vec(),
            dari: Some(dari),
            sampai: Some(sampai),
            perlu_verifikasi: None,
            limit: 100_000,
            offset: 0,
        },
    )
    .await?;
    let hari_ini = waktu::hari_ini_wita();

    let hari_kerja_per_satker: HashMap<Uuid, Vec<i16>> = satker_rows
        .into_iter()
        .filter(|satker| satker.is_active)
        .map(|satker| (satker.id, satker.hari_kerja))
        .collect();
    let mut libur_umum: HashSet<NaiveDate> = HashSet::new();
    let mut libur_satker: HashMap<Uuid, HashSet<NaiveDate>> = HashMap::new();
    for row in libur_rows {
        if !row.is_active {
            continue;
        }
        match row.satker_id {
            Some(satker_id) => {
                libur_satker
                    .entry(satker_id)
                    .or_default()
                    .insert(row.tanggal);
            }
            None => {
                libur_umum.insert(row.tanggal);
            }
        }
    }

    let mut hari_per_personel: HashMap<Uuid, BTreeMap<NaiveDate, MatriksHariDto>> = HashMap::new();
    for row in absensi_rows {
        let status = if row.via_apel && row.alih_dari.is_none() {
            Some(StatusKehadiran::DinasKantor)
        } else {
            row.status_masuk.or(row.status_pulang)
        };
        let hari = MatriksHariDto {
            // Apel adalah Dinas Kantor; jangan biarkan status PH menimpanya.
            status,
            status_masuk: row.status_masuk,
            status_pulang: row.status_pulang,
            piket_jenis: row.piket_jenis,
            alih_dari: row.alih_dari,
            tugas_luar: row.tugas_luar,
            lanjut_status: row.lanjut_status,
            masuk_kanal: row.masuk_kanal,
            pulang_kanal: row.pulang_kanal,
            masuk_jam: row.masuk_jam.map(|jam| jam.format("%H:%M").to_string()),
            pulang_jam: row.pulang_jam.map(|jam| jam.format("%H:%M").to_string()),
            menit_telat: row.menit_telat,
            menit_pulang_cepat: row.menit_pulang_cepat,
            masuk_latitude: row.masuk_latitude,
            masuk_longitude: row.masuk_longitude,
            pulang_latitude: row.pulang_latitude,
            pulang_longitude: row.pulang_longitude,
            ph_hadir: row.ph_hadir,
            jadwal_strong: false,
            ph_absen: false,
            via_apel: row.via_apel,
            titik_apel_nama: row.titik_apel_nama,
            sesi_strong: Vec::new(),
            luar_radius: row.luar_radius,
            is_offline: row.is_offline,
            is_mock_suspect: row.is_mock_suspect,
            perlu_verifikasi: row.perlu_verifikasi,
            liveness_passed: row.liveness_passed,
            face_match_skor: row.face_match_skor,
            face_match_lulus: row.face_match_lulus,
            foto_masuk_url: row
                .foto_masuk_path
                .map(|key| format!("/api/v1/files/{key}")),
            foto_pulang_url: row
                .foto_pulang_path
                .map(|key| format!("/api/v1/files/{key}")),
            tidak_absen: false,
            tc: false,
            lepas_dinas: status == Some(StatusKehadiran::LepasDinas),
        };
        hari_per_personel
            .entry(row.personel_id)
            .or_default()
            .insert(row.tanggal, hari);
    }

    // Gabungkan jadwal strong point (pagi/sore) ke sel tanggal yang sama.
    // Jadwal tanpa absensi menghasilkan sel TA dengan penanda jadwal PH.
    for row in jadwal_rows {
        let sesi_tc = row.masuk_jam.is_some() && row.pulang_jam.is_none() && row.tanggal < hari_ini;
        let sesi_ta = row.masuk_jam.is_none() && row.tanggal < hari_ini;
        let sesi = MatriksSesiStrongDto {
            jadwal_ph_id: row.jadwal_ph_id,
            sesi: row.sesi,
            strong_point_nama: row.strong_point_nama,
            jam_mulai: row.jam_mulai.format("%H:%M").to_string(),
            jam_selesai: row.jam_selesai.format("%H:%M").to_string(),
            masuk_jam: row.masuk_jam.map(|jam| jam.format("%H:%M").to_string()),
            pulang_jam: row.pulang_jam.map(|jam| jam.format("%H:%M").to_string()),
            menit_telat: row.menit_telat,
            menit_pulang_cepat: row.menit_pulang_cepat,
            lanjut_status: row.lanjut_status,
            tc: sesi_tc,
            tidak_absen: sesi_ta,
        };
        let hari = hari_per_personel
            .entry(row.personel_id)
            .or_default()
            .entry(row.tanggal)
            .or_insert_with(MatriksHariDto::tanpa_absensi);
        hari.ph_hadir = true;
        hari.jadwal_strong = true;
        if sesi.masuk_jam.is_some() {
            hari.ph_absen = true;
        }
        hari.sesi_strong.push(sesi);
    }

    // Tampilkan semua personel aktif, ditambah personel nonaktif yang punya data.
    let mut data = Vec::with_capacity(personel_rows.len());
    for p in personel_rows {
        let hari = hari_per_personel.remove(&p.id).unwrap_or_default();
        if !p.is_active && hari.is_empty() {
            continue;
        }
        data.push(MatriksPersonelDto {
            personel_id: p.id,
            nama: p.nama,
            nrp: p.nrp,
            pangkat: p.pangkat,
            satker_id: p.satker_id,
            satker_nama: p.satker_nama,
            unit: p.unit,
            is_active: p.is_active,
            hari,
        });
    }

    // Tandai hari kerja efektif yang tidak memiliki catatan absensi (TA).
    // Hari ini ikut ditandai agar laporan harian real-time menampilkan yang belum check-in;
    // hari libur, akhir pekan, tanggal mendatang, dan personel nonaktif tidak ditandai.
    let batas = if sampai < hari_ini { sampai } else { hari_ini };
    for orang in &mut data {
        if !orang.is_active {
            continue;
        }
        let Some(hari_kerja) = hari_kerja_per_satker.get(&orang.satker_id) else {
            continue;
        };
        if hari_kerja.is_empty() {
            continue;
        }
        let libur_khusus = libur_satker.get(&orang.satker_id);
        let mut tanggal = dari;
        while tanggal <= batas {
            let libur = libur_umum.contains(&tanggal)
                || libur_khusus.is_some_and(|set| set.contains(&tanggal));
            let iso = tanggal.weekday().num_days_from_monday() as i16 + 1;
            if !libur && hari_kerja.contains(&iso) && !orang.hari.contains_key(&tanggal) {
                orang.hari.insert(tanggal, MatriksHariDto::tanpa_absensi());
            }
            tanggal += Duration::days(1);
        }
    }

    // Tandai hari setelah shift piket/operasi yang sudah check-out sebagai
    // "lepas dinas". Hari tersebut dihitung hadir, bukan tidak absen.
    if !lepas_dinas_rows.is_empty() {
        let mut peta: HashMap<Uuid, Vec<NaiveDate>> = HashMap::new();
        for row in lepas_dinas_rows {
            peta.entry(row.personel_id).or_default().push(row.tanggal);
        }
        for orang in &mut data {
            let Some(daftar) = peta.get(&orang.personel_id) else {
                continue;
            };
            for tanggal in daftar {
                let hari = orang
                    .hari
                    .entry(*tanggal)
                    .or_insert_with(MatriksHariDto::tanpa_absensi);
                hari.lepas_dinas = true;
                hari.tidak_absen = false;
            }
        }
    }

    // Tandai TC: check-in tanpa check-out yang sudah lewat hari. Hari ini belum
    // dianggap TC karena check-out masih dapat dilakukan sampai pukul 23.59.
    // Piket/Operasi memakai toleransi 25 jam karena shift dapat lintas hari.
    let sekarang = waktu::sekarang_wita().naive_local();
    for orang in &mut data {
        for (tanggal, hari) in &mut orang.hari {
            let ada_absensi = hari.lepas_dinas
                || hari.status.is_some()
                || hari.masuk_jam.is_some()
                || hari.pulang_jam.is_some();
            if !ada_absensi {
                // Sel yang hanya berisi jadwal strong point: TA hanya untuk tanggal
                // yang sudah berjalan, bukan jadwal mendatang.
                hari.tidak_absen = *tanggal <= hari_ini;
            }
            let status = hari.status.or(hari.status_masuk).or(hari.status_pulang);
            let piket_bebas = status == Some(StatusKehadiran::Piket)
                && hari.piket_jenis == Some(PiketJenis::Bebas);
            let wajib_checkout = matches!(
                status,
                Some(
                    StatusKehadiran::DinasKantor
                        | StatusKehadiran::DinasLuar
                        | StatusKehadiran::Ph
                        | StatusKehadiran::Piket
                        | StatusKehadiran::Operasi
                )
            ) && !piket_bebas;
            let tc_generic =
                if wajib_checkout && hari.masuk_jam.is_some() && hari.pulang_jam.is_none() {
                    match status {
                        Some(StatusKehadiran::Piket) => {
                            let batas_menit =
                                batas_checkout_piket(hari.piket_jenis).unwrap_or(25 * 60);
                            let masuk = hari
                                .masuk_jam
                                .as_deref()
                                .and_then(|jam| NaiveTime::parse_from_str(jam, "%H:%M").ok());
                            masuk.is_some_and(|jam| {
                                sekarang > tanggal.and_time(jam) + Duration::minutes(batas_menit)
                            })
                        }
                        Some(StatusKehadiran::Operasi) => {
                            let masuk = hari
                                .masuk_jam
                                .as_deref()
                                .and_then(|jam| NaiveTime::parse_from_str(jam, "%H:%M").ok());
                            masuk.is_some_and(|jam| {
                                sekarang > tanggal.and_time(jam) + Duration::hours(25)
                            })
                        }
                        _ => *tanggal < hari_ini,
                    }
                } else {
                    false
                };
            hari.tc = tc_generic || hari.sesi_strong.iter().any(|sesi| sesi.tc);
        }
    }

    Ok((data, total_personel))
}

fn status_matriks_pdf(hari: &MatriksHariDto) -> Option<(&'static str, &'static str)> {
    if let Some(lanjut) = hari.lanjut_status {
        match lanjut {
            StatusKehadiran::DinasKantor => return Some(("PH→DK", "s-hadir")),
            StatusKehadiran::DinasLuar => return Some(("PH→DL", "s-luar")),
            _ => {}
        }
    }
    let status = hari.status.or(hari.status_masuk).or(hari.status_pulang);
    // Hari yang beralih Dinas Kantor -> Dinas Luar di tengah hari.
    if hari.alih_dari == Some(StatusKehadiran::DinasKantor)
        && status == Some(StatusKehadiran::DinasLuar)
    {
        return Some(("DK→DL", "s-luar"));
    }
    match status {
        Some(StatusKehadiran::DinasKantor) => {
            if hari.via_apel {
                Some(("DK-Apel", "s-hadir"))
            } else {
                Some(("DK", "s-hadir"))
            }
        }
        Some(StatusKehadiran::DinasLuar) => Some(("DL", "s-luar")),
        Some(StatusKehadiran::Ph) => Some(("PH", "s-hadir")),
        Some(StatusKehadiran::Piket) => Some((
            match hari.piket_jenis.unwrap_or(PiketJenis::DuaPuluhEmpatJam) {
                PiketJenis::DelapanJam => "Piket 8j",
                PiketJenis::DuaBelasJam => "Piket 12j",
                PiketJenis::DuaPuluhEmpatJam => "Piket 24j",
                PiketJenis::Bebas => "Piket Bebas",
            },
            "s-hadir",
        )),
        Some(StatusKehadiran::Operasi) => Some(("Ops", "s-hadir")),
        Some(StatusKehadiran::Pendidikan) => Some(("Pend", "s-hadir")),
        Some(StatusKehadiran::LepasDinas) => Some(("LD", "s-hadir")),
        Some(StatusKehadiran::Cuti) => Some(("Cuti", "s-izin")),
        Some(StatusKehadiran::Izin) => Some(("Izin", "s-izin")),
        Some(StatusKehadiran::Sakit) => Some(("Sakit", "s-izin")),
        Some(StatusKehadiran::LiburNasional) => Some(("Libur", "s-libur")),
        Some(StatusKehadiran::TanpaKeterangan) => Some(("TK", "s-tk")),
        None if hari.jadwal_strong => Some(("PH", "s-hadir")),
        None => None,
    }
}

fn label_sesi(sesi: Option<&str>) -> &'static str {
    match sesi {
        Some("pagi") => "Pagi",
        Some("sore") => "Sore",
        _ => "Sesi",
    }
}

fn jam_sesi_pdf(sesi: &MatriksSesiStrongDto) -> String {
    match (&sesi.masuk_jam, &sesi.pulang_jam) {
        (Some(masuk), Some(pulang)) => format!("{masuk}–{pulang}"),
        (Some(masuk), None) => format!("{masuk}–"),
        (None, Some(pulang)) => format!("–{pulang}"),
        (None, None) => format!("{}–{}", sesi.jam_mulai, sesi.jam_selesai),
    }
}

fn hari_singkat(tanggal: NaiveDate) -> &'static str {
    match tanggal.weekday() {
        Weekday::Mon => "Sen",
        Weekday::Tue => "Sel",
        Weekday::Wed => "Rab",
        Weekday::Thu => "Kam",
        Weekday::Fri => "Jum",
        Weekday::Sat => "Sab",
        Weekday::Sun => "Min",
    }
}

fn jam_matriks_pdf(hari: &MatriksHariDto) -> String {
    match (&hari.masuk_jam, &hari.pulang_jam) {
        (Some(masuk), Some(pulang)) => format!("{masuk}–{pulang}"),
        (Some(masuk), None) => masuk.clone(),
        (None, Some(pulang)) => format!("–{pulang}"),
        (None, None) => "-".into(),
    }
}

const LEGENDA_MATRIKS_PDF: &str = r#"<div class="legenda"><b>DK</b> Dinas Kantor · <b>DK-Apel</b> Dinas Kantor via Apel · <b>TL</b> tugas luar (check-out di luar kantor) · <b>PH→DK</b>/<b>PH→DL</b> lanjutan setelah strong point pagi · <b>DK→DL</b> Dinas Kantor lalu Dinas Luar (data lama) · <b>DL</b> Dinas Luar · <b>PH</b> Strong Point · <b>LD</b> Lepas dinas · <b>Piket 8j/12j/24j</b> Piket berdurasi · <b>Piket Bebas</b> · <b>Ops</b> Operasi/Pam · <b>Pend</b> Pendidikan · <b>Cuti</b> · <b>Izin</b> · <b>Sakit</b> · <b>TK</b> Tanpa Keterangan · <b>TA</b> tidak absen · <b>TC</b> check-in tanpa check-out · <b>TM</b> check-out tanpa check-in · <b>T</b> telat · <b>PC</b> pulang cepat</div>"#;

const CSS_MATRIKS_PDF: &str = r#"
@page { size: A4 landscape; margin: 8mm 8mm 10mm; }
body { font-size: 7.5pt; }
.judul-halaman { font-size: 10pt; margin: 0 0 4px; color: #0b2545; display: flex; justify-content: space-between; }
.judul-halaman .halaman-ke { font-size: 8pt; color: #64748b; font-weight: normal; }
.legenda { font-size: 6.8pt; color: #475569; margin-bottom: 4px; }
table.matriks { width: 100%; border-collapse: collapse; table-layout: fixed; }
table.matriks th, table.matriks td { border: 1px solid #94a3b8; padding: 2px 3px; vertical-align: top; }
table.matriks thead th { background: #0b2545; color: #fff; font-size: 7pt; text-align: center; }
table.matriks thead th span { font-weight: normal; font-size: 6pt; color: #cbd5e1; }
table.matriks th.akhir-pekan { background: #334155; }
table.matriks col.kolom-nama { width: 38mm; }
table.matriks col.kolom-tanggal { width: 34mm; }
table.matriks td.nama strong { display: block; font-size: 7.2pt; }
table.matriks td.nama .sub { display: block; font-size: 6.2pt; color: #64748b; }
table.matriks td.tanggal { text-align: center; font-size: 6.8pt; }
table.matriks td.tanggal .status { display: block; font-weight: 600; }
table.matriks td.tanggal .jam { display: block; font-family: Consolas, monospace; font-size: 6.2pt; }
table.matriks td.tanggal .jam.jadwal { color: #94a3b8; }
table.matriks td.tanggal .menit { display: block; color: #b45309; font-size: 6pt; }
table.matriks td.kosong { color: #cbd5e1; text-align: center; }
.s-hadir { color: #047857; }
.s-luar { color: #0369a1; }
.s-izin { color: #b45309; }
.s-tk { color: #be123c; }
.s-ta { color: #94a3b8; }
.s-tc { color: #be123c; }
.s-jadwal { color: #0369a1; }
.s-libur { color: #64748b; }
.halaman { page-break-after: always; }
.halaman:last-of-type { page-break-after: auto; }
table.matriks thead { display: table-header-group; }
table.matriks tr { page-break-inside: avoid; }
"#;

fn html_matriks(
    data: &[MatriksPersonelDto],
    tanggal: &[NaiveDate],
    periode: &str,
    nama_satker: &str,
    nama_personel: &str,
    dicetak_oleh: &str,
    dicetak_pada: &str,
) -> String {
    let total_bagian = tanggal.chunks(7).count().max(1);
    let mut isi = String::new();

    if data.is_empty() {
        isi.push_str("<p class=\"empty\">Tidak ada data sesuai filter.</p>");
    } else {
        for (indeks, potongan) in tanggal.chunks(7).enumerate() {
            let label = if potongan.len() == 1 {
                laporan::format_tanggal(potongan[0])
            } else {
                format!(
                    "{} s.d. {}",
                    laporan::format_tanggal(potongan[0]),
                    laporan::format_tanggal(potongan[potongan.len() - 1])
                )
            };
            isi.push_str("<section class=\"halaman\">");
            isi.push_str(&format!(
                "<h2 class=\"judul-halaman\">Matriks Harian {label}<span class=\"halaman-ke\">Bagian {}/{total_bagian}</span></h2>",
                indeks + 1
            ));
            isi.push_str(LEGENDA_MATRIKS_PDF);
            isi.push_str("<table class=\"matriks\"><colgroup><col class=\"kolom-nama\">");
            for _ in potongan {
                isi.push_str("<col class=\"kolom-tanggal\">");
            }
            isi.push_str("</colgroup><thead><tr><th class=\"nama\">Personel</th>");
            for tgl in potongan {
                let kelas = if matches!(tgl.weekday(), Weekday::Sat | Weekday::Sun) {
                    " akhir-pekan"
                } else {
                    ""
                };
                isi.push_str(&format!(
                    "<th class=\"tanggal{kelas}\">{}<br><span>{}</span></th>",
                    tgl.format("%d-%m"),
                    hari_singkat(*tgl)
                ));
            }
            isi.push_str("</tr></thead><tbody>");

            for orang in data {
                isi.push_str("<tr><td class=\"nama\">");
                isi.push_str(&format!(
                    "<strong>{}</strong><span class=\"sub\">{} · {}</span><span class=\"sub\">{}</span>",
                    laporan::esc(&orang.nama),
                    laporan::esc(&orang.pangkat),
                    laporan::esc(&orang.nrp),
                    laporan::esc(
                        orang
                            .unit
                            .as_deref()
                            .filter(|unit| !unit.trim().is_empty())
                            .unwrap_or(&orang.satker_nama)
                    )
                ));
                isi.push_str("</td>");

                for tgl in potongan {
                    if let Some(hari) = orang.hari.get(tgl) {
                        isi.push_str("<td class=\"tanggal\">");
                        let status = status_matriks_pdf(hari);
                        if let Some((label, kelas)) = status {
                            isi.push_str(&format!("<span class=\"status {kelas}\">{label}</span>"));
                        }
                        if hari.tugas_luar {
                            isi.push_str("<span class=\"status s-luar\">TL</span>");
                        }
                        if hari.jadwal_strong && !matches!(status, Some(("PH", _))) {
                            isi.push_str("<span class=\"status s-jadwal\">PH</span>");
                        }
                        if hari.tc {
                            isi.push_str("<span class=\"status s-tc\">TC</span>");
                        }
                        let status_ld_eksplisit =
                            matches!(hari.status, Some(StatusKehadiran::LepasDinas));
                        if hari.lepas_dinas && !status_ld_eksplisit {
                            isi.push_str(
                                "<span class=\"status s-hadir\">LD</span><span class=\"jam\">lepas dinas</span>",
                            );
                        }
                        if hari.masuk_jam.is_none() && hari.pulang_jam.is_some() {
                            isi.push_str("<span class=\"status s-tc\">TM</span>");
                        }
                        if hari.tidak_absen {
                            isi.push_str(
                                "<span class=\"status s-ta\">TA</span><span class=\"jam\">tidak absen</span>",
                            );
                        }
                        if hari.sesi_strong.is_empty() {
                            if !hari.tidak_absen && !hari.lepas_dinas {
                                isi.push_str(&format!(
                                    "<span class=\"jam\">{}</span>",
                                    laporan::esc(&jam_matriks_pdf(hari))
                                ));
                            }
                        } else {
                            for sesi in &hari.sesi_strong {
                                let mut teks = format!(
                                    "{} {}",
                                    label_sesi(sesi.sesi.as_deref()),
                                    jam_sesi_pdf(sesi)
                                );
                                if sesi.menit_telat > 0 {
                                    teks.push_str(&format!(" T {}m", sesi.menit_telat));
                                }
                                if sesi.menit_pulang_cepat > 0 {
                                    teks.push_str(&format!(" PC {}m", sesi.menit_pulang_cepat));
                                }
                                if sesi.tc {
                                    teks.push_str(" TC");
                                }
                                if sesi.tidak_absen {
                                    teks.push_str(" TA");
                                }
                                let kelas = if sesi.masuk_jam.is_some() || sesi.pulang_jam.is_some()
                                {
                                    "jam"
                                } else {
                                    "jam jadwal"
                                };
                                isi.push_str(&format!(
                                    "<span class=\"{kelas}\">{}</span>",
                                    laporan::esc(&teks)
                                ));
                            }
                        }
                        let mut menit = String::new();
                        if hari.sesi_strong.is_empty() {
                            if hari.menit_telat > 0 {
                                menit.push_str(&format!("T {}m", hari.menit_telat));
                            }
                            if hari.menit_pulang_cepat > 0 {
                                if !menit.is_empty() {
                                    menit.push_str(" · ");
                                }
                                menit.push_str(&format!("PC {}m", hari.menit_pulang_cepat));
                            }
                        }
                        if !menit.is_empty() {
                            isi.push_str(&format!(
                                "<span class=\"menit\">{}</span>",
                                laporan::esc(&menit)
                            ));
                        }
                        isi.push_str("</td>");
                    } else {
                        isi.push_str("<td class=\"tanggal kosong\">·</td>");
                    }
                }
                isi.push_str("</tr>");
            }

            isi.push_str("</tbody></table></section>");
        }
    }

    laporan::html_kustom(&laporan::LaporanKustom {
        judul: "Matriks Harian Kehadiran Personel",
        periode,
        satker: nama_satker,
        personel: nama_personel,
        status: "Semua status kehadiran",
        dicetak_oleh,
        dicetak_pada,
        isi,
        catatan: Some(format!(
            "Matriks disusun per minggu agar mudah dibaca. Total {} personel; T = menit telat, PC = menit pulang cepat.",
            data.len()
        )),
        css_tambahan: CSS_MATRIKS_PDF,
    })
}

/// Ekspor matriks kehadiran harian (maks. 31 hari) menjadi PDF.
pub async fn ekspor_matriks_pdf(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<EksporQuery>,
) -> AppResult<Response> {
    pastikan_pengelola_absensi(&user)?;
    let (dari, sampai, scope) = rentang_dan_scope(
        &state,
        &user,
        query.dari,
        query.sampai,
        query.satker_id,
        "Anda tidak berhak mengekspor matriks satker tersebut",
    )
    .await?;
    validasi_rentang_matriks(dari, sampai)?;

    let (data, _) =
        muat_data_matriks(&state, scope, dari, sampai, query.personel_id, None, None).await?;
    let jumlah_hari = (sampai - dari).num_days() + 1;
    let tanggal: Vec<NaiveDate> = dari.iter_days().take(jumlah_hari as usize).collect();
    let nama_satker = nama_satker_terpilih(&state, query.satker_id).await?;
    let nama_personel = nama_personel_terpilih(&state, query.personel_id).await?;
    let dicetak_oleh = nama_pencetak(&state, &user).await?;
    let dicetak_pada = waktu_cetak();
    let periode = label_rentang(dari, sampai);

    let html = html_matriks(
        &data,
        &tanggal,
        &periode,
        &nama_satker,
        &nama_personel,
        &dicetak_oleh,
        &dicetak_pada,
    );
    let isi_pdf = pdf::render_pdf(&html).await?;

    Ok(respons_pdf(
        isi_pdf,
        format!(
            "matriks-harian-{}.pdf",
            waktu::hari_ini_wita().format("%Y%m%d")
        ),
    ))
}

#[derive(Debug, Deserialize)]
pub struct FotoQuery {
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
    pub satker_id: Option<Uuid>,
    pub personel_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct FotoAbsensiDto {
    pub id: Uuid,
    pub tanggal: NaiveDate,
    pub jenis: AbsensiJenis,
    pub jam: String,
    pub status_kehadiran: StatusKehadiran,
    pub foto_url: String,
}

/// Daftar foto dokumentasi absensi untuk galeri rekap/detail per orang.
pub async fn list_foto(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<FotoQuery>,
) -> AppResult<Json<Vec<FotoAbsensiDto>>> {
    pastikan_pengelola_absensi(&user)?;
    let (dari, sampai, scope) = rentang_dan_scope(
        &state,
        &user,
        query.dari,
        query.sampai,
        query.satker_id,
        "Anda tidak berhak melihat foto absensi satker tersebut",
    )
    .await?;

    let rows = absensi::list_foto(&state.pool, &scope, query.personel_id, dari, sampai).await?;

    Ok(Json(
        rows.into_iter()
            .map(|row| FotoAbsensiDto {
                id: row.id,
                tanggal: row.tanggal,
                jenis: row.jenis,
                jam: row.jam.format("%H:%M").to_string(),
                status_kehadiran: row.status_kehadiran,
                foto_url: format!("/api/v1/files/{}", row.foto_path),
            })
            .collect(),
    ))
}

#[derive(Debug, Deserialize)]
pub struct RekapQuery {
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
    pub satker_id: Option<Uuid>,
}

pub async fn rekap_absensi(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<RekapQuery>,
) -> AppResult<Json<serde_json::Value>> {
    if !(user.is_admin_any() || user.is_pimpinan_any() || user.is_atasan()) {
        return Err(AppError::Forbidden(
            "Rekap absensi hanya untuk atasan/pimpinan/admin".into(),
        ));
    }
    let (dari, sampai, scope) = rentang_dan_scope(
        &state,
        &user,
        query.dari,
        query.sampai,
        query.satker_id,
        "Anda tidak berhak melihat rekap satker tersebut",
    )
    .await?;

    let mut rows = absensi::rekap(&state.pool, &scope, dari, sampai).await?;
    tambahkan_lepas_dinas(&state, &scope, dari, sampai, &mut rows).await?;

    Ok(Json(serde_json::json!({
        "rentang": { "dari": dari, "sampai": sampai },
        "data": rows,
    })))
}

/// Hari "lepas dinas" tidak memiliki baris absensi tersendiri, tetapi tetap
/// dihitung sebagai hari hadir pada rekap.
async fn tambahkan_lepas_dinas(
    state: &AppState,
    scope: &[Uuid],
    dari: NaiveDate,
    sampai: NaiveDate,
    rows: &mut [absensi::RekapRow],
) -> AppResult<()> {
    let lepas = absensi::lepas_dinas_matriks(&state.pool, scope, dari, sampai, None, &[]).await?;
    if lepas.is_empty() {
        return Ok(());
    }
    let mut hitung: HashMap<Uuid, i64> = HashMap::new();
    for row in lepas {
        *hitung.entry(row.personel_id).or_default() += 1;
    }
    for row in rows.iter_mut() {
        if let Some(jumlah) = hitung.get(&row.personel_id) {
            row.hadir += jumlah;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- ekspor PDF

#[derive(Debug, Deserialize)]
pub struct RekapEksporQuery {
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
    pub satker_id: Option<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct EksporQuery {
    pub dari: Option<NaiveDate>,
    pub sampai: Option<NaiveDate>,
    pub satker_id: Option<Uuid>,
    pub personel_id: Option<Uuid>,
}

fn pastikan_pengelola_absensi(user: &AuthUser) -> AppResult<()> {
    if user.is_admin_any() || user.is_pimpinan_any() || user.is_atasan() {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "Rekap absensi hanya untuk atasan/pimpinan/admin".into(),
        ))
    }
}

/// Rentang laporan default: 30 hari terakhir sampai hari ini.
fn tentukan_rentang(
    dari: Option<NaiveDate>,
    sampai: Option<NaiveDate>,
) -> AppResult<(NaiveDate, NaiveDate)> {
    let hari_ini = waktu::hari_ini_wita();
    let sampai = sampai.unwrap_or(hari_ini);
    let dari = dari.unwrap_or_else(|| sampai - Duration::days(29));
    if sampai < dari {
        return Err(AppError::Unprocessable(
            "Tanggal selesai tidak boleh sebelum tanggal mulai".into(),
        ));
    }
    if (sampai - dari).num_days() > 366 {
        return Err(AppError::Unprocessable(
            "Rentang laporan maksimal 366 hari".into(),
        ));
    }
    Ok((dari, sampai))
}

/// Rentang tanggal + cakupan satker yang boleh diakses pengguna.
async fn rentang_dan_scope(
    state: &AppState,
    user: &AuthUser,
    dari: Option<NaiveDate>,
    sampai: Option<NaiveDate>,
    satker_id: Option<Uuid>,
    pesan_satker: &str,
) -> AppResult<(NaiveDate, NaiveDate, Vec<Uuid>)> {
    let (dari, sampai) = tentukan_rentang(dari, sampai)?;
    let scope = akses::scope_filter(
        &state.pool,
        crate::routes::personel::scope_for(state, user).await?,
        satker_id,
        pesan_satker,
    )
    .await?;

    Ok((dari, sampai, scope))
}

fn label_rentang(dari: NaiveDate, sampai: NaiveDate) -> String {
    format!(
        "{} s.d. {}",
        laporan::format_tanggal(dari),
        laporan::format_tanggal(sampai)
    )
}

async fn nama_satker_terpilih(state: &AppState, satker_id: Option<Uuid>) -> AppResult<String> {
    match satker_id {
        Some(id) => Ok(satker::find(&state.pool, id)
            .await?
            .map(|row| row.nama)
            .unwrap_or_else(|| "-".into())),
        None => Ok("Semua Satker".into()),
    }
}

async fn nama_personel_terpilih(state: &AppState, personel_id: Option<Uuid>) -> AppResult<String> {
    match personel_id {
        Some(id) => Ok(personel::find_by_id(&state.pool, id)
            .await?
            .map(|row| match row.nrp {
                Some(nrp) => format!("{} ({})", row.nama, nrp),
                None => row.nama,
            })
            .unwrap_or_else(|| "-".into())),
        None => Ok("Semua Personel".into()),
    }
}

async fn nama_pencetak(state: &AppState, user: &AuthUser) -> AppResult<String> {
    Ok(personel::find_by_id(&state.pool, user.id())
        .await?
        .map(|row| row.nama)
        .unwrap_or_else(|| "-".into()))
}

fn waktu_cetak() -> String {
    (chrono::Utc::now() + Duration::hours(8))
        .format("%d-%m-%Y %H:%M WITA")
        .to_string()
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

fn label_status_kehadiran(status: StatusKehadiran) -> &'static str {
    match status {
        StatusKehadiran::DinasKantor => "Dinas Kantor",
        StatusKehadiran::DinasLuar => "Dinas Luar",
        StatusKehadiran::Ph => "PH",
        StatusKehadiran::Piket => "Piket/Shift",
        StatusKehadiran::Operasi => "Operasi/Pam",
        StatusKehadiran::Pendidikan => "Pendidikan",
        StatusKehadiran::LepasDinas => "Lepas Dinas",
        StatusKehadiran::LiburNasional => "Libur Nasional",
        StatusKehadiran::Cuti => "Cuti",
        StatusKehadiran::Izin => "Izin",
        StatusKehadiran::Sakit => "Sakit",
        StatusKehadiran::TanpaKeterangan => "Tanpa Keterangan",
    }
}

fn label_status_harian(row: &AbsensiHarianRow) -> &'static str {
    if let Some(lanjut) = row.lanjut_status {
        return match lanjut {
            StatusKehadiran::DinasKantor => "PH→DK",
            StatusKehadiran::DinasLuar => "PH→DL",
            _ => "-",
        };
    }
    match (row.status_masuk, row.status_pulang) {
        (Some(StatusKehadiran::Piket), _) | (_, Some(StatusKehadiran::Piket)) => row
            .piket_jenis
            .unwrap_or(PiketJenis::DuaPuluhEmpatJam)
            .label(),
        (Some(status), _) => label_status_kehadiran(status),
        (None, Some(status)) => label_status_kehadiran(status),
        _ => "-",
    }
}

fn label_jam(jam: Option<NaiveTime>) -> String {
    jam.map(|nilai| nilai.format("%H:%M").to_string())
        .unwrap_or_else(|| "-".into())
}

fn label_menit_telat(menit: i64) -> String {
    if menit > 0 {
        format!("{menit} mnt")
    } else {
        "-".into()
    }
}

fn lokasi_satker(
    nama_satker_map: &HashMap<Uuid, String>,
    satker_id: Uuid,
    unit: Option<&str>,
) -> String {
    match (nama_satker_map.get(&satker_id), unit) {
        (Some(satker), Some(unit)) => format!("{satker} · {unit}"),
        (Some(satker), None) => satker.clone(),
        (None, _) => "-".into(),
    }
}

/// Catatan ringkas kondisi absensi (offline / mock GPS / luar radius).
fn catatan_kondisi(offline: bool, mock: bool, dalam_radius: bool) -> String {
    let mut bagian = Vec::new();
    if offline {
        bagian.push("Absen offline");
    }
    if mock {
        bagian.push("Terdeteksi mock GPS");
    }
    if !dalam_radius {
        bagian.push("Di luar radius");
    }
    if bagian.is_empty() {
        "-".into()
    } else {
        bagian.join(", ")
    }
}

/// Ekspor rekap kehadiran per personel sesuai filter menjadi PDF.
pub async fn ekspor_rekap_pdf(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<RekapEksporQuery>,
) -> AppResult<Response> {
    pastikan_pengelola_absensi(&user)?;
    let (dari, sampai, scope) = rentang_dan_scope(
        &state,
        &user,
        query.dari,
        query.sampai,
        query.satker_id,
        "Anda tidak berhak mengekspor rekap satker tersebut",
    )
    .await?;

    let mut rows = absensi::rekap(&state.pool, &scope, dari, sampai).await?;
    tambahkan_lepas_dinas(&state, &scope, dari, sampai, &mut rows).await?;

    let nama_satker = nama_satker_terpilih(&state, query.satker_id).await?;
    let dicetak_oleh = nama_pencetak(&state, &user).await?;
    let dicetak_pada = waktu_cetak();
    let nama_satker_map: HashMap<Uuid, String> = satker::list(&state.pool)
        .await?
        .into_iter()
        .map(|row| (row.id, row.nama))
        .collect();

    let mut baris = String::new();
    for (indeks, row) in rows.iter().enumerate() {
        baris.push_str(&format!(
            "<tr>\
                <td style=\"text-align:center\">{}</td>\
                <td><strong>{}</strong><br><span style=\"color:#64748b\">{}</span></td>\
                <td>{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
             </tr>",
            indeks + 1,
            laporan::esc(&row.nama),
            laporan::esc(&row.nrp),
            laporan::esc(&lokasi_satker(
                &nama_satker_map,
                row.satker_id,
                row.unit.as_deref()
            )),
            row.hadir,
            row.apel,
            row.telat,
            row.menit_telat,
            row.dinas_luar,
            row.piket,
            row.cuti,
            row.izin,
            row.sakit,
            row.libur_nasional,
            row.tanpa_keterangan,
            row.menunggu_verifikasi,
        ));
    }

    if !rows.is_empty() {
        let jumlah = |ambil: fn(&absensi::RekapRow) -> i64| rows.iter().map(ambil).sum::<i64>();
        baris.push_str(&format!(
            "<tr style=\"font-weight:600;background:#e2e8f0\">\
                <td colspan=\"3\" style=\"text-align:right\">Jumlah</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
             </tr>",
            jumlah(|row| row.hadir),
            jumlah(|row| row.apel),
            jumlah(|row| row.telat),
            jumlah(|row| row.menit_telat),
            jumlah(|row| row.dinas_luar),
            jumlah(|row| row.piket),
            jumlah(|row| row.cuti),
            jumlah(|row| row.izin),
            jumlah(|row| row.sakit),
            jumlah(|row| row.libur_nasional),
            jumlah(|row| row.tanpa_keterangan),
            jumlah(|row| row.menunggu_verifikasi),
        ));
    }

    let html = laporan::html(&laporan::Laporan {
        judul: "Rekap Kehadiran Personel",
        periode: &label_rentang(dari, sampai),
        satker: &nama_satker,
        personel: "Semua Personel",
        status: "Semua status kehadiran",
        dicetak_oleh: &dicetak_oleh,
        dicetak_pada: &dicetak_pada,
        kolom: vec![
            laporan::Kolom {
                judul: "No",
                lebar: 4,
            },
            laporan::Kolom {
                judul: "Personel",
                lebar: 20,
            },
            laporan::Kolom {
                judul: "Satker / Unit",
                lebar: 15,
            },
            laporan::Kolom {
                judul: "Hadir",
                lebar: 5,
            },
            laporan::Kolom {
                judul: "Apel",
                lebar: 4,
            },
            laporan::Kolom {
                judul: "Telat",
                lebar: 5,
            },
            laporan::Kolom {
                judul: "Menit",
                lebar: 5,
            },
            laporan::Kolom {
                judul: "DL",
                lebar: 5,
            },
            laporan::Kolom {
                judul: "Piket",
                lebar: 5,
            },
            laporan::Kolom {
                judul: "Cuti",
                lebar: 5,
            },
            laporan::Kolom {
                judul: "Izin",
                lebar: 5,
            },
            laporan::Kolom {
                judul: "Sakit",
                lebar: 5,
            },
            laporan::Kolom {
                judul: "PH",
                lebar: 5,
            },
            laporan::Kolom {
                judul: "TK",
                lebar: 5,
            },
            laporan::Kolom {
                judul: "Menunggu",
                lebar: 7,
            },
        ],
        baris,
        jumlah: rows.len(),
        total: rows.len() as i64,
        catatan: Some(format!(
            "Menit telat hanya menghitung hari tanpa check-in strong point. Total {} personel.",
            rows.len()
        )),
    });
    let isi_pdf = pdf::render_pdf(&html).await?;

    Ok(respons_pdf(
        isi_pdf,
        format!(
            "rekap-absensi-{}.pdf",
            waktu::hari_ini_wita().format("%Y%m%d")
        ),
    ))
}

/// Ekspor daftar absensi yang menunggu verifikasi sesuai filter menjadi PDF.
pub async fn ekspor_verifikasi_pdf(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<EksporQuery>,
) -> AppResult<Response> {
    pastikan_pengelola_absensi(&user)?;
    let (dari, sampai, scope) = rentang_dan_scope(
        &state,
        &user,
        query.dari,
        query.sampai,
        query.satker_id,
        "Anda tidak berhak mengekspor absensi satker tersebut",
    )
    .await?;

    let (rows, total) = absensi::list_harian(
        &state.pool,
        &ListHarianFilter {
            satker_ids: scope,
            personel_id: query.personel_id,
            personel_ids: Vec::new(),
            dari: Some(dari),
            sampai: Some(sampai),
            perlu_verifikasi: Some(true),
            limit: 5000,
            offset: 0,
        },
    )
    .await?;

    let nama_satker = nama_satker_terpilih(&state, query.satker_id).await?;
    let nama_personel = nama_personel_terpilih(&state, query.personel_id).await?;
    let dicetak_oleh = nama_pencetak(&state, &user).await?;
    let dicetak_pada = waktu_cetak();
    let nama_satker_map: HashMap<Uuid, String> = satker::list(&state.pool)
        .await?
        .into_iter()
        .map(|row| (row.id, row.nama))
        .collect();

    let mut baris = String::new();
    for (indeks, row) in rows.iter().enumerate() {
        baris.push_str(&format!(
            "<tr>\
                <td style=\"text-align:center\">{}</td>\
                <td><strong>{}</strong><br><span style=\"color:#64748b\">{}</span></td>\
                <td>{}</td>\
                <td>{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td>{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td>{}</td>\
             </tr>",
            indeks + 1,
            laporan::esc(&row.personel_nama),
            laporan::esc(&row.personel_nrp),
            laporan::esc(&lokasi_satker(
                &nama_satker_map,
                row.satker_id,
                row.unit.as_deref()
            )),
            laporan::format_tanggal(row.tanggal),
            label_jam(row.masuk_jam),
            label_jam(row.pulang_jam),
            label_status_harian(row),
            label_menit_telat(row.menit_telat),
            laporan::esc(&catatan_kondisi(
                row.is_offline,
                row.is_mock_suspect,
                !row.luar_radius
            )),
        ));
    }

    let html = laporan::html(&laporan::Laporan {
        judul: "Daftar Absensi Menunggu Verifikasi",
        periode: &label_rentang(dari, sampai),
        satker: &nama_satker,
        personel: &nama_personel,
        status: "Menunggu verifikasi",
        dicetak_oleh: &dicetak_oleh,
        dicetak_pada: &dicetak_pada,
        kolom: vec![
            laporan::Kolom {
                judul: "No",
                lebar: 4,
            },
            laporan::Kolom {
                judul: "Personel",
                lebar: 20,
            },
            laporan::Kolom {
                judul: "Satker / Unit",
                lebar: 15,
            },
            laporan::Kolom {
                judul: "Tanggal",
                lebar: 9,
            },
            laporan::Kolom {
                judul: "Masuk",
                lebar: 6,
            },
            laporan::Kolom {
                judul: "Pulang",
                lebar: 6,
            },
            laporan::Kolom {
                judul: "Status",
                lebar: 12,
            },
            laporan::Kolom {
                judul: "Telat",
                lebar: 6,
            },
            laporan::Kolom {
                judul: "Kondisi",
                lebar: 22,
            },
        ],
        baris,
        jumlah: rows.len(),
        total,
        catatan: None,
    });
    let isi_pdf = pdf::render_pdf(&html).await?;

    Ok(respons_pdf(
        isi_pdf,
        format!(
            "verifikasi-absensi-{}.pdf",
            waktu::hari_ini_wita().format("%Y%m%d")
        ),
    ))
}

/// Ekspor detail absensi satu personel pada periode terpilih menjadi PDF.
pub async fn ekspor_detail_pdf(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<EksporQuery>,
) -> AppResult<Response> {
    pastikan_pengelola_absensi(&user)?;
    let (dari, sampai, scope) = rentang_dan_scope(
        &state,
        &user,
        query.dari,
        query.sampai,
        query.satker_id,
        "Anda tidak berhak mengekspor absensi satker tersebut",
    )
    .await?;

    let personel_id = query.personel_id.ok_or_else(|| {
        AppError::BadRequest("Pilih personel terlebih dahulu sebelum mengekspor detail".into())
    })?;

    let orang = personel::find_by_id(&state.pool, personel_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Personel tidak ditemukan".into()))?;
    if !scope.contains(&orang.satker_id) {
        return Err(AppError::Forbidden(
            "Anda tidak berhak mengekspor absensi personel tersebut".into(),
        ));
    }

    let (rows, total) = absensi::list_harian(
        &state.pool,
        &ListHarianFilter {
            satker_ids: scope,
            personel_id: Some(personel_id),
            personel_ids: Vec::new(),
            dari: Some(dari),
            sampai: Some(sampai),
            perlu_verifikasi: None,
            limit: 5000,
            offset: 0,
        },
    )
    .await?;

    let nama_personel = match orang.nrp.clone() {
        Some(nrp) => format!("{} ({})", orang.nama, nrp),
        None => orang.nama.clone(),
    };
    let dicetak_oleh = nama_pencetak(&state, &user).await?;
    let dicetak_pada = waktu_cetak();
    let nama_satker_map: HashMap<Uuid, String> = satker::list(&state.pool)
        .await?
        .into_iter()
        .map(|row| (row.id, row.nama))
        .collect();
    let mut nama_satker = nama_satker_terpilih(&state, query.satker_id).await?;
    if query.satker_id.is_none() {
        nama_satker = lokasi_satker(&nama_satker_map, orang.satker_id, orang.unit.as_deref());
    }

    let mut baris = String::new();
    for (indeks, row) in rows.iter().enumerate() {
        let verifikasi = if row.perlu_verifikasi {
            "Menunggu".to_string()
        } else if let Some(waktu) = row.verified_at {
            format!("Terverifikasi {}", ke_wita(waktu).format("%d-%m-%Y %H:%M"))
        } else {
            "-".to_string()
        };

        let catatan = match row.catatan_verifikator.as_deref() {
            Some(catatan) if !catatan.trim().is_empty() => format!(
                "{} · {}",
                catatan_kondisi(row.is_offline, row.is_mock_suspect, !row.luar_radius),
                catatan
            ),
            _ => catatan_kondisi(row.is_offline, row.is_mock_suspect, !row.luar_radius),
        };
        let catatan = if row.ph_hadir {
            if catatan == "-" {
                "Strong point".to_string()
            } else {
                format!("Strong point · {catatan}")
            }
        } else {
            catatan
        };

        baris.push_str(&format!(
            "<tr>\
                <td style=\"text-align:center\">{}</td>\
                <td>{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td>{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td style=\"text-align:center\">{}</td>\
                <td>{}</td>\
                <td>{}</td>\
             </tr>",
            indeks + 1,
            laporan::format_tanggal(row.tanggal),
            label_jam(row.masuk_jam),
            label_jam(row.pulang_jam),
            label_status_harian(row),
            label_menit_telat(row.menit_telat),
            if row.luar_radius { "Tidak" } else { "Ya" },
            laporan::esc(&verifikasi),
            laporan::esc(&catatan),
        ));
    }

    let html = laporan::html(&laporan::Laporan {
        judul: "Detail Absensi Personel",
        periode: &label_rentang(dari, sampai),
        satker: &nama_satker,
        personel: &nama_personel,
        status: "Semua jenis absensi",
        dicetak_oleh: &dicetak_oleh,
        dicetak_pada: &dicetak_pada,
        kolom: vec![
            laporan::Kolom {
                judul: "No",
                lebar: 4,
            },
            laporan::Kolom {
                judul: "Tanggal",
                lebar: 11,
            },
            laporan::Kolom {
                judul: "Masuk",
                lebar: 7,
            },
            laporan::Kolom {
                judul: "Pulang",
                lebar: 7,
            },
            laporan::Kolom {
                judul: "Status",
                lebar: 16,
            },
            laporan::Kolom {
                judul: "Telat",
                lebar: 7,
            },
            laporan::Kolom {
                judul: "Radius",
                lebar: 8,
            },
            laporan::Kolom {
                judul: "Verifikasi",
                lebar: 14,
            },
            laporan::Kolom {
                judul: "Catatan",
                lebar: 26,
            },
        ],
        baris,
        jumlah: rows.len(),
        total,
        catatan: None,
    });
    let isi_pdf = pdf::render_pdf(&html).await?;

    Ok(respons_pdf(
        isi_pdf,
        format!(
            "detail-absensi-{}.pdf",
            waktu::hari_ini_wita().format("%Y%m%d")
        ),
    ))
}

#[derive(Debug, Deserialize)]
pub struct TitikQuery {
    pub latitude: f64,
    pub longitude: f64,
    pub akurasi_m: Option<f64>,
    pub satker_id: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct TitikTerdekatDto {
    pub titik: Vec<serde_json::Value>,
    pub terdekat: GeofenceInfo,
}

pub async fn titik_terdekat(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<TitikQuery>,
) -> AppResult<Json<TitikTerdekatDto>> {
    let satker_id = match query.satker_id {
        Some(id) => {
            user.require_satker(id)?;
            id
        }
        None => user.claims().satker_id,
    };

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

    let hasil = geofence::evaluasi(
        &titik,
        query.latitude,
        query.longitude,
        query.akurasi_m.unwrap_or(0.0),
    );

    let daftar = rows
        .iter()
        .map(|row| {
            serde_json::json!({
                "id": row.id,
                "nama": row.nama,
                "jenis": row.jenis,
                "latitude": row.latitude,
                "longitude": row.longitude,
                "radius_m": row.radius_m,
                "jarak_m": (geofence::haversine_m(query.latitude, query.longitude, row.latitude, row.longitude) * 100.0).round() / 100.0,
                "is_active": row.is_active,
                "kode": crate::routes::titik_dinas::kode_titik(row.id),
            })
        })
        .collect();

    Ok(Json(TitikTerdekatDto {
        titik: daftar,
        terdekat: GeofenceInfo {
            titik_id: hasil.titik_id,
            titik_nama: hasil.titik_nama,
            jarak_m: hasil.jarak_m,
            radius_m: hasil.radius_m,
            dalam_radius: hasil.dalam_radius,
        },
    }))
}

// --------------------------------------------------------------- verifikasi

#[derive(Debug, Deserialize)]
pub struct VerifikasiRequest {
    pub catatan: Option<String>,
}

pub async fn verifikasi_absensi(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<Uuid>,
    Json(req): Json<VerifikasiRequest>,
) -> AppResult<Json<AbsensiDto>> {
    if !(user.is_admin_any() || user.is_atasan()) {
        return Err(AppError::Forbidden(
            "Hanya atasan atau admin yang dapat memverifikasi absensi".into(),
        ));
    }

    let existing = absensi::find(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Data absensi tidak ditemukan".into()))?;
    user.require_satker(existing.satker_id)?;

    absensi::verifikasi(&state.pool, id, user.id(), req.catatan.as_deref()).await?;

    let row = absensi::find(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Data absensi tidak ditemukan".into()))?;
    Ok(Json(row.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hari_dengan(
        masuk: Option<&str>,
        pulang: Option<&str>,
        status: StatusKehadiran,
    ) -> MatriksHariDto {
        let mut hari = MatriksHariDto::tanpa_absensi();
        hari.tidak_absen = false;
        hari.status = Some(status);
        hari.status_masuk = Some(status);
        hari.masuk_jam = masuk.map(str::to_string);
        hari.pulang_jam = pulang.map(str::to_string);
        hari
    }

    #[test]
    fn halaman_matriks_divalidasi_dan_default() {
        assert!(
            opsi_halaman_matriks(None, None)
                .expect("mode penuh")
                .is_none()
        );
        assert_eq!(
            opsi_halaman_matriks(Some(2), Some(50)).expect("valid"),
            Some((2, 50))
        );
        assert_eq!(
            opsi_halaman_matriks(None, Some(10)).expect("halaman default"),
            Some((1, 10))
        );
        assert_eq!(
            opsi_halaman_matriks(Some(3), None).expect("ukuran default"),
            Some((3, 25))
        );
        assert!(opsi_halaman_matriks(Some(0), Some(25)).is_err());
        assert!(opsi_halaman_matriks(Some(1), Some(101)).is_err());
    }

    #[test]
    fn validasi_liveness_menolak_skor_di_luar_rentang() {
        assert!(validasi_liveness(None, None).is_ok());
        assert!(validasi_liveness(Some("kedip_tengok"), Some(1.0)).is_ok());
        assert!(validasi_liveness(Some(&"x".repeat(41)), None).is_err());
        assert!(validasi_liveness(None, Some(1.5)).is_err());
        assert!(validasi_liveness(None, Some(-0.1)).is_err());
    }

    #[test]
    fn liveness_terverifikasi_wajib_lulus_dan_berchallenge() {
        assert!(liveness_terverifikasi(Some(true), Some("kedip_tengok")));
        assert!(!liveness_terverifikasi(Some(true), None));
        assert!(!liveness_terverifikasi(Some(false), Some("unggah_file")));
        assert!(!liveness_terverifikasi(None, None));
    }

    #[test]
    fn status_pdf_dk_apel_tidak_ditimpa_ph() {
        let mut apel = hari_dengan(Some("07:30"), Some("15:00"), StatusKehadiran::DinasKantor);
        apel.via_apel = true;
        assert_eq!(status_matriks_pdf(&apel), Some(("DK-Apel", "s-hadir")));

        let mut apel_tanpa_checkout =
            hari_dengan(Some("07:30"), None, StatusKehadiran::DinasKantor);
        apel_tanpa_checkout.via_apel = true;
        apel_tanpa_checkout.tc = true;
        assert_eq!(
            status_matriks_pdf(&apel_tanpa_checkout),
            Some(("DK-Apel", "s-hadir"))
        );

        let ph = hari_dengan(Some("16:00"), None, StatusKehadiran::Ph);
        assert_eq!(status_matriks_pdf(&ph), Some(("PH", "s-hadir")));
    }

    #[test]
    fn status_pdf_dk_ke_dl() {
        let mut alih = hari_dengan(Some("07:29"), Some("15:40"), StatusKehadiran::DinasLuar);
        alih.alih_dari = Some(StatusKehadiran::DinasKantor);
        assert_eq!(status_matriks_pdf(&alih), Some(("DK→DL", "s-luar")));

        let mut belum_pulang = hari_dengan(Some("07:29"), None, StatusKehadiran::DinasLuar);
        belum_pulang.alih_dari = Some(StatusKehadiran::DinasKantor);
        belum_pulang.tc = true;
        assert_eq!(status_matriks_pdf(&belum_pulang), Some(("DK→DL", "s-luar")));
    }

    #[test]
    fn status_pdf_dk_tugas_luar_tetap_dk() {
        let mut tugas_luar =
            hari_dengan(Some("07:28"), Some("16:29"), StatusKehadiran::DinasKantor);
        tugas_luar.tugas_luar = true;
        assert_eq!(status_matriks_pdf(&tugas_luar), Some(("DK", "s-hadir")));

        let mut apel = hari_dengan(Some("07:28"), Some("16:29"), StatusKehadiran::DinasKantor);
        apel.via_apel = true;
        apel.tugas_luar = true;
        assert_eq!(status_matriks_pdf(&apel), Some(("DK-Apel", "s-hadir")));
    }

    #[test]
    fn status_pdf_lanjut_setelah_strong_point_pagi() {
        let mut lanjut_dk = hari_dengan(Some("07:05"), Some("16:05"), StatusKehadiran::DinasKantor);
        lanjut_dk.lanjut_status = Some(StatusKehadiran::DinasKantor);
        assert_eq!(status_matriks_pdf(&lanjut_dk), Some(("PH→DK", "s-hadir")));

        let mut lanjut_dl = hari_dengan(Some("07:05"), Some("17:00"), StatusKehadiran::DinasLuar);
        lanjut_dl.lanjut_status = Some(StatusKehadiran::DinasLuar);
        assert_eq!(status_matriks_pdf(&lanjut_dl), Some(("PH→DL", "s-luar")));

        let mut selesai = hari_dengan(Some("07:05"), Some("09:00"), StatusKehadiran::Ph);
        selesai.ph_absen = true;
        assert_eq!(status_matriks_pdf(&selesai), Some(("PH", "s-hadir")));
    }

    #[test]
    fn matriks_menandai_ta_tc_tm_di_pdf() {
        let tanggal = vec![
            NaiveDate::from_ymd_opt(2026, 11, 2).unwrap(),
            NaiveDate::from_ymd_opt(2026, 11, 3).unwrap(),
            NaiveDate::from_ymd_opt(2026, 11, 4).unwrap(),
        ];
        let mut hari = BTreeMap::new();
        hari.insert(tanggal[0], MatriksHariDto::tanpa_absensi());
        let mut tc_hari = hari_dengan(Some("07:30"), None, StatusKehadiran::DinasKantor);
        tc_hari.tc = true;
        hari.insert(tanggal[1], tc_hari);
        hari.insert(
            tanggal[2],
            hari_dengan(None, Some("15:00"), StatusKehadiran::DinasKantor),
        );
        let orang = MatriksPersonelDto {
            personel_id: Uuid::nil(),
            nama: "Personel Uji".into(),
            nrp: "85000001".into(),
            pangkat: "BRIPKA".into(),
            satker_id: Uuid::nil(),
            satker_nama: "Satker Uji".into(),
            unit: None,
            is_active: true,
            hari,
        };

        let html = html_matriks(
            &[orang],
            &tanggal,
            "2–4 November 2026",
            "Semua satker",
            "Semua personel",
            "Admin Uji",
            "23 November 2026",
        );

        assert!(html.contains("s-ta\">TA"));
        assert!(html.contains("s-tc\">TC"));
        assert!(html.contains("s-tc\">TM"));
        assert!(html.contains("tanpa check-out"));
        assert!(html.contains("tanpa check-in"));
        assert!(html.contains("<b>TA</b> tidak absen"));
    }

    #[test]
    fn matriks_menampilkan_dua_sesi_dan_status_strong_point() {
        let tanggal = vec![NaiveDate::from_ymd_opt(2026, 11, 3).unwrap()];
        let mut hari = hari_dengan(Some("07:05"), Some("18:10"), StatusKehadiran::Ph);
        hari.ph_hadir = true;
        hari.jadwal_strong = true;
        hari.ph_absen = true;
        hari.sesi_strong = vec![
            MatriksSesiStrongDto {
                jadwal_ph_id: Uuid::nil(),
                sesi: Some("pagi".into()),
                strong_point_nama: "Titik Uji".into(),
                jam_mulai: "07:00".into(),
                jam_selesai: "09:00".into(),
                masuk_jam: Some("07:05".into()),
                pulang_jam: None,
                menit_telat: 5,
                menit_pulang_cepat: 0,
                lanjut_status: None,
                tc: true,
                tidak_absen: false,
            },
            MatriksSesiStrongDto {
                jadwal_ph_id: Uuid::nil(),
                sesi: Some("sore".into()),
                strong_point_nama: "Titik Uji".into(),
                jam_mulai: "16:00".into(),
                jam_selesai: "18:00".into(),
                masuk_jam: Some("16:05".into()),
                pulang_jam: Some("18:10".into()),
                menit_telat: 5,
                menit_pulang_cepat: 0,
                lanjut_status: None,
                tc: false,
                tidak_absen: false,
            },
        ];
        hari.tc = true;
        let orang = MatriksPersonelDto {
            personel_id: Uuid::nil(),
            nama: "Personel Uji".into(),
            nrp: "85000002".into(),
            pangkat: "BRIPKA".into(),
            satker_id: Uuid::nil(),
            satker_nama: "Satker Uji".into(),
            unit: None,
            is_active: true,
            hari: BTreeMap::from([(tanggal[0], hari)]),
        };

        let html = html_matriks(
            &[orang],
            &tanggal,
            "3 November 2026",
            "Semua satker",
            "Semua personel",
            "Admin Uji",
            "23 November 2026",
        );

        assert!(html.contains("s-hadir\">PH"));
        assert!(html.contains("s-tc\">TC"));
        assert!(html.contains("Pagi 07:05– T 5m TC"));
        assert!(html.contains("Sore 16:05–18:10 T 5m"));
    }

    #[test]
    fn matriks_menampilkan_jadwal_strong_point_dengan_status_izin() {
        let tanggal = vec![NaiveDate::from_ymd_opt(2026, 11, 4).unwrap()];
        let mut hari = hari_dengan(Some("07:30"), None, StatusKehadiran::Izin);
        hari.jadwal_strong = true;
        hari.sesi_strong = vec![MatriksSesiStrongDto {
            jadwal_ph_id: Uuid::nil(),
            sesi: Some("pagi".into()),
            strong_point_nama: "Titik Uji".into(),
            jam_mulai: "07:00".into(),
            jam_selesai: "09:00".into(),
            masuk_jam: None,
            pulang_jam: None,
            menit_telat: 0,
            menit_pulang_cepat: 0,
            lanjut_status: None,
            tc: false,
            tidak_absen: true,
        }];
        let orang = MatriksPersonelDto {
            personel_id: Uuid::nil(),
            nama: "Personel Uji".into(),
            nrp: "85000003".into(),
            pangkat: "BRIPKA".into(),
            satker_id: Uuid::nil(),
            satker_nama: "Satker Uji".into(),
            unit: None,
            is_active: true,
            hari: BTreeMap::from([(tanggal[0], hari)]),
        };

        let html = html_matriks(
            &[orang],
            &tanggal,
            "4 November 2026",
            "Semua satker",
            "Semua personel",
            "Admin Uji",
            "23 November 2026",
        );

        assert!(html.contains("s-izin\">Izin"));
        assert!(html.contains("s-jadwal\">PH"));
        assert!(html.contains("Pagi 07:00–09:00 TA"));
    }
}
