//! Pengingat berbasis Firebase Cloud Messaging (FCM HTTP v1).
//!
//! Penjadwal berjalan di latar belakang dan memeriksa jendela waktu pengingat:
//! - jadwal strong point (H-1 19:00, 60 menit sebelum mulai, atau 07:00 untuk
//!   jadwal sepanjang hari);
//! - belum absen check-in saat jam masuk satker;
//! - belum absen check-out pada pukul 17:00 atau 1 jam setelah jam pulang;
//! - piket 8/12/24 jam saat durasi piket selesai.
//!
//! Setiap pengingat diklaim lebih dulu di tabel `push_terkirim` (unique per
//! personel, jenis, acuan) sehingga aman dijalankan berulang kali.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use chrono::{
    DateTime, Datelike, Duration as ChronoDuration, FixedOffset, NaiveDate, NaiveTime, TimeZone,
    Timelike, Utc,
};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use tokio::sync::Mutex;
use tokio::task::JoinSet;
use uuid::Uuid;

use crate::config::Settings;
use crate::domain::enums::{PiketJenis, StatusKehadiran};
use crate::error::{AppError, AppResult};
use crate::repo::notifikasi;
use crate::repo::push::{self, AbsensiTerbukaRow, JadwalPengingatRow};
use crate::service::waktu;
use crate::state::AppState;

const FCM_ENDPOINT: &str = "https://fcm.googleapis.com/v1/projects";
const OAUTH_TOKEN_URI: &str = "https://oauth2.googleapis.com/token";
const FCM_SCOPE: &str = "https://www.googleapis.com/auth/firebase.messaging";
const CHANNEL_ANDROID: &str = "pengingat";
const UKURAN_BATCH: usize = 25;

/// Ringkasan satu putaran penjadwal (dikembalikan endpoint dev).
#[derive(Debug, Default, Clone, Serialize)]
pub struct RingkasanPush {
    pub kandidat: usize,
    pub terkirim: usize,
    pub sebagian: usize,
    pub gagal: usize,
    pub tanpa_token: usize,
    pub sudah_ada: usize,
    pub token_dinonaktifkan: usize,
    pub galat: usize,
}

#[derive(Debug, Clone)]
pub struct Pengingat {
    pub personel_id: Uuid,
    pub jenis: &'static str,
    pub acuan: String,
    pub judul: String,
    pub body: String,
    pub ref_type: Option<&'static str>,
    pub ref_id: Option<Uuid>,
}

// ------------------------------------------------------------------ FCM client

#[derive(Debug, Clone, Deserialize)]
struct ServiceAccount {
    #[serde(default)]
    project_id: Option<String>,
    client_email: String,
    private_key: String,
    #[serde(default)]
    token_uri: Option<String>,
}

#[derive(Debug, Clone)]
struct TokenAkses {
    nilai: String,
    kedaluwarsa: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
struct ResponsToken {
    access_token: String,
    #[serde(default)]
    expires_in: Option<i64>,
}

#[derive(Debug, Serialize)]
struct KlaimOauth<'a> {
    iss: &'a str,
    scope: &'a str,
    aud: &'a str,
    iat: i64,
    exp: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HasilKirim {
    Terkirim,
    TokenTidakValid(String),
    GagalSementara(String),
    Gagal(String),
}

/// Pengirim pesan FCM HTTP v1. Token OAuth di-cache di memori.
#[derive(Clone)]
pub struct FcmClient {
    http: reqwest::Client,
    akun: Option<ServiceAccount>,
    project_id: Option<String>,
    dry_run: bool,
    cache: Arc<Mutex<Option<TokenAkses>>>,
}

impl FcmClient {
    pub fn dari_settings(settings: &Settings) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .unwrap_or_else(|err| {
                tracing::warn!(error = %err, "gagal membangun klien HTTP FCM; memakai bawaan");
                reqwest::Client::new()
            });

