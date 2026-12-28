use axum::http::HeaderMap;
use serde::Deserialize;

use crate::auth::jwt;
use crate::domain::enums::{KanalAplikasi, KanalLogin, PlatformAplikasi};
use crate::error::{AppError, AppResult, AppUpdateRequired};
use crate::repo::versi_aplikasi::{self, VersiAplikasiRow};
use crate::state::AppState;

pub const HEADER_PLATFORM: &str = "x-app-platform";
pub const HEADER_CHANNEL: &str = "x-app-channel";
pub const HEADER_VERSION_CODE: &str = "x-app-version-code";
pub const HEADER_VERSION_NAME: &str = "x-app-version-name";

/// Identitas versi klien yang dibaca dari header/field login.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoVersiHeader {
    pub platform: PlatformAplikasi,
    pub channel: KanalAplikasi,
    pub version_code: Option<i32>,
    pub version_name: Option<String>,
}

impl InfoVersiHeader {
    pub fn platform_str(&self) -> &'static str {
        self.platform.as_str()
    }

    pub fn channel_str(&self) -> &'static str {
        self.channel.as_str()
    }
}

fn nilai_header(headers: &HeaderMap, nama: &str) -> Option<String> {
    headers
        .get(nama)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Baca header versi/kanal dari request. `None` bila klien tidak mengirim
/// `X-App-Platform` (mis. dashboard web atau web personel).
pub fn baca_header(headers: &HeaderMap) -> AppResult<Option<InfoVersiHeader>> {
    let Some(platform_raw) = nilai_header(headers, HEADER_PLATFORM) else {
        return Ok(None);
    };
    let platform = PlatformAplikasi::dari_str(&platform_raw).ok_or_else(|| {
        AppError::BadRequest(format!(
            "Header X-App-Platform tidak dikenal: {platform_raw} (gunakan android|ios)"
        ))
    })?;

    let channel = match nilai_header(headers, HEADER_CHANNEL) {
        Some(raw) => KanalAplikasi::dari_str(&raw).ok_or_else(|| {
            AppError::BadRequest(format!(
                "Header X-App-Channel tidak dikenal: {raw} (gunakan play|apk|appstore)"
            ))
        })?,
        None => platform.kanal_bawaan(),
    };
    if !platform.kanal_cocok(channel) {
        return Err(AppError::BadRequest(format!(
            "Header X-App-Channel {} tidak berlaku untuk platform {}",
            channel.as_str(),
            platform.as_str()
        )));
    }

    let version_code =
        nilai_header(headers, HEADER_VERSION_CODE).and_then(|v| v.parse::<i32>().ok());
    let version_name = nilai_header(headers, HEADER_VERSION_NAME);

    Ok(Some(InfoVersiHeader {
        platform,
        channel,
        version_code,
        version_name,
    }))
}

/// Identitas versi untuk login: utamakan header, fallback ke field body login
/// dan kanal (`client`) agar aplikasi lama tetap terdeteksi sebagai versi 0.
pub fn info_dari_login(
    headers: &HeaderMap,
    client: KanalLogin,
    app_channel: Option<&str>,
    app_version_code: Option<i32>,
    app_version_name: Option<&str>,
) -> AppResult<Option<InfoVersiHeader>> {
    if let Some(mut info) = baca_header(headers)? {
        if info.version_code.is_none() {
            info.version_code = app_version_code;
        }
        if info.version_name.is_none() {
            info.version_name = app_version_name
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string);
        }
        return Ok(Some(info));
    }

    let platform = match client {
        KanalLogin::Android => Some(PlatformAplikasi::Android),
        KanalLogin::Ios => Some(PlatformAplikasi::Ios),
        KanalLogin::Web | KanalLogin::PersonelWeb | KanalLogin::Robot => None,
    };
    let Some(platform) = platform else {
        return Ok(None);
    };

    let channel = match app_channel.map(str::trim).filter(|v| !v.is_empty()) {
        Some(raw) => KanalAplikasi::dari_str(raw).ok_or_else(|| {
            AppError::Unprocessable(format!(
                "app_channel tidak dikenal: {raw} (gunakan play|apk|appstore)"
            ))
        })?,
        None => platform.kanal_bawaan(),
    };
    if !platform.kanal_cocok(channel) {
        return Err(AppError::Unprocessable(format!(
            "app_channel {} tidak berlaku untuk platform {}",
            channel.as_str(),
            platform.as_str()
        )));
    }

    Ok(Some(InfoVersiHeader {
        platform,
        channel,
        version_code: app_version_code,
        version_name: app_version_name
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_string),
    }))
}

