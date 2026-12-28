use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::{Multipart, Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header, header::SET_COOKIE};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::extractor::AuthUser;
use crate::auth::{self, jwt, password};
use crate::domain::enums::{
    AppRole, JenisAkun, KanalAplikasi, KanalLogin, PlatformAplikasi, SatkerLevel,
};
use crate::error::{AppError, AppResult};
use crate::repo::akses_web_personel;
use crate::repo::personel::{self, PersonelRow};
use crate::repo::personel_foto;
use crate::routes::personel::RoleScopeDto;
use crate::service::akses;
use crate::service::storage;
use crate::service::versi_aplikasi as versi;
use crate::service::waktu;
use crate::state::AppState;

/// Pangkat Polri dari terendah ke tertinggi (selaras dengan combobox dashboard).
const PANGKAT_POLRI: &[&str] = &[
    "BHARADA",
    "BHARATU",
    "BHARAKA",
    "ABRIPDA",
    "ABRIPTU",
    "ABRIPKA",
    "BRIPDA",
    "BRIPTU",
    "BRIGPOL",
    "BRIPKA",
    "AIPDA",
    "AIPTU",
    "IPDA",
    "IPTU",
    "AKP",
    "KOMPOL",
    "AKBP",
    "KOMBES POL",
    "BRIGJEN POL",
    "IRJEN POL",
    "KOMJEN POL",
    "JENDERAL POL",
];

/// Pangkat PNS/ASN dari golongan terendah (I/a) sampai tertinggi (IV/e).
const PANGKAT_ASN: &[&str] = &[
    "JURU MUDA (I/A)",
    "JURU MUDA TINGKAT I (I/B)",
    "JURU (I/C)",
    "JURU TINGKAT I (I/D)",
    "PENGATUR MUDA (II/A)",
    "PENGATUR MUDA TINGKAT I (II/B)",
    "PENGATUR (II/C)",
    "PENGATUR TINGKAT I (II/D)",
    "PENATA MUDA (III/A)",
    "PENATA MUDA TINGKAT I (III/B)",
    "PENATA (III/C)",
    "PENATA TINGKAT I (III/D)",
    "PEMBINA (IV/A)",
    "PEMBINA TINGKAT I (IV/B)",
    "PEMBINA UTAMA MUDA (IV/C)",
    "PEMBINA UTAMA MADYA (IV/D)",
    "PEMBINA UTAMA (IV/E)",
];

/// Pangkat PPPK dari golongan terendah (III) sampai tertinggi (IX).
const PANGKAT_PPPK: &[&str] = &["PPPK/III", "PPPK/V", "PPPK/VII", "PPPK/IX"];

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/refresh", post(refresh))
        .route("/logout", post(logout))
        .route("/me", get(me))
        .route("/profile", patch(update_profile))
        .route("/foto", post(upload_foto))
        .route("/foto/{id}", get(foto))
        .route("/change-password", post(change_password))
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    /// NRP untuk personel (termasuk pimpinan/atasan).
    pub nrp: Option<String>,
    /// Username untuk akun admin.
    pub username: Option<String>,
    pub password: String,
    pub device_id: Option<String>,
    /// `web` (default), `android`, `personel_web`, atau `ios`.
    pub client: Option<KanalLogin>,
    /// Identitas versi aplikasi opsional (kompatibel dengan klien yang belum
    /// mengirim header `X-App-*`).
    pub app_version_code: Option<i32>,
    pub app_version_name: Option<String>,
    pub app_channel: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UserDto {
    pub id: Uuid,
    pub nrp: Option<String>,
    pub username: Option<String>,
    pub jenis_akun: JenisAkun,
    pub nama: String,
    pub pangkat: String,
    pub jabatan: String,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub satker_level: SatkerLevel,
    pub roles: Vec<AppRole>,
    pub role_scopes: Vec<RoleScopeDto>,
    pub must_change_password: bool,
    pub atasan_id: Option<Uuid>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub foto_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user: UserDto,
}