        let akun = settings.fcm_service_account_path.as_ref().and_then(|path| {
            match std::fs::read_to_string(path) {
                Ok(teks) => match serde_json::from_str::<ServiceAccount>(&teks) {
                    Ok(akun) => Some(akun),
                    Err(err) => {
                        tracing::error!(path = %path.display(), error = %err, "service account FCM tidak valid");
                        None
                    }
                },
                Err(err) => {
                    tracing::error!(path = %path.display(), error = %err, "service account FCM tidak dapat dibaca");
                    None
                }
            }
        });

        let project_id = settings
            .fcm_project_id
            .clone()
            .or_else(|| akun.as_ref().and_then(|a| a.project_id.clone()));

        Self {
            http,
            akun,
            project_id,
            dry_run: settings.push_dry_run,
            cache: Arc::new(Mutex::new(None)),
        }
    }

    pub fn siap(&self) -> bool {
        self.dry_run || (self.akun.is_some() && self.project_id.is_some())
    }

    async fn invalidasi_cache(&self) {
        *self.cache.lock().await = None;
    }

    async fn access_token(&self) -> Result<String, String> {
        {
            let cache = self.cache.lock().await;
            if let Some(token) = cache.as_ref()
                && token.kedaluwarsa > Utc::now() + ChronoDuration::seconds(60)
            {
                return Ok(token.nilai.clone());
            }
        }

        let akun = self
            .akun
            .as_ref()
            .ok_or_else(|| "service account FCM belum dikonfigurasi".to_string())?;
        let token_uri = akun.token_uri.as_deref().unwrap_or(OAUTH_TOKEN_URI);
        let sekarang = Utc::now().timestamp();
        let klaim = KlaimOauth {
            iss: &akun.client_email,
            scope: FCM_SCOPE,
            aud: token_uri,
            iat: sekarang,
            exp: sekarang + 3600,
        };
        let kunci = EncodingKey::from_rsa_pem(akun.private_key.as_bytes())
            .map_err(|err| format!("private key service account FCM tidak valid: {err}"))?;
        let jwt = jsonwebtoken::encode(&Header::new(Algorithm::RS256), &klaim, &kunci)
            .map_err(|err| format!("gagal menandatangani JWT OAuth FCM: {err}"))?;

        let respons = self
            .http
            .post(token_uri)
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(format!(
                "grant_type=urn:ietf:params:oauth:grant-type:jwt-bearer&assertion={jwt}"
            ))
            .send()
            .await
            .map_err(|err| format!("gagal menghubungi OAuth Google: {err}"))?;

        let status = respons.status();
        let teks = respons.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(format!(
                "OAuth Google HTTP {}: {}",
                status.as_u16(),
                teks.chars().take(300).collect::<String>()
            ));
        }