/// Apakah penolakan versi berlaku: saklar env aktif dan baris kanal aktif.
pub fn penegakan_aktif(saklar_env: bool, baris_aktif: bool) -> bool {
    saklar_env && baris_aktif
}

/// Evaluasi middleware: header versi hilang dianggap versi 0 saat penegakan aktif.
pub fn wajib_update(penegakan: bool, version_code: Option<i32>, min_version_code: i32) -> bool {
    penegakan && version_code.unwrap_or(0) < min_version_code
}

/// Evaluasi endpoint publik: tanpa header versi, `wajib_update` selalu false
/// (klien membandingkan sendiri).
pub fn wajib_update_endpoint(
    penegakan: bool,
    version_code: Option<i32>,
    min_version_code: i32,
) -> bool {
    penegakan && version_code.is_some_and(|kode| kode < min_version_code)
}

pub fn pesan_penolakan(min_version_name: &str) -> String {
    format!(
        "Versi aplikasi Anda sudah tidak didukung. Silakan perbarui SIAP Bali ke versi {min_version_name}."
    )
}

pub fn payload_penolakan(row: &VersiAplikasiRow) -> AppUpdateRequired {
    AppUpdateRequired {
        message: pesan_penolakan(&row.min_version_name),
        platform: row.platform.clone(),
        channel: row.channel.clone(),
        min_version_code: row.min_version_code,
        min_version_name: row.min_version_name.clone(),
        store_url: row.store_url.clone(),
        apk_url: row.apk_url.clone(),
        apk_sha256: row.apk_sha256.clone(),
    }
}

/// Tolak dengan 426 bila penegakan aktif untuk platform/kanal dan versi di bawah minimum.
pub async fn cek_atau_tolak(
    state: &AppState,
    platform: PlatformAplikasi,
    channel: KanalAplikasi,
    version_code: Option<i32>,
) -> AppResult<()> {
    if !state.settings.version_gate_enabled {
        return Ok(());
    }
    let Some(row) = versi_aplikasi::find(&state.pool, platform.as_str(), channel.as_str()).await?
    else {
        return Ok(());
    };
    if !penegakan_aktif(state.settings.version_gate_enabled, row.aktif) {
        return Ok(());
    }
    if wajib_update(true, version_code, row.min_version_code) {
        return Err(AppError::UpgradeRequired(Box::new(payload_penolakan(&row))));
    }
    Ok(())
}

/// Identitas versi dari klaim JWT (untuk request tanpa header dari sesi mobile).
pub fn info_dari_claims(
    claims: &jwt::Claims,
) -> Option<(PlatformAplikasi, KanalAplikasi, Option<i32>)> {
    let platform = claims
        .app_platform
        .as_deref()
        .and_then(PlatformAplikasi::dari_str)
        .or(match claims.kanal {
            Some(KanalLogin::Android) => Some(PlatformAplikasi::Android),
            Some(KanalLogin::Ios) => Some(PlatformAplikasi::Ios),
            _ => None,
        })?;
    let channel = claims
        .app_channel
        .as_deref()
        .and_then(KanalAplikasi::dari_str)
        .filter(|kanal| platform.kanal_cocok(*kanal))
        .unwrap_or_else(|| platform.kanal_bawaan());
    Some((platform, channel, claims.app_version_code))
}

// --------------------------------------------------------------- validasi kebijakan

#[derive(Debug, Clone, Deserialize)]
pub struct KebijakanInput {
    pub min_version_code: i32,
    pub min_version_name: String,
    pub latest_version_code: i32,
    pub latest_version_name: String,
    pub store_url: Option<String>,
    pub apk_url: Option<String>,
    pub apk_sha256: Option<String>,
    pub apk_size_bytes: Option<i64>,
    pub catatan_rilis: Option<String>,
    #[serde(default = "aktif_bawaan")]
    pub aktif: bool,
}

