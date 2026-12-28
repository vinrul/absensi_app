use std::path::PathBuf;

/// Kebijakan server terhadap absensi/strong point yang terdeteksi memakai lokasi tiruan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MockLocationPolicy {
    /// Simpan data dan tandai `perlu_verifikasi` (default development).
    Flag,
    /// Tolak dengan HTTP 422 (disarankan untuk produksi).
    Reject,
}

impl MockLocationPolicy {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "flag" | "tandai" => Ok(Self::Flag),
            "reject" | "tolak" => Ok(Self::Reject),
            other => Err(format!(
                "APP__MOCK_LOCATION_POLICY tidak dikenal: {other} (gunakan flag|reject)"
            )),
        }
    }

    pub fn menolak(self, is_mock: bool) -> bool {
        matches!(self, Self::Reject) && is_mock
    }
}

/// Kebijakan face match selfie terhadap foto referensi personel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceMatchPolicy {
    /// Nonaktif (default; kompatibel dengan deployment lama).
    Off,
    /// Hitung skor & tandai `perlu_verifikasi` bila tidak cocok/ragu.
    Flag,
    /// Tolak absensi bila wajah tidak cocok atau verifikasi tidak tersedia.
    Reject,
}

impl FaceMatchPolicy {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "off" | "nonaktif" | "false" => Ok(Self::Off),
            "flag" | "tandai" => Ok(Self::Flag),
            "reject" | "tolak" => Ok(Self::Reject),
            other => Err(format!(
                "APP__FACE_MATCH_POLICY tidak dikenal: {other} (gunakan off|flag|reject)"
            )),
        }
    }

    pub fn aktif(self) -> bool {
        !matches!(self, Self::Off)
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub database_url: String,
    pub host: String,
    pub port: u16,
    pub jwt_secret: String,
    pub access_token_ttl_minutes: i64,
    pub refresh_token_ttl_days: i64,
    pub upload_dir: PathBuf,
    pub run_migrations: bool,
    pub cors_origins: Vec<String>,
    pub cookie_secure: bool,
    /// Hanya untuk development: mengaktifkan endpoint jam server palsu.
    pub allow_fake_time: bool,
    /// `flag` (tandai) atau `reject` (tolak) lokasi tiruan.
    pub mock_location_policy: MockLocationPolicy,
    /// Aktifkan pembatas laju per IP. Bisa dimatikan sementara lewat
    /// `APP__RATE_LIMIT_ENABLED=false`; default saat ini nonaktif.
    pub rate_limit_enabled: bool,
    /// Wajibkan metadata active liveness lulus pada absensi harian berstatus
    /// presensi (status yang wajib selfie). Default `false` untuk kompatibilitas
    /// aplikasi lama; set `true` lewat `APP__ABSENSI_REQUIRE_LIVENESS=true`.
    pub absensi_require_liveness: bool,
    /// Wajibkan selfie + metadata active liveness lulus pada check-in/check-out
    /// Strong Point. Default `false` untuk kompatibilitas aplikasi lama; set
    /// `true` lewat `APP__STRONG_POINT_REQUIRE_LIVENESS=true`.
    pub strong_point_require_liveness: bool,
    /// Aktifkan penjadwal pengingat Firebase Cloud Messaging.
    pub push_enabled: bool,
    /// Mode uji tanpa menghubungi FCM: pengingat tetap dicatat ke database.
    pub push_dry_run: bool,
    /// Selang penjadwal pengingat (detik). Default 300 detik (5 menit).
    pub push_interval_detik: u64,
    /// Project ID Firebase (opsional bila service account memuat `project_id`).
    pub fcm_project_id: Option<String>,
    /// Path berkas service account Firebase (rahasia, jangan di-commit).
    pub fcm_service_account_path: Option<PathBuf>,
    /// Kebijakan face match selfie (`off` | `flag` | `reject`).
    pub face_match_policy: FaceMatchPolicy,
    /// URL sidecar embedding wajah lokal (mis. http://127.0.0.1:7086).
    pub face_service_url: String,
    /// Nama model sidecar (default `buffalo_sc`), dipakai bila respons tidak menyebut model.
    pub face_model: String,
    /// Ambang cosine similarity untuk lulus face match.
    pub face_match_threshold: f64,
    /// Ambang minimal det_score SCRFD untuk foto referensi.
    pub face_min_det_score: f64,
    /// Ukuran minimal sisi wajah (piksel) untuk foto referensi.
    pub face_min_face_px: u32,
    /// Batasi login kanal web personel hanya untuk personel yang terdaftar di
    /// allowlist `akses_web_personel`. Default `false` (mode transisi).
    pub web_personel_allowlist_enabled: bool,
    /// Saklar utama penegakan versi minimum aplikasi Android/iOS (HTTP 426).
    /// Default `false` (mode rilis jembatan); set `true` setelah semua kanal
    /// memiliki rilis yang mengenali header versi dan menangani 426.
    pub version_gate_enabled: bool,
    /// Aktifkan penjadwal Robot Absensi (membuat rencana & absensi otomatis).
    pub robot_enabled: bool,
    /// Selang penjadwal Robot Absensi (detik). Default 30 detik, minimal 5 detik.
    pub robot_interval_detik: u64,
}