        let data: ResponsToken = serde_json::from_str(&teks)
            .map_err(|err| format!("respons OAuth Google tidak valid: {err}"))?;
        let umur = data.expires_in.unwrap_or(3600).clamp(60, 3600);
        *self.cache.lock().await = Some(TokenAkses {
            nilai: data.access_token.clone(),
            kedaluwarsa: Utc::now() + ChronoDuration::seconds(umur),
        });
        Ok(data.access_token)
    }

    pub async fn kirim(
        &self,
        token: &str,
        judul: &str,
        isi: &str,
        data: &BTreeMap<String, String>,
    ) -> HasilKirim {
        if self.dry_run {
            tracing::info!(
                token = %token_ringkas(token),
                judul,
                "dry-run FCM: pengingat tidak dikirim ke Firebase"
            );
            return HasilKirim::Terkirim;
        }

        let project = match (&self.akun, &self.project_id) {
            (Some(_), Some(project)) => project.clone(),
            _ => return HasilKirim::Gagal("konfigurasi FCM belum lengkap".into()),
        };
        let url = format!("{FCM_ENDPOINT}/{project}/messages:send");
        let payload = serde_json::json!({
            "message": {
                "token": token,
                "notification": { "title": judul, "body": isi },
                "data": data,
                "android": {
                    "priority": "HIGH",
                    "notification": {
                        "channel_id": CHANNEL_ANDROID,
                        "sound": "default"
                    }
                },
                "apns": {
                    "headers": { "apns-priority": "10" },
                    "payload": { "aps": { "sound": "default" } }
                },
                "webpush": {
                    "headers": { "Urgency": "high" }
                }
            }
        });

        let mut percobaan = 0u32;
        loop {
            percobaan += 1;
            let akses = match self.access_token().await {
                Ok(akses) => akses,
                Err(pesan) => {
                    if percobaan < 3 {
                        jeda(percobaan).await;
                        continue;
                    }
                    return HasilKirim::GagalSementara(pesan);
                }
            };

            let respons = match self
                .http
                .post(&url)
                .bearer_auth(&akses)
                .json(&payload)
                .send()
                .await
            {
                Ok(respons) => respons,
                Err(err) => {
                    if percobaan < 3 {
                        jeda(percobaan).await;
                        continue;
                    }
                    return HasilKirim::GagalSementara(format!("jaringan FCM: {err}"));
                }
            };

            let status = respons.status();
            let teks = respons.text().await.unwrap_or_default();
            if status.is_success() {
                return HasilKirim::Terkirim;
            }
            if status == reqwest::StatusCode::UNAUTHORIZED {
                self.invalidasi_cache().await;
                if percobaan < 3 {
                    continue;
                }
                return HasilKirim::GagalSementara(pesan_error(&teks, status));
            }

            let huruf_kecil = teks.to_ascii_lowercase();
            let token_mati = status == reqwest::StatusCode::NOT_FOUND
                || teks.contains("UNREGISTERED")
                || (status == reqwest::StatusCode::BAD_REQUEST
                    && (huruf_kecil.contains("registration token")
                        || huruf_kecil.contains("unregistered")));
            if token_mati {
                return HasilKirim::TokenTidakValid(pesan_error(&teks, status));
            }

            if status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
                if percobaan < 3 {
                    jeda(percobaan).await;
                    continue;
                }
                return HasilKirim::GagalSementara(pesan_error(&teks, status));
            }

            return HasilKirim::Gagal(pesan_error(&teks, status));
        }
    }
}

async fn jeda(percobaan: u32) {
    let milidetik = 400u64.saturating_mul(1u64 << (percobaan.saturating_sub(1)).min(3));
    tokio::time::sleep(Duration::from_millis(milidetik)).await;
}

fn pesan_error(teks: &str, status: reqwest::StatusCode) -> String {
    let pesan = serde_json::from_str::<serde_json::Value>(teks)
        .ok()
        .and_then(|nilai| {
            nilai
                .pointer("/error/message")
                .and_then(|v| v.as_str())
                .map(str::to_string)
        })
        .unwrap_or_else(|| teks.chars().take(300).collect());
    format!("FCM {}: {pesan}", status.as_u16())
}

fn token_ringkas(token: &str) -> String {
    let awal: String = token.chars().take(12).collect();
    if token.chars().count() > 12 {
        format!("{awal}…")
    } else {
        awal
    }
}

// --------------------------------------------------------------- aturan waktu

fn jam(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).unwrap_or(NaiveTime::MIN)
}

fn wita_ke_utc(tanggal: NaiveDate, jam_lokal: NaiveTime) -> DateTime<Utc> {
    let offset = FixedOffset::east_opt(waktu::WITA_OFFSET_SECS).expect("offset WITA valid");
    offset
        .from_local_datetime(&tanggal.and_time(jam_lokal))
        .single()
        .map(|lokal| lokal.with_timezone(&Utc))
        .unwrap_or_else(|| tanggal.and_time(jam_lokal).and_utc())
}