/// Avatar memakai foto wajah (face match) pertama yang diunggah; bila belum ada,
/// fallback ke foto profil lama `personel.foto_path`.
async fn user_dto(
    state: &AppState,
    personel: &PersonelRow,
    roles: Vec<AppRole>,
    role_scopes: Vec<RoleScopeDto>,
) -> AppResult<UserDto> {
    let ada_foto = personel.foto_path.is_some()
        || personel_foto::pertama_path(&state.pool, personel.id)
            .await?
            .is_some();
    Ok(UserDto {
        id: personel.id,
        nrp: personel.nrp.clone(),
        username: personel.username.clone(),
        jenis_akun: personel.jenis_akun,
        nama: personel.nama.clone(),
        pangkat: personel.pangkat.clone(),
        jabatan: personel.jabatan.clone(),
        satker_id: personel.satker_id,
        satker_nama: personel.satker_nama.clone(),
        satker_level: personel.satker_level,
        roles,
        role_scopes,
        must_change_password: personel.must_change_password,
        atasan_id: personel.atasan_id,
        email: personel.email.clone(),
        phone: personel.phone.clone(),
        foto_url: ada_foto.then(|| format!("auth/foto/{}", personel.id)),
    })
}

fn with_cookie(mut response: Response, cookie: String) -> AppResult<Response> {
    let value = HeaderValue::from_str(&cookie)
        .map_err(|_| AppError::Internal("cookie tidak valid".into()))?;
    response.headers_mut().insert(SET_COOKIE, value);
    Ok(response)
}

fn with_cookies(mut response: Response, cookies: Vec<String>) -> AppResult<Response> {
    for cookie in cookies {
        let value = HeaderValue::from_str(&cookie)
            .map_err(|_| AppError::Internal("cookie tidak valid".into()))?;
        response.headers_mut().append(SET_COOKIE, value);
    }
    Ok(response)
}

fn nama_cookie_refresh(kanal: KanalLogin) -> &'static str {
    match kanal {
        KanalLogin::Robot => auth::ROBOT_REFRESH_COOKIE,
        _ => auth::REFRESH_COOKIE,
    }
}