fn aktif_bawaan() -> bool {
    true
}

fn bersihkan(nilai: Option<String>) -> Option<String> {
    nilai
        .map(|teks| teks.trim().to_string())
        .filter(|teks| !teks.is_empty())
}

fn validasi_url_https(nilai: &str, label: &str) -> AppResult<()> {
    if !nilai.starts_with("https://")
        || nilai.len() <= "https://".len()
        || nilai.chars().any(char::is_whitespace)
    {
        return Err(AppError::Unprocessable(format!(
            "{label} harus berupa URL yang diawali https://"
        )));
    }
    Ok(())
}

/// Awalan URL publik APK hasil unggahan dashboard.
pub const APK_URL_PREFIX: &str = "/api/v1/aplikasi/apk/";

/// Apakah nama berkas APK aman dipakai di URL/penyimpanan.
pub fn nama_apk_valid(nama: &str) -> bool {
    !nama.is_empty()
        && nama.len() <= 160
        && !nama.contains('/')
        && !nama.contains('\\')
        && !nama.contains("..")
        && nama
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && nama.to_ascii_lowercase().ends_with(".apk")
}

/// Bersihkan nama berkas unggahan menjadi nama `.apk` yang aman.
pub fn nama_file_apk_aman(nama: &str) -> String {
    let dasar = nama.rsplit(['/', '\\']).next().unwrap_or("").trim();
    let bersih: String = dasar
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let mut bersih = bersih;
    while bersih.contains("..") {
        bersih = bersih.replace("..", ".");
    }
    let tanpa_ext = if bersih.len() >= 4 && bersih[bersih.len() - 4..].eq_ignore_ascii_case(".apk")
    {
        &bersih[..bersih.len() - 4]
    } else {
        bersih.as_str()
    };
    let batang: String = tanpa_ext
        .trim_matches('.')
        .trim_matches('-')
        .chars()
        .take(60)
        .collect();
    let batang = batang.trim_matches('.').trim_matches('-');
    if batang.is_empty() {
        "siap-bali.apk".into()
    } else {
        format!("{batang}.apk")
    }
}

/// URL APK boleh berupa URL https eksternal atau hasil unggahan dashboard.
pub fn validasi_apk_url(nilai: &str) -> AppResult<()> {
    if nilai.starts_with("https://") {
        return validasi_url_https(nilai, "URL APK");
    }
    if let Some(nama) = nilai.strip_prefix(APK_URL_PREFIX)
        && nama_apk_valid(nama)
    {
        return Ok(());
    }
    Err(AppError::Unprocessable(
        "URL APK harus diawali https:// atau berupa unggahan /api/v1/aplikasi/apk/<nama>.apk"
            .into(),
    ))
}

fn validasi_nama_versi(nilai: &str, label: &str) -> AppResult<()> {
    if nilai.is_empty() {
        return Err(AppError::Unprocessable(format!("{label} wajib diisi")));
    }
    if nilai.chars().count() > 40 {
        return Err(AppError::Unprocessable(format!(
            "{label} maksimal 40 karakter"
        )));
    }
    Ok(())
}