fn var(key: &str) -> Option<String> {
    std::env::var(format!("APP__{key}"))
        .ok()
        .filter(|v| !v.trim().is_empty())
}

fn parse_flag(value: Option<&str>, default: bool) -> bool {
    value.map(|v| v == "true" || v == "1").unwrap_or(default)
}

fn flag_var(key: &str, default: bool) -> bool {
    parse_flag(var(key).as_deref(), default)
}

impl Settings {
    pub fn from_env() -> Result<Self, String> {
        let database_url =
            var("DATABASE_URL").ok_or_else(|| "APP__DATABASE_URL wajib diisi".to_string())?;

        let jwt_secret =
            var("JWT_SECRET").ok_or_else(|| "APP__JWT_SECRET wajib diisi".to_string())?;
        if jwt_secret.len() < 32 {
            return Err("APP__JWT_SECRET minimal 32 karakter".to_string());
        }

        Ok(Self {
            database_url,
            host: var("HOST").unwrap_or_else(|| "127.0.0.1".into()),
            port: var("PORT")
                .map(|v| v.parse::<u16>())
                .transpose()
                .map_err(|_| "APP__PORT harus berupa angka".to_string())?
                .unwrap_or(8080),
            jwt_secret,
            access_token_ttl_minutes: var("ACCESS_TOKEN_TTL_MINUTES")
                .map(|v| v.parse::<i64>())
                .transpose()
                .map_err(|_| "APP__ACCESS_TOKEN_TTL_MINUTES tidak valid".to_string())?
                .unwrap_or(15),
            refresh_token_ttl_days: var("REFRESH_TOKEN_TTL_DAYS")
                .map(|v| v.parse::<i64>())
                .transpose()
                .map_err(|_| "APP__REFRESH_TOKEN_TTL_DAYS tidak valid".to_string())?
                .unwrap_or(30),
            upload_dir: PathBuf::from(var("UPLOAD_DIR").unwrap_or_else(|| "./data/uploads".into())),
            run_migrations: var("RUN_MIGRATIONS")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
            cors_origins: var("CORS_ORIGINS")
                .unwrap_or_else(|| "http://localhost:5173,http://localhost:8088".into())
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            cookie_secure: var("COOKIE_SECURE")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
            allow_fake_time: var("ALLOW_FAKE_TIME")
                .map(|v| v == "true" || v == "1")
                .unwrap_or(false),
            mock_location_policy: MockLocationPolicy::parse(
                &var("MOCK_LOCATION_POLICY").unwrap_or_else(|| "flag".into()),
            )?,
            rate_limit_enabled: flag_var("RATE_LIMIT_ENABLED", false),
            absensi_require_liveness: flag_var("ABSENSI_REQUIRE_LIVENESS", false),
            strong_point_require_liveness: flag_var("STRONG_POINT_REQUIRE_LIVENESS", false),
            push_enabled: flag_var("PUSH_ENABLED", false),
            push_dry_run: flag_var("PUSH_DRY_RUN", false),
            push_interval_detik: var("PUSH_INTERVAL_DETIK")
                .map(|v| v.parse::<u64>())
                .transpose()
                .map_err(|_| "APP__PUSH_INTERVAL_DETIK harus berupa angka".to_string())?
                .unwrap_or(300)
                .max(30),
            fcm_project_id: var("FCM_PROJECT_ID"),
            fcm_service_account_path: var("FCM_SERVICE_ACCOUNT_PATH").map(PathBuf::from),
            face_match_policy: FaceMatchPolicy::parse(
                &var("FACE_MATCH_POLICY").unwrap_or_else(|| "off".into()),
            )?,
            face_service_url: var("FACE_SERVICE_URL")
                .unwrap_or_else(|| "http://127.0.0.1:7086".into())
                .trim_end_matches('/')
                .to_string(),
            face_model: var("FACE_MODEL").unwrap_or_else(|| "buffalo_sc".into()),
            face_match_threshold: var("FACE_MATCH_THRESHOLD")
                .map(|v| v.parse::<f64>())
                .transpose()
                .map_err(|_| "APP__FACE_MATCH_THRESHOLD harus berupa angka".to_string())?
                .unwrap_or(0.45),
            face_min_det_score: var("FACE_MATCH_MIN_DET_SCORE")
                .map(|v| v.parse::<f64>())
                .transpose()
                .map_err(|_| "APP__FACE_MATCH_MIN_DET_SCORE harus berupa angka".to_string())?
                .unwrap_or(0.5),
            face_min_face_px: var("FACE_MATCH_MIN_FACE_PX")
                .map(|v| v.parse::<u32>())
                .transpose()
                .map_err(|_| "APP__FACE_MATCH_MIN_FACE_PX harus berupa angka".to_string())?
                .unwrap_or(80),
            web_personel_allowlist_enabled: flag_var("WEB_PERSONEL_ALLOWLIST_ENABLED", false),
            version_gate_enabled: flag_var("VERSION_GATE_ENABLED", false),
            robot_enabled: flag_var("ROBOT_ENABLED", true),
            robot_interval_detik: var("ROBOT_INTERVAL_DETIK")
                .map(|v| v.parse::<u64>())
                .transpose()
                .map_err(|_| "APP__ROBOT_INTERVAL_DETIK harus berupa angka".to_string())?
                .unwrap_or(30)
                .max(5),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{FaceMatchPolicy, MockLocationPolicy, parse_flag};

    #[test]
    fn flag_rate_limit_default_nonaktif() {
        assert!(!parse_flag(None, false));
        assert!(!parse_flag(Some("false"), false));
        assert!(!parse_flag(Some("0"), false));
        assert!(parse_flag(Some("true"), false));
        assert!(parse_flag(Some("1"), false));
    }

    #[test]
    fn policy_mock_default_dan_parsing() {
        assert_eq!(
            MockLocationPolicy::parse("flag"),
            Ok(MockLocationPolicy::Flag)
        );
        assert_eq!(
            MockLocationPolicy::parse("REJECT"),
            Ok(MockLocationPolicy::Reject)
        );
        assert!(MockLocationPolicy::parse("lain").is_err());
    }

    #[test]
    fn policy_mock_menolak_hanya_saat_reject() {
        assert!(!MockLocationPolicy::Flag.menolak(true));
        assert!(MockLocationPolicy::Reject.menolak(true));
        assert!(!MockLocationPolicy::Reject.menolak(false));
    }

    #[test]
    fn policy_face_match_parsing() {
        assert_eq!(FaceMatchPolicy::parse("off"), Ok(FaceMatchPolicy::Off));
        assert_eq!(FaceMatchPolicy::parse("FLAG"), Ok(FaceMatchPolicy::Flag));
        assert_eq!(
            FaceMatchPolicy::parse("reject"),
            Ok(FaceMatchPolicy::Reject)
        );
        assert!(FaceMatchPolicy::parse("lain").is_err());
        assert!(!FaceMatchPolicy::Off.aktif());
        assert!(FaceMatchPolicy::Flag.aktif());
    }
}