async fn issue_session(
    state: &AppState,
    personel: &PersonelRow,
    roles: &[AppRole],
    device_id: Option<&str>,
    user_agent: Option<&str>,
    kanal: KanalLogin,
    info_versi: Option<&versi::InfoVersiHeader>,
) -> AppResult<(String, i64, String)> {
    let app_platform = info_versi.map(versi::InfoVersiHeader::platform_str);
    let app_channel = info_versi.map(versi::InfoVersiHeader::channel_str);
    let app_version_code = info_versi.and_then(|info| info.version_code);

    let (access_token, expires_in) = jwt::issue(
        jwt::TokenSubject {
            id: personel.id,
            nrp: personel.nrp.as_deref(),
            username: personel.username.as_deref(),
            jenis_akun: personel.jenis_akun,
            nama: &personel.nama,
            satker_id: personel.satker_id,
            satker_level: personel.satker_level,
            roles,
            kanal: Some(kanal),
            app_platform,
            app_channel,
            app_version_code,
        },
        &state.settings.jwt_secret,
        state.settings.access_token_ttl_minutes,
    )?;

    let refresh_raw = auth::generate_refresh_token();
    let expires_at = Utc::now() + Duration::days(state.settings.refresh_token_ttl_days);

    personel::create_refresh_token(
        &state.pool,
        personel.id,
        &auth::hash_token(&refresh_raw),
        device_id,
        user_agent,
        expires_at,
        Some(kanal.as_str()),
        app_platform,
        app_channel,
        app_version_code,
    )
    .await?;

    Ok((access_token, expires_in, refresh_raw))
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> AppResult<Response> {
    let identitas = req
        .username
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .or_else(|| req.nrp.as_deref().map(str::trim).filter(|v| !v.is_empty()));
    let Some(identitas) = identitas else {
        return Err(AppError::BadRequest(
            "Username/NRP dan password wajib diisi".into(),
        ));
    };
    if req.password.is_empty() {
        return Err(AppError::BadRequest(
            "Username/NRP dan password wajib diisi".into(),
        ));
    }

    let personel = personel::find_by_login(&state.pool, identitas)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Username/NRP atau password salah".into()))?;

    if !personel.is_active {
        return Err(AppError::Forbidden("Akun sudah dinonaktifkan".into()));
    }

    if !password::verify(&req.password, &personel.password_hash) {
        return Err(AppError::Unauthorized(
            "Username/NRP atau password salah".into(),
        ));
    }

    let kanal = req.client.unwrap_or_default();
    if !akses::kanal_login_diizinkan(personel.jenis_akun, kanal) {
        return Err(AppError::Forbidden(
            "Akun admin hanya dapat masuk melalui dashboard web".into(),
        ));
    }

    let roles = personel::roles(&state.pool, personel.id).await?;
    if roles.is_empty() {
        return Err(AppError::Forbidden("Akun belum memiliki peran".into()));
    }
    if matches!(kanal, KanalLogin::Robot) && !roles.contains(&AppRole::AdminSistem) {
        return Err(AppError::Forbidden(
            "Aplikasi Robot Absensi hanya dapat diakses superuser (admin sistem).".into(),
        ));
    }
    if matches!(kanal, KanalLogin::Web) && !akses::boleh_login_dashboard(&roles) {
        return Err(AppError::Forbidden(
            "Dashboard hanya untuk akun pimpinan dan admin. Personel dan atasan langsung menggunakan aplikasi Android atau iOS."
                .into(),
        ));
    }
    if matches!(kanal, KanalLogin::PersonelWeb) {
        let ada_di_allowlist = if state.settings.web_personel_allowlist_enabled {
            akses_web_personel::boleh_login(&state.pool, personel.id, waktu::hari_ini_wita())
                .await?
        } else {
            true
        };
        if !akses::web_personel_diizinkan(
            state.settings.web_personel_allowlist_enabled,
            ada_di_allowlist,
        ) {
            return Err(AppError::Forbidden(
                akses::PESAN_WEB_PERSONEL_DITOLAK.into(),
            ));
        }
    }
    let info_versi = versi::info_dari_login(
        &headers,
        kanal,
        req.app_channel.as_deref(),
        req.app_version_code,
        req.app_version_name.as_deref(),
    )?;
    if let Some(info) = &info_versi {
        versi::cek_atau_tolak(&state, info.platform, info.channel, info.version_code).await?;
    }

    let role_scopes = personel::role_scopes(&state.pool, personel.id).await?;

    let user_agent = headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.to_string());

    let (access_token, expires_in, refresh_raw) = issue_session(
        &state,
        &personel,
        &roles,
        req.device_id.as_deref(),
        user_agent.as_deref(),
        kanal,
        info_versi.as_ref(),
    )
    .await?;

    personel::touch_login(&state.pool, personel.id).await?;
    tracing::info!(
        identitas = %identitas,
        kanal = ?kanal,
        "login berhasil"
    );

    let cookie = auth::refresh_cookie_bernama(
        nama_cookie_refresh(kanal),
        &refresh_raw,
        state.settings.refresh_token_ttl_days * 86_400,
        state.settings.cookie_secure,
    );

    let body = LoginResponse {
        access_token,
        refresh_token: refresh_raw.clone(),
        token_type: "Bearer",
        expires_in,
        user: user_dto(
            &state,
            &personel,
            roles,
            role_scopes.into_iter().map(RoleScopeDto::from).collect(),
        )
        .await?,
    };

    with_cookie(Json(body).into_response(), cookie)
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
}

#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    /// Klien mobile mengirim refresh token lewat body; browser memakai cookie.
    pub refresh_token: Option<String>,
    /// Pilih cookie robot. Robot memakai cookie terpisah agar tidak menimpa dashboard.
    pub client: Option<KanalLogin>,
}