/// Waktu pengingat check-out: pukul 17:00 WITA atau 1 jam setelah jam pulang
/// satker, mana yang lebih lambat. Sabtu memakai `jam_pulang_sabtu` bila ada.
pub fn target_checkout(
    tanggal: NaiveDate,
    jam_pulang: NaiveTime,
    jam_pulang_sabtu: Option<NaiveTime>,
) -> DateTime<Utc> {
    let hari = tanggal.weekday().number_from_monday();
    let jam_pulang_hari = if hari == 6 {
        jam_pulang_sabtu.unwrap_or(jam_pulang)
    } else {
        jam_pulang
    };
    let menit_pulang = i64::from(jam_pulang_hari.hour()) * 60 + i64::from(jam_pulang_hari.minute());
    let menit_target = menit_pulang.saturating_add(60).max(17 * 60);
    let dasar = tanggal
        .and_hms_opt(0, 0, 0)
        .unwrap_or_else(|| tanggal.and_time(NaiveTime::MIN));
    let lokal = dasar + ChronoDuration::minutes(menit_target);
    wita_ke_utc(lokal.date(), lokal.time())
}

/// Target pengingat piket: saat durasi piket selesai (dihitung dari check-in).
pub fn target_piket(
    captured_at: DateTime<Utc>,
    jenis: PiketJenis,
) -> Option<(DateTime<Utc>, &'static str, &'static str)> {
    let (jenis_kode, label) = match jenis {
        PiketJenis::DelapanJam => ("piket_8", "8"),
        PiketJenis::DuaBelasJam => ("piket_12", "12"),
        PiketJenis::DuaPuluhEmpatJam => ("piket_24", "24"),
        PiketJenis::Bebas => return None,
    };
    let menit = jenis.menit_rencana()?;
    Some((
        captured_at + ChronoDuration::minutes(menit),
        jenis_kode,
        label,
    ))
}

/// `true` bila `target` jatuh pada (now - jendela, now].
pub fn dalam_jendela(target: DateTime<Utc>, now: DateTime<Utc>, jendela_detik: u64) -> bool {
    let jendela = ChronoDuration::seconds(jendela_detik.max(1) as i64);
    target > now - jendela && target <= now
}

fn semua_hari(row: &JadwalPengingatRow) -> bool {
    row.jam_mulai == jam(0, 0) && row.jam_selesai == jam(23, 59)
}

fn nama_lokasi(row: &JadwalPengingatRow) -> String {
    match row.regu.as_deref().map(str::trim).filter(|r| !r.is_empty()) {
        Some(regu) => format!("{} ({regu})", row.strong_point_nama),
        None => row.strong_point_nama.clone(),
    }
}

// --------------------------------------------------------- kumpulkan pengingat