/// Validasi + normalisasi input kebijakan versi (selaras dengan constraint tabel).
pub fn validasi_kebijakan(
    platform: PlatformAplikasi,
    channel: KanalAplikasi,
    input: KebijakanInput,
) -> AppResult<KebijakanInput> {
    if !platform.kanal_cocok(channel) {
        return Err(AppError::Unprocessable(format!(
            "Kanal {} tidak berlaku untuk platform {}",
            channel.as_str(),
            platform.as_str()
        )));
    }
    if input.min_version_code < 1 {
        return Err(AppError::Unprocessable(
            "Versi minimum harus minimal 1".into(),
        ));
    }
    if input.latest_version_code < 1 {
        return Err(AppError::Unprocessable(
            "Versi terbaru harus minimal 1".into(),
        ));
    }
    if input.min_version_code > input.latest_version_code {
        return Err(AppError::Unprocessable(
            "Versi minimum tidak boleh lebih tinggi dari versi terbaru".into(),
        ));
    }

    let min_version_name = input.min_version_name.trim().to_string();
    let latest_version_name = input.latest_version_name.trim().to_string();
    validasi_nama_versi(&min_version_name, "Nama versi minimum")?;
    validasi_nama_versi(&latest_version_name, "Nama versi terbaru")?;

    let store_url = bersihkan(input.store_url);
    if let Some(url) = &store_url {
        validasi_url_https(url, "URL toko aplikasi")?;
    }

    let (apk_url, apk_sha256, apk_size_bytes) = if channel == KanalAplikasi::Apk {
        let apk_url = bersihkan(input.apk_url)
            .ok_or_else(|| AppError::Unprocessable("URL APK wajib diisi untuk kanal apk".into()))?;
        validasi_apk_url(&apk_url)?;

        let apk_sha256 = match bersihkan(input.apk_sha256) {
            Some(sha) => {
                let sha_kecil = sha.to_ascii_lowercase();
                if sha_kecil.len() != 64 || !sha_kecil.chars().all(|c| c.is_ascii_hexdigit()) {
                    return Err(AppError::Unprocessable(
                        "SHA-256 APK harus berupa 64 karakter heksadesimal".into(),
                    ));
                }
                Some(sha_kecil)
            }
            None => None,
        };
        if let Some(ukuran) = input.apk_size_bytes
            && ukuran <= 0
        {
            return Err(AppError::Unprocessable(
                "Ukuran APK harus lebih besar dari 0".into(),
            ));
        }
        (Some(apk_url), apk_sha256, input.apk_size_bytes)
    } else {
        (None, None, None)
    };

    let catatan_rilis = bersihkan(input.catatan_rilis);
    if let Some(teks) = &catatan_rilis
        && teks.chars().count() > 2000
    {
        return Err(AppError::Unprocessable(
            "Catatan rilis maksimal 2000 karakter".into(),
        ));
    }

    Ok(KebijakanInput {
        min_version_code: input.min_version_code,
        min_version_name,
        latest_version_code: input.latest_version_code,
        latest_version_name,
        store_url,
        apk_url,
        apk_sha256,
        apk_size_bytes,
        catatan_rilis,
        aktif: input.aktif,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderName, HeaderValue};

    fn header(nama: &'static str, nilai: &'static str) -> (HeaderName, HeaderValue) {
        (
            HeaderName::from_static(nama),
            HeaderValue::from_static(nilai),
        )
    }

    #[test]
    fn baca_header_membaca_platform_kanal_dan_versi() {
        let mut h = HeaderMap::new();
        for (nama, nilai) in [
            ("x-app-platform", "android"),
            ("x-app-channel", "apk"),
            ("x-app-version-code", "8"),
            ("x-app-version-name", "1.6.0"),
        ] {
            let (kunci, isi) = header(nama, nilai);
            h.insert(kunci, isi);
        }

        let info = baca_header(&h).unwrap().unwrap();
        assert_eq!(info.platform, PlatformAplikasi::Android);
        assert_eq!(info.channel, KanalAplikasi::Apk);
        assert_eq!(info.version_code, Some(8));
        assert_eq!(info.version_name.as_deref(), Some("1.6.0"));

        let mut ios = HeaderMap::new();
        let (_, v) = header("x-app-platform", "ios");
        ios.insert(HeaderName::from_static("x-app-platform"), v);
        let info = baca_header(&ios).unwrap().unwrap();
        assert_eq!(info.platform, PlatformAplikasi::Ios);
        assert_eq!(info.channel, KanalAplikasi::Appstore);
        assert_eq!(info.version_code, None);

        assert!(baca_header(&HeaderMap::new()).unwrap().is_none());

        let mut salah = HeaderMap::new();
        let (_, v) = header("x-app-platform", "android");
        salah.insert(HeaderName::from_static("x-app-platform"), v);
        let (_, v) = header("x-app-channel", "appstore");
        salah.insert(HeaderName::from_static("x-app-channel"), v);
        assert!(baca_header(&salah).is_err());
    }

    #[test]
    fn login_android_tanpa_header_dianggap_versi_nol() {
        let h = HeaderMap::new();
        let info = info_dari_login(&h, KanalLogin::Android, None, None, None)
            .unwrap()
            .unwrap();
        assert_eq!(info.platform, PlatformAplikasi::Android);
        assert_eq!(info.channel, KanalAplikasi::Play);
        assert_eq!(info.version_code, None);

        let info = info_dari_login(&h, KanalLogin::Ios, None, Some(4), Some("1.0.3"))
            .unwrap()
            .unwrap();
        assert_eq!(info.platform, PlatformAplikasi::Ios);
        assert_eq!(info.channel, KanalAplikasi::Appstore);
        assert_eq!(info.version_code, Some(4));
        assert_eq!(info.version_name.as_deref(), Some("1.0.3"));

        assert!(
            info_dari_login(&h, KanalLogin::Web, None, None, None)
                .unwrap()
                .is_none()
        );
        assert!(
            info_dari_login(&h, KanalLogin::PersonelWeb, None, None, None)
                .unwrap()
                .is_none()
        );
    }

    fn input_dasar() -> KebijakanInput {
        KebijakanInput {
            min_version_code: 8,
            min_version_name: "1.6.0".into(),
            latest_version_code: 8,
            latest_version_name: "1.6.0".into(),
            store_url: Some(
                "https://play.google.com/store/apps/details?id=id.jagradewata.siapbali".into(),
            ),
            apk_url: None,
            apk_sha256: None,
            apk_size_bytes: None,
            catatan_rilis: Some("  Perbaikan  ".into()),
            aktif: true,
        }
    }

    #[test]
    fn penegakan_dan_wajib_update_mengikuti_saklar_dan_versi() {
        assert!(!penegakan_aktif(false, true));
        assert!(penegakan_aktif(true, true));
        assert!(!penegakan_aktif(true, false));

        assert!(!wajib_update(false, Some(1), 8));
        assert!(wajib_update(true, Some(7), 8));
        assert!(!wajib_update(true, Some(8), 8));
        assert!(!wajib_update(true, Some(9), 8));
        // Middleware: header hilang dianggap versi 0.
        assert!(wajib_update(true, None, 8));
        assert!(!wajib_update(false, None, 8));

        // Endpoint publik: tanpa header tidak dipaksa update.
        assert!(!wajib_update_endpoint(true, None, 8));
        assert!(wajib_update_endpoint(true, Some(7), 8));
        assert!(!wajib_update_endpoint(true, Some(8), 8));
        assert!(!wajib_update_endpoint(false, Some(7), 8));
    }

    #[test]
    fn validasi_menerima_kebijakan_sah_dan_menormalkan_teks() {
        let hasil = validasi_kebijakan(
            PlatformAplikasi::Android,
            KanalAplikasi::Play,
            input_dasar(),
        )
        .expect("kebijakan sah");
        assert_eq!(hasil.min_version_name, "1.6.0");
        assert_eq!(hasil.catatan_rilis.as_deref(), Some("Perbaikan"));
    }

    #[test]
    fn validasi_menolak_min_lebih_besar_dari_latest_dan_angka_tidak_sah() {
        let mut input = input_dasar();
        input.min_version_code = 9;
        assert!(validasi_kebijakan(PlatformAplikasi::Android, KanalAplikasi::Play, input).is_err());

        let mut input = input_dasar();
        input.min_version_code = 0;
        assert!(validasi_kebijakan(PlatformAplikasi::Android, KanalAplikasi::Play, input).is_err());

        let mut input = input_dasar();
        input.latest_version_code = 0;
        assert!(validasi_kebijakan(PlatformAplikasi::Android, KanalAplikasi::Play, input).is_err());
    }

    #[test]
    fn validasi_menolak_platform_dan_kanal_tidak_cocok() {
        assert!(
            validasi_kebijakan(PlatformAplikasi::Ios, KanalAplikasi::Play, input_dasar()).is_err()
        );
        assert!(
            validasi_kebijakan(
                PlatformAplikasi::Android,
                KanalAplikasi::Appstore,
                input_dasar()
            )
            .is_err()
        );
    }

    #[test]
    fn validasi_apk_url_menerima_https_dan_unggahan() {
        assert!(validasi_apk_url("https://contoh.id/siap-bali.apk").is_ok());
        assert!(validasi_apk_url("/api/v1/aplikasi/apk/abc-1.6.0.apk").is_ok());
        assert!(validasi_apk_url("http://contoh.id/siap-bali.apk").is_err());
        assert!(validasi_apk_url("/api/v1/aplikasi/apk/../rahasia.apk").is_err());
        assert!(validasi_apk_url("/api/v1/aplikasi/apk/a/b.apk").is_err());
        assert!(validasi_apk_url("/api/v1/aplikasi/apk/bukan.txt").is_err());
    }

    #[test]
    fn nama_file_apk_aman_dan_validasi_traversal() {
        let nama = nama_file_apk_aman("siap bali 1.6.apk");
        assert_eq!(nama, "siap-bali-1.6.apk");
        assert!(nama_apk_valid(&nama));

        let traversal = nama_file_apk_aman("../../evil.exe");
        assert!(!traversal.contains('/'));
        assert!(!traversal.contains(".."));
        assert!(nama_apk_valid(&traversal));

        assert_eq!(nama_file_apk_aman(""), "siap-bali.apk");
        assert!(!nama_apk_valid("../x.apk"));
        assert!(!nama_apk_valid("x.txt"));
        assert!(!nama_apk_valid(""));
    }

    #[test]
    fn validasi_url_dan_sha_apk() {
        let mut input = input_dasar();
        input.store_url = Some("http://play.google.com".into());
        assert!(validasi_kebijakan(PlatformAplikasi::Android, KanalAplikasi::Play, input).is_err());

        // Kanal apk wajib apk_url https.
        let mut input = input_dasar();
        input.store_url = None;
        input.apk_url = None;
        assert!(validasi_kebijakan(PlatformAplikasi::Android, KanalAplikasi::Apk, input).is_err());

        let mut input = input_dasar();
        input.store_url = None;
        input.apk_url = Some("https://absensi.jagradewata.id/download/siap-bali-1.6.0.apk".into());
        input.apk_sha256 = Some("bukan-hex".into());
        assert!(validasi_kebijakan(PlatformAplikasi::Android, KanalAplikasi::Apk, input).is_err());

        let mut input = input_dasar();
        input.store_url = None;
        input.apk_url = Some("https://absensi.jagradewata.id/download/siap-bali-1.6.0.apk".into());
        input.apk_sha256 = Some("A".repeat(64));
        input.apk_size_bytes = Some(65_500_000);
        let hasil = validasi_kebijakan(PlatformAplikasi::Android, KanalAplikasi::Apk, input)
            .expect("apk sah");
        let sha_harap = "a".repeat(64);
        assert_eq!(hasil.apk_sha256.as_deref(), Some(sha_harap.as_str()));
        assert_eq!(hasil.apk_size_bytes, Some(65_500_000));

        // Unggahan dashboard: URL relatif ke route APK diterima.
        let mut input = input_dasar();
        input.store_url = None;
        input.apk_url = Some("/api/v1/aplikasi/apk/abc-1.6.0.apk".into());
        input.apk_sha256 = Some("b".repeat(64));
        input.apk_size_bytes = Some(1_000);
        assert!(validasi_kebijakan(PlatformAplikasi::Android, KanalAplikasi::Apk, input).is_ok());

        // Non-apk: field APK dibersihkan.
        let mut input = input_dasar();
        input.apk_url = Some("https://contoh.id/a.apk".into());
        input.apk_sha256 = Some("a".repeat(64));
        input.apk_size_bytes = Some(100);
        let hasil =
            validasi_kebijakan(PlatformAplikasi::Android, KanalAplikasi::Play, input).unwrap();
        assert_eq!(hasil.apk_url, None);
        assert_eq!(hasil.apk_sha256, None);
        assert_eq!(hasil.apk_size_bytes, None);
    }
}