pub async fn refresh(
    State(state): State<AppState>,
    headers: HeaderMap,
    payload: Option<Json<RefreshRequest>>,
) -> AppResult<Response> {
    let (token_body, pakai_robot) = payload
        .map(|Json(body)| {
            (
                body.refresh_token.filter(|token| !token.is_empty()),
                body.client == Some(KanalLogin::Robot),
            )
        })
        .unwrap_or((None, false));
    let lewat_body = token_body.is_some();
    let raw = token_body
        .or_else(|| {
            auth::read_cookie(
                &headers,
                if pakai_robot {
                    auth::ROBOT_REFRESH_COOKIE
                } else {
                    auth::REFRESH_COOKIE
                },
            )
        })
        .ok_or_else(|| AppError::Unauthorized("Sesi tidak ditemukan".into()))?;

    let stored = personel::find_refresh_token(&state.pool, &auth::hash_token(&raw))
        .await?
        .ok_or_else(|| AppError::Unauthorized("Sesi tidak valid".into()))?;

    if stored.revoked_at.is_some() || stored.expires_at <= Utc::now() {
        return Err(AppError::Unauthorized("Sesi sudah berakhir".into()));
    }

    let personel = personel::active_personel(&state.pool, stored.personel_id).await?;
    let roles = personel::roles(&state.pool, personel.id).await?;

    // Cookie refresh dipakai dashboard web dan web personel; token lewat body dipakai Android.
    if !lewat_body && !akses::refresh_cookie_diizinkan(&roles, stored.device_id.as_deref()) {
        return Err(AppError::Forbidden(
            "Sesi web ini tidak diizinkan. Silakan login melalui aplikasi yang sesuai.".into(),
        ));
    }

    let mut kanal = stored.kanal.as_deref().and_then(KanalLogin::dari_str);
    if kanal.is_none() && stored.device_id.as_deref() == Some("web-personel") {
        kanal = Some(KanalLogin::PersonelWeb);
    }
    if kanal == Some(KanalLogin::PersonelWeb) && state.settings.web_personel_allowlist_enabled {
        let ada_di_allowlist =
            akses_web_personel::boleh_login(&state.pool, personel.id, waktu::hari_ini_wita())
                .await?;
        if !akses::web_personel_diizinkan(true, ada_di_allowlist) {
            personel::revoke_refresh_token(&state.pool, stored.id).await?;
            return Err(AppError::Forbidden(
                akses::PESAN_WEB_PERSONEL_DITOLAK.into(),
            ));
        }
    }

    // Identitas versi klien: header lebih utama, fallback ke data sesi tersimpan
    // atau kanal login (sesi lama sebelum kolom app_* ditambahkan).
    let info_header = versi::baca_header(&headers)?;
    let platform = match info_header.as_ref() {
        Some(info) => Some(info.platform),
        None => stored
            .app_platform
            .as_deref()
            .and_then(PlatformAplikasi::dari_str)
            .or(match kanal {
                Some(KanalLogin::Android) => Some(PlatformAplikasi::Android),
                Some(KanalLogin::Ios) => Some(PlatformAplikasi::Ios),
                _ => None,
            }),
    };
    let (app_platform, app_channel, app_version_code) = match platform {
        Some(p) => {
            let ch = info_header
                .as_ref()
                .map(|info| info.channel)
                .or_else(|| {
                    stored
                        .app_channel
                        .as_deref()
                        .and_then(KanalAplikasi::dari_str)
                })
                .filter(|k| p.kanal_cocok(*k))
                .unwrap_or_else(|| p.kanal_bawaan());
            let kode = info_header
                .as_ref()
                .and_then(|info| info.version_code)
                .or(stored.app_version_code);
            versi::cek_atau_tolak(&state, p, ch, kode).await?;
            (
                Some(p.as_str().to_string()),
                Some(ch.as_str().to_string()),
                kode,
            )
        }
        None => (
            stored.app_platform.clone(),
            stored.app_channel.clone(),
            stored.app_version_code,
        ),
    };

    let (access_token, expires_in) = jwt::issue(
        jwt::TokenSubject {
            id: personel.id,
            nrp: personel.nrp.as_deref(),
            username: personel.username.as_deref(),
            jenis_akun: personel.jenis_akun,
            nama: &personel.nama,
            satker_id: personel.satker_id,
            satker_level: personel.satker_level,
            roles: &roles,
            kanal,
            app_platform: app_platform.as_deref(),
            app_channel: app_channel.as_deref(),
            app_version_code,
        },
        &state.settings.jwt_secret,
        state.settings.access_token_ttl_minutes,
    )?;

    // Rotasi token: token lama dicabut, token baru diterbitkan dengan penanda perangkat yang sama
    // agar refresh cookie web personel tetap dikenali pada rotasi berikutnya.
    personel::revoke_refresh_token(&state.pool, stored.id).await?;
    let new_raw = auth::generate_refresh_token();
    personel::create_refresh_token(
        &state.pool,
        personel.id,
        &auth::hash_token(&new_raw),
        stored.device_id.as_deref(),
        None,
        Utc::now() + Duration::days(state.settings.refresh_token_ttl_days),
        kanal.map(KanalLogin::as_str),
        app_platform.as_deref(),
        app_channel.as_deref(),
        app_version_code,
    )
    .await?;

    let cookie = auth::refresh_cookie_bernama(
        nama_cookie_refresh(kanal.unwrap_or(if pakai_robot {
            KanalLogin::Robot
        } else {
            KanalLogin::Web
        })),
        &new_raw,
        state.settings.refresh_token_ttl_days * 86_400,
        state.settings.cookie_secure,
    );

    with_cookie(
        Json(TokenResponse {
            access_token,
            refresh_token: new_raw.clone(),
            token_type: "Bearer",
            expires_in,
        })
        .into_response(),
        cookie,
    )
}

pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> AppResult<Response> {
    for nama in [auth::REFRESH_COOKIE, auth::ROBOT_REFRESH_COOKIE] {
        if let Some(raw) = auth::read_cookie(&headers, nama)
            && let Some(stored) =
                personel::find_refresh_token(&state.pool, &auth::hash_token(&raw)).await?
        {
            personel::revoke_refresh_token(&state.pool, stored.id).await?;
        }
    }

    with_cookies(
        Json(serde_json::json!({ "message": "Berhasil keluar" })).into_response(),
        vec![
            auth::clear_refresh_cookie(),
            auth::clear_refresh_cookie_bernama(auth::ROBOT_REFRESH_COOKIE),
        ],
    )
}

pub async fn me(State(state): State<AppState>, user: AuthUser) -> AppResult<Json<UserDto>> {
    let personel = personel::active_personel(&state.pool, user.id()).await?;
    let roles = personel::roles(&state.pool, personel.id).await?;
    let role_scopes = personel::role_scopes(&state.pool, personel.id).await?;
    Ok(Json(
        user_dto(
            &state,
            &personel,
            roles,
            role_scopes.into_iter().map(RoleScopeDto::from).collect(),
        )
        .await?,
    ))
}

async fn user_json(state: &AppState, personel: &PersonelRow) -> AppResult<Json<UserDto>> {
    let roles = personel::roles(&state.pool, personel.id).await?;
    let role_scopes = personel::role_scopes(&state.pool, personel.id).await?;
    Ok(Json(
        user_dto(
            state,
            personel,
            roles,
            role_scopes.into_iter().map(RoleScopeDto::from).collect(),
        )
        .await?,
    ))
}

#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    pub nama: Option<String>,
    pub pangkat: Option<String>,
    pub jabatan: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
}

/// Personel memperbarui nama, pangkat, jabatan, telepon, dan email miliknya sendiri.
pub async fn update_profile(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<UpdateProfileRequest>,
) -> AppResult<Json<UserDto>> {
    let nama = req.nama.as_deref().map(str::trim).filter(|v| !v.is_empty());
    if let Some(nama) = nama {
        let panjang = nama.chars().count();
        if panjang < 3 {
            return Err(AppError::Unprocessable("Nama minimal 3 karakter".into()));
        }
        if panjang > 120 {
            return Err(AppError::Unprocessable("Nama maksimal 120 karakter".into()));
        }
    }

    let pangkat = req
        .pangkat
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    if let Some(pangkat) = pangkat
        && !PANGKAT_POLRI.contains(&pangkat)
        && !PANGKAT_ASN.contains(&pangkat)
        && !PANGKAT_PPPK.contains(&pangkat)
    {
        return Err(AppError::Unprocessable(
            "Pangkat tidak termasuk tingkatan Polri, ASN, atau PPPK".into(),
        ));
    }

    let jabatan = req
        .jabatan
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    if let Some(jabatan) = jabatan {
        let panjang = jabatan.chars().count();
        if panjang < 3 {
            return Err(AppError::Unprocessable("Jabatan minimal 3 karakter".into()));
        }
        if panjang > 120 {
            return Err(AppError::Unprocessable(
                "Jabatan maksimal 120 karakter".into(),
            ));
        }
    }

    let phone = req
        .phone
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    if let Some(phone) = phone {
        let valid = phone.chars().count() <= 30
            && phone
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ' ' | '(' | ')'));
        if !valid {
            return Err(AppError::Unprocessable("Nomor telepon tidak valid".into()));
        }
    }

    let email = req
        .email
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty());
    if let Some(email) = email
        && (!email.contains('@') || email.chars().count() > 120)
    {
        return Err(AppError::Unprocessable("Alamat email tidak valid".into()));
    }

    personel::update_profil(&state.pool, user.id(), nama, pangkat, jabatan, phone, email).await?;
    let personel = personel::active_personel(&state.pool, user.id()).await?;
    user_json(&state, &personel).await
}