async fn kumpulkan_pengingat(
    state: &AppState,
    now: DateTime<Utc>,
    jendela_detik: u64,
) -> AppResult<Vec<Pengingat>> {
    let lokal = waktu::ke_wita(now);
    let hari_ini = lokal.date_naive();
    let besok = hari_ini
        .succ_opt()
        .ok_or_else(|| AppError::Internal("tanggal melampaui batas".into()))?;
    let mut daftar = Vec::new();

    // --- Strong point: H-1 19:00, 07:00 jadwal sepanjang hari, dan 60 menit sebelum.
    let target_h1 = wita_ke_utc(hari_ini, jam(19, 0));
    let target_pagi = wita_ke_utc(hari_ini, jam(7, 0));
    let perlu_h1 = dalam_jendela(target_h1, now, jendela_detik);
    let perlu_pagi = dalam_jendela(target_pagi, now, jendela_detik);
    let jadwal = push::jadwal_personel(&state.pool, hari_ini, besok).await?;
    for row in jadwal {
        let penuh = semua_hari(&row);
        let lokasi = nama_lokasi(&row);
        let tanggal_teks = row.tanggal.format("%d-%m-%Y").to_string();

        if perlu_h1 && row.tanggal == besok {
            let body = if penuh {
                format!(
                    "Besok {tanggal_teks} di {lokasi}. Lakukan check-in di lokasi strong point."
                )
            } else {
                format!(
                    "Besok {tanggal_teks} di {lokasi}, pukul {}–{} WITA. Lakukan check-in di lokasi strong point.",
                    row.jam_mulai.format("%H:%M"),
                    row.jam_selesai.format("%H:%M")
                )
            };
            daftar.push(Pengingat {
                personel_id: row.personel_id,
                jenis: "ph_h1",
                acuan: row.jadwal_ph_id.to_string(),
                judul: "Jadwal strong point besok".into(),
                body,
                ref_type: Some("jadwal_ph"),
                ref_id: Some(row.jadwal_ph_id),
            });
        }

        if perlu_pagi && row.tanggal == hari_ini && penuh {
            daftar.push(Pengingat {
                personel_id: row.personel_id,
                jenis: "ph_pagi",
                acuan: row.jadwal_ph_id.to_string(),
                judul: "Jadwal strong point hari ini".into(),
                body: format!("Hari ini di {lokasi}. Lakukan check-in di lokasi strong point."),
                ref_type: Some("jadwal_ph"),
                ref_id: Some(row.jadwal_ph_id),
            });
        }

        if !penuh {
            let mulai = wita_ke_utc(row.tanggal, row.jam_mulai);
            let target = mulai - ChronoDuration::minutes(60);
            if dalam_jendela(target, now, jendela_detik) {
                daftar.push(Pengingat {
                    personel_id: row.personel_id,
                    jenis: "ph_60",
                    acuan: row.jadwal_ph_id.to_string(),
                    judul: "Jadwal strong point 1 jam lagi".into(),
                    body: format!(
                        "Di {lokasi} pukul {}–{} WITA. Lakukan check-in di lokasi strong point.",
                        row.jam_mulai.format("%H:%M"),
                        row.jam_selesai.format("%H:%M")
                    ),
                    ref_type: Some("jadwal_ph"),
                    ref_id: Some(row.jadwal_ph_id),
                });
            }
        }
    }

    // --- Pengingat belum check-in saat jam masuk satker.
    let iso_hari = hari_ini.weekday().number_from_monday() as i16;
    let mulai_jendela = now - ChronoDuration::seconds(jendela_detik.max(1) as i64);
    let belum =
        push::orang_belum_absen(&state.pool, hari_ini, iso_hari, mulai_jendela, now).await?;
    for row in belum {
        let jam_masuk = row.jam_masuk.format("%H:%M").to_string();
        daftar.push(Pengingat {
            personel_id: row.personel_id,
            jenis: "checkin",
            acuan: hari_ini.format("%Y-%m-%d").to_string(),
            judul: "Pengingat absen masuk".into(),
            body: format!(
                "Anda belum melakukan absen check-in hari ini (jam kerja {jam_masuk} WITA). Segera buka SIAP Bali dan lakukan absen."
            ),
            ref_type: None,
            ref_id: None,
        });
    }

    // --- Pengingat check-out dan piket dari check-in yang masih terbuka.
    let batas_awal = hari_ini - ChronoDuration::days(2);
    let terbuka = push::absensi_terbuka(&state.pool, batas_awal, hari_ini).await?;
    for row in terbuka {
        match row.status_kehadiran {
            StatusKehadiran::Piket => {
                if let Some(piket) = row.piket_jenis
                    && let Some((target, jenis_kode, label)) = target_piket(row.captured_at, piket)
                    && dalam_jendela(target, now, jendela_detik)
                {
                    daftar.push(Pengingat {
                        personel_id: row.personel_id,
                        jenis: jenis_kode,
                        acuan: row.grup_id.to_string(),
                        judul: "Waktu piket selesai".into(),
                        body: format!(
                            "Waktu piket {label} jam Anda telah selesai. Segera lakukan absen check-out piket (batas 1 jam setelah waktu selesai)."
                        ),
                        ref_type: Some("absensi"),
                        ref_id: Some(row.id),
                    });
                }
            }
            StatusKehadiran::DinasKantor
            | StatusKehadiran::DinasLuar
            | StatusKehadiran::Operasi => {
                let target = target_checkout(row.tanggal, row.jam_pulang, row.jam_pulang_sabtu);
                if dalam_jendela(target, now, jendela_detik) {
                    daftar.push(pengingat_checkout(&row));
                }
            }
            _ => {}
        }
    }

    Ok(daftar)
}