/// Unggah foto profil manual (legacy; avatar kini mengikuti foto wajah pertama).
pub async fn upload_foto(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> AppResult<Json<UserDto>> {
    let mut bytes: Option<Vec<u8>> = None;

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|_| AppError::BadRequest("Formulir unggahan tidak valid".into()))?
    {
        if field.name() == Some("file") {
            bytes = Some(
                field
                    .bytes()
                    .await
                    .map_err(|_| AppError::BadRequest("berkas gagal dibaca".into()))?
                    .to_vec(),
            );
        } else {
            let _ = field.bytes().await;
        }
    }

    let bytes = bytes.ok_or_else(|| AppError::BadRequest("Berkas foto wajib diunggah".into()))?;
    if bytes.is_empty() {
        return Err(AppError::BadRequest("Berkas foto kosong".into()));
    }
    if bytes.len() > storage::MAX_FOTO_BYTES {
        return Err(AppError::PayloadTooLarge(
            "Ukuran foto maksimal 5 MB".into(),
        ));
    }

    let Some((ext, _mime)) = storage::deteksi_berkas(&bytes) else {
        return Err(AppError::Unprocessable(
            "Foto profil harus berformat JPG atau PNG".into(),
        ));
    };
    if ext != "jpg" && ext != "png" {
        return Err(AppError::Unprocessable(
            "Foto profil harus berformat JPG atau PNG".into(),
        ));
    }

    let personel = personel::active_personel(&state.pool, user.id()).await?;
    let key = format!("foto/{}/{}.{ext}", personel.id, Uuid::now_v7());
    state.storage.save(&key, &bytes).await?;

    if let Some(lama) = personel.foto_path.as_deref() {
        state.storage.remove(lama).await.ok();
    }
    personel::set_foto_path(&state.pool, personel.id, Some(&key)).await?;

    let personel = personel::active_personel(&state.pool, user.id()).await?;
    user_json(&state, &personel).await
}

/// Mengambil foto profil menurut id personel (wajib login).
pub async fn foto(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Response> {
    let personel = personel::find_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Foto profil tidak ditemukan".into()))?;
    let key = personel_foto::pertama_path(&state.pool, id)
        .await?
        .or(personel.foto_path)
        .ok_or_else(|| AppError::NotFound("Foto profil belum diunggah".into()))?;

    let bytes = state.storage.read(&key).await?;
    let mime = mime_guess::from_path(&key).first_or_octet_stream();

    let mut response = Response::new(Body::from(bytes));
    *response.status_mut() = StatusCode::OK;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(mime.as_ref())
            .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=300"),
    );
    Ok(response)
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub old_password: String,
    pub new_password: String,
}

pub async fn change_password(
    State(state): State<AppState>,
    user: AuthUser,
    Json(req): Json<ChangePasswordRequest>,
) -> AppResult<Response> {
    let personel = personel::active_personel(&state.pool, user.id()).await?;

    if !password::verify(&req.old_password, &personel.password_hash) {
        return Err(AppError::Unauthorized("Password lama salah".into()));
    }
    password::validate_strength(&req.new_password)?;

    let new_hash = password::hash(&req.new_password)?;
    personel::set_password(&state.pool, personel.id, &new_hash).await?;
    personel::revoke_all_refresh_tokens(&state.pool, personel.id).await?;

    with_cookie(
        Json(serde_json::json!({
            "message": "Password berhasil diubah, silakan login kembali"
        }))
        .into_response(),
        auth::clear_refresh_cookie(),
    )
}