fn pengingat_checkout(row: &AbsensiTerbukaRow) -> Pengingat {
    Pengingat {
        personel_id: row.personel_id,
        jenis: "checkout",
        acuan: row.grup_id.to_string(),
        judul: "Pengingat absen check-out".into(),
        body: "Anda belum melakukan absen check-out. Jam kerja sudah berakhir; segera lakukan check-out di SIAP Bali.".into(),
        ref_type: Some("absensi"),
        ref_id: Some(row.id),
    }
}

// -------------------------------------------------------------- eksekusi kirim

enum StatusProses {
    Terkirim,
    Sebagian,
    Gagal,
    TanpaToken,
    SudahAda,
}

struct HasilProses {
    status: StatusProses,
    token_dinonaktifkan: usize,
}

async fn proses_satu(
    pool: &PgPool,
    fcm: &FcmClient,
    pengingat: Pengingat,
) -> AppResult<HasilProses> {
    let id = Uuid::now_v7();
    if !push::klaim_pengiriman(
        pool,
        id,
        pengingat.personel_id,
        pengingat.jenis,
        &pengingat.acuan,
        &pengingat.judul,
        &pengingat.body,
    )
    .await?
    {
        return Ok(HasilProses {
            status: StatusProses::SudahAda,
            token_dinonaktifkan: 0,
        });
    }

    let tokens = push::token_aktif(pool, pengingat.personel_id).await?;
    if tokens.is_empty() {
        push::selesaikan_pengiriman(pool, id, 0, 0, "tanpa_token", None).await?;
        return Ok(HasilProses {
            status: StatusProses::TanpaToken,
            token_dinonaktifkan: 0,
        });
    }

    let mut data = BTreeMap::new();
    data.insert("jenis".to_string(), pengingat.jenis.to_string());
    data.insert("acuan".to_string(), pengingat.acuan.clone());
    if let Some(ref_type) = pengingat.ref_type {
        data.insert("ref_type".to_string(), ref_type.to_string());
    }
    if let Some(ref_id) = pengingat.ref_id {
        data.insert("ref_id".to_string(), ref_id.to_string());
    }

    let jumlah = tokens.len() as i32;
    let mut berhasil = 0i32;
    let mut dinonaktifkan = 0usize;
    let mut galat = Vec::new();
    for token in &tokens {
        match fcm
            .kirim(token, &pengingat.judul, &pengingat.body, &data)
            .await
        {
            HasilKirim::Terkirim => berhasil += 1,
            HasilKirim::TokenTidakValid(pesan) => {
                dinonaktifkan += 1;
                galat.push(format!("{}: {pesan}", token_ringkas(token)));
                if let Err(err) = push::nonaktifkan_token(pool, token, &pesan).await {
                    tracing::warn!(error = %err, "gagal menonaktifkan token FCM");
                }
            }
            HasilKirim::GagalSementara(pesan) | HasilKirim::Gagal(pesan) => {
                galat.push(format!("{}: {pesan}", token_ringkas(token)));
            }
        }
    }

    let (status, status_kode) = if berhasil == jumlah {
        (StatusProses::Terkirim, "terkirim")
    } else if berhasil > 0 {
        (StatusProses::Sebagian, "sebagian")
    } else {
        (StatusProses::Gagal, "gagal")
    };
    let detail = if galat.is_empty() {
        None
    } else {
        Some(galat.join("; "))
    };
    push::selesaikan_pengiriman(pool, id, jumlah, berhasil, status_kode, detail.as_deref()).await?;

    if berhasil > 0
        && let Err(err) = notifikasi::kirim(
            pool,
            pengingat.personel_id,
            pengingat.jenis,
            &pengingat.judul,
            &pengingat.body,
            pengingat.ref_type,
            pengingat.ref_id,
        )
        .await
    {
        tracing::warn!(error = %err, "gagal menyimpan notifikasi dalam aplikasi");
    }

    Ok(HasilProses {
        status,
        token_dinonaktifkan: dinonaktifkan,
    })
}

/// Jalankan satu putaran penjadwal: kumpulkan pengingat dalam jendela waktu,
/// klaim dan kirim secara paralel terbatas.
pub async fn jalankan_sekali(state: &AppState) -> AppResult<RingkasanPush> {
    if !state.settings.push_enabled && !state.settings.push_dry_run {
        return Err(AppError::Unprocessable(
            "Push FCM nonaktif (APP__PUSH_ENABLED=false)".into(),
        ));
    }
    if !state.push.siap() {
        return Err(AppError::Unprocessable(
            "Konfigurasi FCM belum lengkap: isi APP__FCM_SERVICE_ACCOUNT_PATH (atau APP__PUSH_DRY_RUN=true)".into(),
        ));
    }

    let now = waktu::sekarang_utc();
    let jendela = state.settings.push_interval_detik;
    let daftar = kumpulkan_pengingat(state, now, jendela).await?;
    let mut ringkasan = RingkasanPush {
        kandidat: daftar.len(),
        ..Default::default()
    };

    for bagian in daftar.chunks(UKURAN_BATCH) {
        let mut set = JoinSet::new();
        for pengingat in bagian {
            let pool = state.pool.clone();
            let fcm = state.push.clone();
            let pengingat = pengingat.clone();
            set.spawn(async move { proses_satu(&pool, &fcm, pengingat).await });
        }
        while let Some(hasil) = set.join_next().await {
            match hasil {
                Ok(Ok(hasil)) => {
                    ringkasan.token_dinonaktifkan += hasil.token_dinonaktifkan;
                    match hasil.status {
                        StatusProses::Terkirim => ringkasan.terkirim += 1,
                        StatusProses::Sebagian => ringkasan.sebagian += 1,
                        StatusProses::Gagal => ringkasan.gagal += 1,
                        StatusProses::TanpaToken => ringkasan.tanpa_token += 1,
                        StatusProses::SudahAda => ringkasan.sudah_ada += 1,
                    }
                }
                Ok(Err(err)) => {
                    ringkasan.galat += 1;
                    tracing::warn!(error = %err, "gagal memproses pengingat push");
                }
                Err(err) => {
                    ringkasan.galat += 1;
                    tracing::warn!(error = %err, "tugas pengingat push gagal");
                }
            }
        }
    }

    Ok(ringkasan)
}

/// Spawn penjadwal latar belakang. Tick pertama dijalankan beberapa detik
/// setelah server menyala, lalu tiap `APP__PUSH_INTERVAL_DETIK`.
pub fn mulai_scheduler(state: AppState) {
    let interval_detik = state.settings.push_interval_detik.max(30);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(5)).await;
        let mut ticker = tokio::time::interval(Duration::from_secs(interval_detik));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            match jalankan_sekali(&state).await {
                Ok(ringkasan) => {
                    if ringkasan.kandidat > 0 {
                        tracing::info!(
                            kandidat = ringkasan.kandidat,
                            terkirim = ringkasan.terkirim,
                            sebagian = ringkasan.sebagian,
                            gagal = ringkasan.gagal,
                            tanpa_token = ringkasan.tanpa_token,
                            sudah_ada = ringkasan.sudah_ada,
                            "penjadwal push selesai"
                        );
                    }
                }
                Err(err) => {
                    tracing::warn!(error = %err, "penjadwal push gagal dijalankan");
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{dalam_jendela, target_checkout, target_piket};
    use crate::domain::enums::PiketJenis;
    use chrono::{DateTime, NaiveDate, NaiveTime, TimeZone, Utc};

    fn jam_uji(jam: u32, menit: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(jam, menit, 0).expect("jam valid")
    }

    #[test]
    fn checkout_memakai_pukul_17_jika_pulang_lebih_awal() {
        // Senin 21 Des 2026, jam pulang 16:00 -> pengingat 17:00 WITA = 09:00 UTC.
        let tanggal = NaiveDate::from_ymd_opt(2026, 12, 21).expect("tanggal valid");
        let target = target_checkout(tanggal, jam_uji(16, 0), None);
        let harapan = Utc
            .with_ymd_and_hms(2026, 12, 21, 9, 0, 0)
            .single()
            .expect("utc valid");
        assert_eq!(target, harapan);
    }

    #[test]
    fn checkout_satu_jam_setelah_jam_pulang_bila_lebih_lambat() {
        let tanggal = NaiveDate::from_ymd_opt(2026, 12, 21).expect("tanggal valid");
        let target = target_checkout(tanggal, jam_uji(17, 30), None);
        let harapan = Utc
            .with_ymd_and_hms(2026, 12, 21, 10, 30, 0)
            .single()
            .expect("utc valid");
        assert_eq!(target, harapan);
    }

    #[test]
    fn checkout_sabtu_memakai_jam_pulang_sabtu() {
        let tanggal = NaiveDate::from_ymd_opt(2026, 12, 19).expect("tanggal valid");
        assert_eq!(tanggal.format("%A").to_string(), "Saturday");
        let target = target_checkout(tanggal, jam_uji(16, 0), Some(jam_uji(12, 0)));
        // 12:00 + 1 jam = 13:00, dibanding 17:00 -> ambil 17:00 WITA = 09:00 UTC.
        let harapan = Utc
            .with_ymd_and_hms(2026, 12, 19, 9, 0, 0)
            .single()
            .expect("utc valid");
        assert_eq!(target, harapan);

        let target_lambat = target_checkout(tanggal, jam_uji(16, 0), Some(jam_uji(17, 0)));
        let harapan_lambat = Utc
            .with_ymd_and_hms(2026, 12, 19, 10, 0, 0)
            .single()
            .expect("utc valid");
        assert_eq!(target_lambat, harapan_lambat);
    }

    #[test]
    fn jendela_mencakup_target_dan_tidak_terlambat() {
        let now = Utc
            .with_ymd_and_hms(2026, 12, 22, 0, 2, 0)
            .single()
            .expect("utc valid");
        let target = Utc
            .with_ymd_and_hms(2026, 12, 22, 0, 0, 0)
            .single()
            .expect("utc valid");
        assert!(dalam_jendela(target, now, 300));
        let terlalu_lama = Utc
            .with_ymd_and_hms(2026, 12, 21, 23, 55, 0)
            .single()
            .expect("utc valid");
        assert!(!dalam_jendela(terlalu_lama, now, 300));
        // Target tepat di batas awal jendela tidak termasuk.
        let batas = now - chrono::Duration::seconds(300);
        assert!(!dalam_jendela(batas, now, 300));
    }

    #[test]
    fn piket_selesai_setelah_durasi() {
        let mulai: DateTime<Utc> = Utc
            .with_ymd_and_hms(2026, 12, 22, 0, 0, 0)
            .single()
            .expect("utc valid");
        let (target_8, kode_8, label_8) =
            target_piket(mulai, PiketJenis::DelapanJam).expect("target piket 8 jam");
        assert_eq!(kode_8, "piket_8");
        assert_eq!(label_8, "8");
        assert_eq!(target_8, mulai + chrono::Duration::hours(8));

        let (target_24, kode_24, _) =
            target_piket(mulai, PiketJenis::DuaPuluhEmpatJam).expect("target piket 24 jam");
        assert_eq!(kode_24, "piket_24");
        assert_eq!(target_24, mulai + chrono::Duration::hours(24));

        assert!(target_piket(mulai, PiketJenis::Bebas).is_none());
    }
}
