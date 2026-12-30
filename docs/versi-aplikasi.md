# Pembaruan Wajib Aplikasi & Pengelolaan Versi Minimum

Dokumen rancangan dan catatan implementasi untuk memaksa personel memakai versi
Android/iOS terbaru, termasuk penanganan Android yang dipasang dari **APK sideload**
bukan Play Store. Pengelolaan versi dilakukan dari **dashboard web khusus superuser
(`admin_sistem`)**.

> **Status: sudah diimplementasikan (24 Desember 2026).**
> Backend: migrasi `0044_versi_aplikasi.sql` (tabel `versi_aplikasi` + kolom
> `app_platform/app_channel/app_version_code` di `refresh_token`), `repo/versi_aplikasi.rs`,
> `service/versi_aplikasi.rs`, `routes/versi_aplikasi.rs` (`GET /aplikasi/versi`,
> `GET /pengaturan/versi-aplikasi`, `PUT /pengaturan/versi-aplikasi/{platform}/{channel}`),
> middleware `middleware/versi.rs`, varian error 426 `AppError::UpgradeRequired`, klaim JWT
> `app_platform/app_channel/app_version_code`, serta env `APP__VERSION_GATE_ENABLED`
> (default `false`). Dashboard: halaman `/versi-aplikasi` (menu **Pengaturan → Versi
> Aplikasi**, khusus `admin_sistem`). Android **1.6.0 (versionCode 8)** dan iOS **1.0.3
> (build 4)** sudah mengirim header `X-App-*`, menangani HTTP 426 dengan layar blocking,
> dan kanal APK android mengunduh + memverifikasi SHA-256 sebelum memasang APK. Verifikasi:
> `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` **91 lulus**,
> `bun run check` + `bun run build` dashboard, `openapi-check` **136 path / 27 schema**,
> `gradlew :app:compileProduksiDebugKotlin` lulus. Dashboard juga menyediakan **unggah APK
> langsung** (`POST /pengaturan/versi-aplikasi/upload-apk`) yang menghitung SHA-256/ukuran dan
> mengisi URL otomatis; APK disajikan publik di `GET /api/v1/aplikasi/apk/{nama}` (Android
> me-resolve path relatif terhadap origin server). iOS rilis jembatan sudah dirilis sebagai
> **`1.0.2 (4)`** di App Store (30 Desember 2026; sebelumnya direncanakan `1.0.3 (4)`). Seed
> migrasi memakai versi yang sudah terpasang saat itu (Android 7/1.5.0, iOS 3/1.0.2);
> setelah rilis jembatan terpasang, superuser menaikkan versi lewat dashboard lalu menyalakan
> `APP__VERSION_GATE_ENABLED=true`.

## 1. Tujuan

- Server menjadi penentu versi minimum yang boleh dipakai; bukan hanya mengandalkan
  Play In-App Updates atau App Store.
- Personel dengan versi di bawah minimum ditolak saat **login**, **refresh token**,
  **absensi**, **absensi strong point**, dan **tracking**, dengan pesan yang jelas serta
  tautan/unduhan pembaruan.
- Superuser dapat menaikkan versi minimum dan versi terbaru dari dashboard tanpa
  deploy ulang backend.
- Menangani dua kanal Android secara terpisah:
  - `android_play`: aplikasi terpasang dari Google Play Store (Play In-App Updates).
  - `android_apk`: aplikasi terpasang dari berkas APK (tidak bisa memakai Play In-App
    Updates; memakai unduhan APK dari server).
- iOS (`ios_appstore`): hanya bisa diarahkan ke App Store; penolakan di server yang
  memaksa pembaruan.

## 2. Keputusan rancangan

1. **Perbandingan versi memakai angka build/versionCode**, bukan nama versi:
   - Android: `BuildConfig.VERSION_CODE` (contoh 7) dan `BuildConfig.VERSION_NAME`
     (contoh `1.5.0`).
   - iOS: `CFBundleVersion` (build number, contoh 3) dan `CFBundleShortVersionString`
     (contoh `1.0.2`).
2. **Kebijakan per platform + kanal** disimpan di database, bukan konstanta kode:
   - `android` / `play`
   - `android` / `apk`
   - `ios` / `appstore`
3. **Pemisahan `min` dan `latest`**:
   - `min_version_code` = batas keras; versi di bawah ini ditolak HTTP **426**.
   - `latest_version_code` = versi terbaru yang ditawarkan untuk pembaruan (informasi
     dan target unduhan). Bila ingin memaksa selalu versi terbaru, superuser mengisi
     `min_version_code = latest_version_code`.
   - Validasi: `min_version_code <= latest_version_code`.
4. **Hanya `admin_sistem` (superuser)** yang boleh melihat/mengubah kebijakan versi di
   dashboard dan endpoint pengelolaan. Role lain termasuk `admin_polda` ditolak 403 dan
   tidak melihat menunya.
5. **Semua perubahan wajib lewat `/api/v1`** agar tercatat audit middleware; perubahan
   kebijakan versi sebaiknya juga menyimpan `before/after` di `audit_log` karena
   berdampak langsung ke seluruh personel.
6. **Rilis jembatan (bridge release)** sebelum penegakan keras diaktifkan; lihat §9.
7. **Saklar utama on/off lewat environment**: `APP__VERSION_GATE_ENABLED` (default
   `false`). Selama `false`, backend **tidak menolak** request versi lama dan endpoint
   versi melaporkan `penegakan_aktif=false`; setelah semua versi (Play, APK, App Store)
   dirilis dan diverifikasi, developer/operator mengubah env menjadi `true` lalu restart
   backend. Detail di §6.5.

## 3. Kondisi saat ini (per 24 Desember 2026)

| Komponen | Status |
|---|---|
| Android | `InfoAplikasi.kt` mendeteksi kanal `play`/`apk` lewat `installSourceInfo`/`installerPackageName` dan mengirim header `X-App-*` di semua request (termasuk refresh & multipart). HTTP 426 memicu `PembaruanWajib` global + `LayarPembaruan` blocking: kanal `play` memakai Play In-App Updates/tautan Play Store; kanal `apk` mengunduh APK, verifikasi SHA-256, lalu membuka pemasang via FileProvider (`REQUEST_INSTALL_PACKAGES`). Versi kode kini **8 / 1.6.0** (rilis jembatan). |
| iOS | `ApiHeader` dinamis dari `CFBundleVersion`/`CFBundleShortVersionString` + `X-App-Platform: ios`, `X-App-Channel: appstore`; dikirim di `ApiClient` dan `TokenRefresher`. `StatusPembaruan` + `LayarPembaruanView` blocking menampilkan tombol **Buka App Store** tanpa tombol lanjut. `PembaruanAplikasi.swift` (lookup App Store) tetap sebagai peringatan dini. Versi rilis jembatan **1.0.2 (4)** (disetujui & dirilis di App Store 30 Des 2026; build ini juga berisi perbaikan izin 5.1.1(iv)). |
| Backend | Tabel `versi_aplikasi` (migrasi `0044`), endpoint publik `GET /aplikasi/versi`, endpoint superuser `GET/PUT /pengaturan/versi-aplikasi`, middleware 426 (allowlist `/waktu`, `/aplikasi/versi`, `/auth/login` ditangani handler, `/dev/*`), klaim JWT + kolom refresh token `app_*`, saklar `APP__VERSION_GATE_ENABLED` (default `false`). |
| Play Store | AAB release `versionCode 7 / versionName 1.5.0` sudah tersedia secara lokal; rilis berikutnya (jembatan) **8 / 1.6.0**. Pastikan rollout Play Console sudah 100% sebelum menaikkan minimum version. |
| App Store | Versi iOS terbaru **`1.0.2 (4)`** (rilis jembatan, disetujui & dirilis 30 Des 2026); pembaruan butuh review App Store dan tidak bisa dipasang diam-diam oleh aplikasi. |

## 4. Identitas versi & kanal di klien

### 4.1 Header wajib pada setiap request

Klien baru mengirim header berikut secara otomatis melalui interceptor HTTP
(Android `data/Api.kt`, iOS `ApiClient.swift` + `TokenRefresher.swift`):

| Header | Nilai | Contoh |
|---|---|---|
| `X-App-Platform` | `android` / `ios` | `android` |
| `X-App-Channel` | `play` / `apk` / `appstore` | `apk` |
| `X-App-Version-Code` | versionCode Android / CFBundleVersion iOS | `7` |
| `X-App-Version-Name` | versionName Android / CFBundleShortVersionString iOS | `1.5.0` |

Selain header, `POST /auth/login` dapat menerima field opsional `app_version_code`,
`app_version_name`, `app_channel` (kompatibel dengan klien lama), lalu nilainya
disimpan di klaim JWT dan baris `refresh_token` agar pengecekan tetap bisa dilakukan saat
refresh token.

### 4.2 Deteksi kanal Android

Di Android, gunakan `PackageManager.getInstallSourceInfo(packageName)` (API 30+) atau
`getInstallerPackageName` (fallback API lama):

- `installingPackageName == "com.android.vending"` → kanal `play`.
- Selain itu (`null`, browser, file manager, ADB) → kanal `apk`.

`PembaruanAplikasi.kt` hanya dijalankan untuk kanal `play`; kanal `apk` memakai layar
pembaruan sendiri yang mengunduh APK dari server.

### 4.3 Perbandingan versi

Backend membandingkan `version_code` sebagai bilangan bulat. Bila klien tidak mengirim
header versi, nilai dianggap `0` (di bawah minimum) ketika penegakan aktif. Header
`X-App-Version-Name` hanya untuk tampilan/pesan dan tidak dipakai untuk keputusan.

## 5. Model data usulan

Migrasi yang dipakai: `0044_versi_aplikasi.sql` (nomor 0042 terlewati; agar berurutan setelah
`0043_akses_web_personel.sql`). Isi tabel:

```sql
CREATE TABLE versi_aplikasi (
    id                  uuid PRIMARY KEY,
    platform            text NOT NULL CHECK (platform IN ('android', 'ios')),
    channel             text NOT NULL CHECK (channel IN ('play', 'apk', 'appstore')),
    min_version_code    integer NOT NULL CHECK (min_version_code >= 1),
    min_version_name    text NOT NULL,
    latest_version_code integer NOT NULL CHECK (latest_version_code >= 1),
    latest_version_name text NOT NULL,
    store_url           text,              -- Play Store / App Store
    apk_url             text,              -- khusus kanal apk (HTTPS)
    apk_sha256          text,              -- checksum SHA-256 APK (64 hex)
    apk_size_bytes      bigint,
    catatan_rilis       text,
    aktif               boolean NOT NULL DEFAULT true,
    diubah_oleh         uuid REFERENCES personel (id) ON DELETE SET NULL,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    UNIQUE (platform, channel),
    CHECK (min_version_code <= latest_version_code),
    CHECK (platform <> 'ios' OR channel = 'appstore'),
    CHECK (platform <> 'android' OR channel IN ('play', 'apk')),
    CHECK (channel <> 'apk' OR (apk_url IS NOT NULL AND apk_url <> ''))
);

CREATE TRIGGER versi_aplikasi_touch BEFORE UPDATE ON versi_aplikasi
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
```

Seed awal (disamakan dengan versi yang sudah terpasang saat rilis jembatan):

| platform | channel | min | latest | store_url |
|---|---|---|---|---|
| `android` | `play` | `7` / `1.5.0` | `7` / `1.5.0` | `https://play.google.com/store/apps/details?id=id.jagradewata.siapbali` |
| `android` | `apk` | `7` / `1.5.0` | `7` / `1.5.0` | — (`apk_url`, `apk_sha256` diisi saat rilis) |
| `ios` | `appstore` | `3` / `1.0.2` | `3` / `1.0.2` | `https://apps.apple.com/id/app/id6846654876` |

Catatan: nilai seed harus mengikuti versi yang benar-benar tersedia di toko/unduhan.
Jangan menetapkan `min` lebih tinggi dari versi yang sudah 100% tersedia.

## 6. Kontrak API usulan

### 6.1 Endpoint baca untuk klien (publik, tanpa cek versi)

`GET /api/v1/aplikasi/versi?platform=android&channel=apk`

Respons 200:

```json
{
  "platform": "android",
  "channel": "apk",
  "min_version_code": 8,
  "min_version_name": "1.6.0",
  "latest_version_code": 8,
  "latest_version_name": "1.6.0",
  "penegakan_aktif": true,
  "wajib_update": true,
  "store_url": null,
  "apk_url": "https://absensi.jagradewata.id/download/siap-bali-1.6.0.apk",
  "apk_sha256": "…64 hex…",
  "apk_size_bytes": 65500000,
  "catatan_rilis": "Perbaikan …"
}
```

- `penegakan_aktif` bernilai `true` hanya bila `APP__VERSION_GATE_ENABLED=true` **dan**
  kanal tersebut `aktif=true` di database. Saat `false`, klien baru tidak boleh
  memblokir diri sendiri meskipun versinya di bawah `min_version_code`.
- `wajib_update` dihitung server: `penegakan_aktif && version_code_klien <
  min_version_code` bila klien mengirim `X-App-Version-Code`; tanpa header, endpoint
  tetap mengembalikan kebijakan (klien yang membandingkan sendiri). `wajib_update`
  selalu `false` ketika `penegakan_aktif=false`.
- Endpoint ini masuk allowlist middleware versi dan tidak butuh login agar aplikasi bisa
  mengecek pembaruan sebelum login. Tidak memuat data sensitif.

### 6.2 Endpoint pengelolaan (khusus `admin_sistem`)

- `GET /api/v1/pengaturan/versi-aplikasi` — daftar semua kebijakan
  (`android/play`, `android/apk`, `ios/appstore`) + metadata `diubah_oleh`, `diubah_at`.
- `PUT /api/v1/pengaturan/versi-aplikasi/{platform}/{channel}` — ubah satu kebijakan:

```json
{
  "min_version_code": 8,
  "min_version_name": "1.6.0",
  "latest_version_code": 8,
  "latest_version_name": "1.6.0",
  "store_url": "https://play.google.com/store/apps/details?id=id.jagradewata.siapbali",
  "apk_url": null,
  "apk_sha256": null,
  "apk_size_bytes": null,
  "catatan_rilis": "Wajib perbarui: …",
  "aktif": true
}
```

Validasi 422: `min > latest`, `min < 1`, platform/channel tidak cocok, URL toko bukan
`https://`, `apk_url` bukan `https://` dan bukan path unggahan `/api/v1/aplikasi/apk/...`,
`apk_sha256` bukan 64 hex, kanal `apk` tanpa `apk_url`.

- **Unggah APK langsung (sudah diimplementasikan):** `POST /api/v1/pengaturan/versi-aplikasi/upload-apk`
  (multipart dengan field `file` atau `apk`, khusus superuser) menerima berkas `.apk` maks.
  **128 MB**, memeriksa magic ZIP/APK, menyimpannya ke `<APP__UPLOAD_DIR>/apk/<uuid>-<nama>.apk`,
  lalu menghitung SHA-256 dan ukuran di server. Respons `UploadApkHasil`:
  `{ apk_url, apk_sha256, apk_size_bytes, nama_file }`; `apk_url` berbentuk
  `/api/v1/aplikasi/apk/<nama>` dan langsung dapat diisikan ke kebijakan `android/apk`
  (klik **Simpan** di dashboard). Validasi `apk_url` menerima `https://...` atau path unggahan
  `/api/v1/aplikasi/apk/<nama>.apk`. Route publik `GET /api/v1/aplikasi/apk/{nama}` (tanpa
  login, di-allowlist middleware versi) menyajikan berkas dengan `Content-Type:
  application/vnd.android.package-archive`. Batas body: route unggah memakai
  `DefaultBodyLimit` 129 MB, route API lain tetap 64 MB; nginx VPS `client_max_body_size 130m`.

### 6.3 Respons penolakan HTTP 426

Semua penolakan versi memakai status **426 Upgrade Required** dengan bentuk:

```json
{
  "error": {
    "code": "app_update_required",
    "message": "Versi aplikasi Anda sudah tidak didukung. Silakan perbarui SIAP Bali ke versi 1.6.0.",
    "platform": "android",
    "channel": "apk",
    "min_version_code": 8,
    "min_version_name": "1.6.0",
    "store_url": null,
    "apk_url": "https://absensi.jagradewata.id/download/siap-bali-1.6.0.apk",
    "apk_sha256": "…64 hex…"
  }
}
```

Perlu varian error baru di `backend/src/error.rs` (atau respons khusus) karena
`AppError` saat ini hanya membawa `code` dan `message`; field tambahan dibutuhkan agar
klien baru bisa langsung menampilkan tombol toko/unduhan.

### 6.4 Middleware penegakan

Pasang middleware di `router.rs` (setelah/bersama audit) untuk `/api/v1`:

- **Allowlist** (tidak diperiksa versi): `/health`, `/waktu`,
  `/api/v1/aplikasi/versi`, dan `/api/v1/auth/login` (login tetap harus mengembalikan
  426 dari handler/middleware dengan payload lengkap; jangan menolak dengan 401/400
  biasa).
- Endpoint terautentikasi lain: `/auth/refresh`, `/absensi`, `/ph/absensi`, `/lokasi`,
  dan seluruh endpoint `/api/v1` lain diperiksa berdasarkan header atau klaim JWT.
- Penegakan efektif = `APP__VERSION_GATE_ENABLED=true` **AND** `versi_aplikasi.aktif=true`
  untuk platform/kanal tersebut. Bila salah satu `false`, pengecekan dilewati (mode rilis
  jembatan/nonaktif).
- Respons 426 memuat kebijakan platform/kanal yang cocok. Bila `X-App-Channel` kosong,
  gunakan default: Android → `play` (atau `apk` bila ditentukan kebijakan), iOS →
  `appstore`.
- Bandingkan `version_code` dari header/JWT dengan `min_version_code`. Bila header
  hilang dan penegakan aktif, anggap versi `0` → tolak 426.
- Endpoint pengelolaan `/pengaturan/versi-aplikasi` tetap mewajibkan
  `user.require_admin_global()` (superuser) dan tidak boleh diblokir oleh versi aplikasi
  dashboard web (dashboard web bukan aplikasi Android/iOS).
- Bila memakai cache (mis. TTL 10–30 detik) untuk membaca tabel kebijakan, pastikan
  perubahan dari dashboard langsung invalidasi cache agar penegakan segera berlaku.

### 6.5 Saklar on/off di environment

| Env | Default | Fungsi |
|---|---|---|
| `APP__VERSION_GATE_ENABLED` | `false` | Saklar utama penegakan versi di backend |

Aturan perilaku:

- **`false` (off / mode rilis jembatan)**:
  - Middleware tidak mengembalikan 426; login, refresh token, absensi, absensi strong
    point, tracking, dan endpoint lain berjalan normal untuk semua versi.
  - `GET /api/v1/aplikasi/versi` tetap bisa dibaca klien dan tetap mengembalikan
    `min_version_*`, `latest_version_*`, `store_url`, `apk_url`, tetapi
    `penegakan_aktif=false` dan `wajib_update=false`.
  - Klien baru boleh menampilkan informasi “versi baru tersedia” secara non-blocking
    berdasarkan `latest_version_code`, tetapi **tidak boleh** menampilkan layar blocking
    atau menghentikan absensi selama `penegakan_aktif=false`.
  - Header versi/kanal tetap dikirim klien dan sebaiknya dicatat (log/debug atau tabel
    monitoring opsional) agar operator bisa memantau sebaran versi sebelum menyalakan
    penegakan.
- **`true` (on)**:
  - Middleware memeriksa versi untuk semua request yang tidak ada di allowlist.
  - Penolakan 426 hanya berlaku pada platform/kanal yang barisnya `aktif=true`; kanal
    dengan `aktif=false` tetap dilewati sehingga satu kanal bisa disiapkan lebih dulu.
  - Header versi yang hilang dianggap versi `0` dan ditolak 426.
- Mengubah env memerlukan **restart proses backend** (dibaca lewat `Settings::from_env()`).
  Sebaliknya, saklar per kanal (`versi_aplikasi.aktif`) dan angka versi dapat diubah
  superuser dari dashboard tanpa restart (langsung berlaku).
- Urutan aktivasi yang disarankan: pastikan semua kanal (`android/play`, `android/apk`,
  `ios/appstore`) sudah memiliki rilis yang mengenal header versi + penanganan 426, isi
  `min/latest` di dashboard, baru set `APP__VERSION_GATE_ENABLED=true` lalu restart.
- **Kill switch darurat**: bila penegakan menyebabkan gangguan massal, set
  `APP__VERSION_GATE_ENABLED=false` dan restart backend; atau lebih cepat nonaktifkan
  kanal bermasalah lewat `aktif=false` di dashboard superuser tanpa restart.
- Variabel ini ditambahkan ke `Settings` (`version_gate_enabled`), `.env.example`,
  `deploy/docker-compose.yml`, dan `docs/deploy-vps.md` (default `false` di semua
  lingkungan; staging/produksi dinyalakan setelah rollout selesai).

## 7. Halaman dashboard (khusus superuser)

- Route baru: `/pengaturan/versi-aplikasi` (atau `/versi-aplikasi`), menu
  **Pengaturan → Versi Aplikasi**.
- Roles menu: hanya `['admin_sistem']`; `admin_polda` dan role lain tidak melihat menu.
  Tambahkan guard route di `+layout.svelte` agar role lain tidak bisa membuka URL
  langsung; backend tetap menolak 403 sebagai lapisan utama.
- Isi halaman:
  - Tiga kartu/baris: **Android — Play Store**, **Android — APK**, **iOS — App Store**.
  - Menampilkan versi minimum, versi terbaru, URL toko/APK, SHA-256 APK, ukuran APK,
    catatan rilis, status aktif, siapa/kapan terakhir mengubah.
  - Form edit per kanal dengan validasi yang sama seperti backend; peringatan keras
    sebelum menyimpan kenaikan versi minimum (mis. “Personel dengan versi di bawah
    1.6.0 akan langsung ditolak login dan absen.”).
  - Tombol **Simpan** memanggil `PUT /pengaturan/versi-aplikasi/{platform}/{channel}`;
    audit otomatis middleware mencatat perubahan.
  - Opsional: ringkasan jumlah perangkat/personel per versi (jika monitoring versi
    ditambahkan).
- Guard menu: superuser memiliki profil akses `penuh`; jangan menambahkan route ini ke
  allowlist `jalurSatker`.

## 8. Alur klien

### 8.1 Android — kanal Play Store (`android/play`)

1. Saat aplikasi dibuka, deteksi kanal = `play`; jalankan Play In-App Updates
   `IMMEDIATE` seperti `PembaruanAplikasi.kt` sekarang, lalu cek ulang di `onResume`.
2. Interceptor mengirim header `X-App-Platform: android`, `X-App-Channel: play`,
   `X-App-Version-Code`, `X-App-Version-Name`.
3. Bila user membatalkan update lalu login/absen, server membalas **426**. Versi
   Android berikutnya harus:
   - Menampilkan layar blocking “Perbarui Aplikasi” (tidak bisa ditutup).
   - Menampilkan versi terbaru/catatan rilis dan tombol **Perbarui di Play Store**.
   - Memicu ulang `AppUpdateManager` IMMEDIATE; bila gagal, buka URL Play Store.
   - Cek ulang versi saat `onResume`/jaringan kembali; setelah versi memenuhi syarat baru
     lanjut ke login/beranda.
4. **Penting Play Console**: jangan menaikkan `min_version_code` melebihi versi yang
   sudah tersedia 100% (bukan staged rollout). Jika rollout bertahap, sebagian user akan
   ditolak server padahal Play Store belum menawarkan update ke perangkatnya.
   Play In-App Updates juga tidak tersedia untuk APK sideload.

### 8.2 Android — kanal APK sideload (`android/apk`)

Aplikasi yang dipasang dari berkas APK (bukan Play Store) **tidak mendapat Play In-App
Updates**. Alurnya memakai server:

1. Deteksi kanal = `apk` dari `installSourceInfo`/`installerPackageName`; jangan panggil
   `AppUpdateManager` (tidak akan menemukan update).
2. Saat aplikasi dibuka dan saat akan login/absen (jika online), panggil
   `GET /api/v1/aplikasi/versi?platform=android&channel=apk` atau andalkan respons 426
   dari login/absensi.
3. Jika `versionCode < latest_version_code` (atau server membalas 426):
   - Tampilkan layar blocking “Perbarui Aplikasi” berisi versi target, ukuran, SHA-256,
     catatan rilis, dan tombol **Unduh APK Terbaru**.
   - Tombol membuka `apk_url` di browser/DownloadManager. Android tidak mengizinkan
     instalasi diam-diam; user tetap mengonfirmasi dialog instalasi sistem. Untuk
     pengalaman lebih baik, aplikasi dapat mengunduh APK via DownloadManager/HTTP ke
     cache lalu membuka installer melalui `FileProvider` + intent
     `application/vnd.android.package-archive` (butuh izin
     `REQUEST_INSTALL_PACKAGES`/“Install unknown apps” per aplikasi; tetap ada
     konfirmasi user).
   - Bila mengunduh di dalam aplikasi, verifikasi SHA-256 berkas terhadap `apk_sha256`
     sebelum membuka installer.
4. Setelah APK baru terpasang, buka aplikasi; header versi baru terkirim dan login/absen
   diizinkan.
5. **Penolakan server tetap berlaku**: meskipun user menutup layar update atau mencoba
   memakai versi lama, login/refresh/absensi tetap 426 sampai versi memenuhi minimum.
6. **Hosting APK**:
   - Cara utama: unggah APK langsung dari dashboard superuser → **Pengaturan → Versi Aplikasi**
     → kanal **Android — APK** → **Pilih & Unggah APK**. Server menyimpan berkas di
     `<APP__UPLOAD_DIR>/apk/`, menghitung SHA-256/ukuran, dan mengisi `apk_url` otomatis ke
     `/api/v1/aplikasi/apk/<nama>`; klik **Simpan** untuk menerapkan.
   - Alternatif manual: letakkan APK di VPS/nginx dengan HTTPS, mis.
     `https://absensi.jagradewata.id/download/siap-bali-1.6.0.apk`, lalu isi `apk_url`,
     `apk_sha256`, dan `apk_size_bytes` di dashboard.
   - Simpan minimal APK versi minimum yang masih berlaku; jangan hapus saat masih ada
     perangkat yang perlu update (berkas unggahan lama tidak dihapus otomatis).
7. **Tanda tangan APK & migrasi ke Play Store**:
   - Update APK di tempat hanya berhasil bila APK baru ditandatangani sertifikat yang
     sama dengan APK terpasang (`build-release.bat` memakai keystore yang sama → aman
     untuk kanal `apk`).
   - APK dari Play Store dapat ditandatangani ulang oleh **Play App Signing** dengan
     kunci berbeda dari upload key. Jangan mencampur instalasi Play dan sideload pada
     perangkat yang sama; pergantian sertifikat akan gagal
     `INSTALL_FAILED_UPDATE_INCOMPATIBLE` dan membutuhkan uninstall (data lokal/antrean
     offline hilang).
   - Rekomendasi jangka panjang: jadikan Play Store kanal utama. Bila tetap mendukung
     kanal `apk`, konsistenkan keystore APK dan sediakan kebijakan `android/apk`
     terpisah. Migrasi dari sideload ke Play: minta personel menyinkronkan antrean
     offline, uninstall APK lama, lalu pasang dari Play Store.
8. **Versi lama sideload yang belum kenal pembaruan**: sebelum rilis jembatan, aplikasi
   lama tidak mengirim header versi dan tidak bisa mengunduh APK otomatis. Distribusikan
   tautan APK rilis jembatan sekali lewat kanal komunikasi (grup/website), atau setelah
   penegakan aktif mereka akan mendapat error 426 saat login dan harus mengunduh APK
   terbaru secara manual.

### 8.3 iOS — kanal App Store (`ios/appstore`)

- iOS tidak mengizinkan aplikasi memasang pembaruan sendiri; tidak ada padanan Play
  In-App Updates.
- Pemeriksaan App Store yang sudah ada (`PembaruanAplikasi.swift` + lookup App Store)
  tetap dipertahankan sebagai peringatan dini.
- Interceptor mengirim header `X-App-Platform: ios`, `X-App-Channel: appstore`,
  `X-App-Version-Code` (`CFBundleVersion`), `X-App-Version-Name`
  (`CFBundleShortVersionString`). Perbaiki `ApiHeader.userAgent` agar tidak hardcode
  `1.0`.
- Saat server membalas 426, versi iOS berikutnya menampilkan layar blocking “Perbarui
  Aplikasi” dengan tombol **Buka App Store** (`trackViewUrl` dari server atau
  `itms-apps://apps.apple.com/id/app/id6846654876`), tanpa tombol lanjut. Setelah user
  memperbarui dan membuka ulang aplikasi, login/absensi kembali normal.
- Jangan menaikkan minimum iOS sebelum versi baru tersedia di App Store (termasuk
  memperhitungkan phased release).

### 8.4 Penanganan 426, sesi lama, dan antrean offline

- Klien baru wajib memiliki satu penangan 426 global di layer API: hentikan retry,
  hapus/abaikan token akses lokal, tampilkan layar pembaruan blocking, dan simpan
  konteks halaman agar setelah update pengguna bisa kembali.
- **Refresh token** juga harus mengirim header versi dan ditolak 426; jangan hanya
  memeriksa saat login. Sesi yang masih aktif dari versi lama harus berhenti bekerja
  paling lambat saat access token berikutnya/refresh.
- **Antrean offline absensi/strong point**: item yang dikirim dari versi lama akan
  mendapat 426. Versi baru harus menandai antrean sebagai “tertunda karena versi
  aplikasi” (bukan retry tanpa henti), menampilkan layar update, lalu mengirim ulang
  setelah update bila data masih valid. Informasikan bahwa memperbarui APK di tempat
  (tanpa uninstall) mempertahankan data/antrean; uninstall akan menghapusnya.
- Tracking `POST /lokasi` juga ditolak 426 agar versi lama tidak mengirim data.
- Dashboard web (admin) tidak terkena gerbang versi aplikasi.

## 9. Rollout bertahap (penting)

Karena aplikasi yang sudah terpasang saat ini belum mengirim versi dan belum menangani
426 dengan layar khusus:

1. **Tahap 0 — backend & dashboard**: migrasi tabel, endpoint publik baca kebijakan,
   endpoint superuser, halaman dashboard, middleware dalam mode **nonaktif/soft**
   (`APP__VERSION_GATE_ENABLED=false`, ditambah `aktif=false` per kanal bila perlu).
   Belum ada penolakan; cukup catat header/versi yang masuk bila memungkinkan.
2. **Tahap 1 — rilis jembatan Android & iOS** (env tetap `false`):
   - Kirim header versi/kanal di semua request.
   - Tangani 426 dengan layar blocking + tombol toko/unduh APK.
   - Android: deteksi kanal `play`/`apk`, kanal `apk` memakai unduhan APK; kanal `play`
     tetap Play In-App Updates IMMEDIATE.
   - iOS: tombol App Store.
   - Publikasikan ke Play Store, App Store, dan sediakan APK untuk pengguna sideload.
3. **Tahap 2 — aktifkan penegakan** setelah versi jembatan tersedia penuh di Play,
   APK, dan App Store:
   - Superuser mengisi `min_version_code` = versi jembatan (atau versi target) di
     dashboard untuk tiap kanal dan memastikan `aktif=true`.
   - Developer/operator set `APP__VERSION_GATE_ENABLED=true` di `deploy/.env`, lalu
     restart service backend.
   - Verifikasi dengan header versi lama/baru: versi lama → 426; versi baru → normal.
   - Aplikasi lama (tanpa header versi) dianggap versi 0 → 426 saat login/refresh/absen.
   - Pantau keluhan/adopsi; bila perlu beri masa tenggang dengan menahan `min` satu
     tingkat di bawah versi terbaru, lalu naikkan setelah mayoritas update.
4. **Tahap 3 — rilis berikutnya**:
   - Setiap rilis naikkan `versionCode`/build dan perbarui `latest_version_*`.
   - Naikkan `min_version_code` hanya setelah versi baru 100% tersedia di toko/kanal.
   - Bila kebijakan “selalu versi terbaru”, `min` disamakan dengan `latest` setiap
     rilis; bila tidak, naikkan `min` hanya untuk perubahan wajib/breaking.

## 10. Implementasi (file & langkah — sudah dikerjakan)

### Backend

- `backend/migrations/0044_versi_aplikasi.sql`: tabel `versi_aplikasi` + seed tiga kanal +
  kolom `refresh_token.app_platform/app_channel/app_version_code` (dengan CHECK).
- `backend/src/domain/enums.rs`: enum `PlatformAplikasi`
  (`android`/`ios`) dan `KanalAplikasi` (`play`/`apk`/`appstore`) bila ingin tipe kuat.
- `backend/src/repo/versi_aplikasi.rs`: `list`, `find(platform, channel)`, `upsert`.
- `backend/src/service/versi_aplikasi.rs`: validasi, pembacaan kebijakan, evaluasi
  `wajib_update`, opsi cache singkat + invalidasi saat update.
- `backend/src/routes/versi_aplikasi.rs`:
  - `GET /aplikasi/versi` dan `GET /aplikasi/apk/{nama}` (publik, allowlist middleware).
  - `GET /pengaturan/versi-aplikasi`, `PUT /pengaturan/versi-aplikasi/{platform}/{channel}`,
    dan `POST /pengaturan/versi-aplikasi/upload-apk` (superuser via `user.require_admin_global()`).
- `backend/src/config.rs`: tambah `version_gate_enabled` yang dibaca dari
  `APP__VERSION_GATE_ENABLED` (default `false`); dokumentasikan di `.env.example`,
  `deploy/docker-compose.yml`, dan `docs/deploy-vps.md`.
- `backend/src/error.rs`: varian `UpgradeRequired` (426) atau respons terstruktur dengan
  field tambahan; sesuaikan `IntoResponse`.
- `backend/src/middleware/versi.rs`: middleware gerbang versi; didaftarkan di `router.rs`
  di dalam audit (di luar rate-limit), dengan allowlist `/api/v1/waktu`,
  `/api/v1/aplikasi/versi`, `/api/v1/auth/login`, `/api/v1/dev/*`, serta pengecualian sesi
  non-mobile (JWT kanal web/personel_web) dan request tanpa header.
- `backend/src/routes/auth.rs`: baca header/field versi saat login, simpan di klaim JWT
  dan `refresh_token` (bila skema refresh ditambah kolom), cek 426 sebelum menerbitkan
  token; cek juga di `/auth/refresh`.
- `backend/src/router.rs`: nest route versi aplikasi; pastikan `/aplikasi/versi` berada
  di luar middleware versi.
- `backend/openapi.json`, `docs/PRD.md`, `docs/HANDOFF.md`, `docs/deploy-vps.md` (bila ada
  env baru).

### Dashboard

- `dashboard/src/lib/types.ts`: tipe `VersiAplikasi`, `PlatformAplikasi`,
  `KanalAplikasi`, `ErrorAppUpdate`.
- Route `dashboard/src/routes/(app)/versi-aplikasi/+page.svelte`: tiga kanal, form edit,
  validasi, konfirmasi peringatan, tombol simpan, dan unggah APK langsung pada kanal APK
  (mengisi `apk_url`, `apk_sha256`, `apk_size_bytes` otomatis); khusus `admin_sistem`.
- `dashboard/src/routes/(app)/+layout.svelte`: menu **Pengaturan → Versi Aplikasi**
  roles `['admin_sistem']`; guard route agar role lain diarahkan keluar.
- Halaman bisa menampilkan tautan salinan APK / riwayat audit.

### Android

- `app/build.gradle.kts`: tambahkan `BuildConfig.VERSION_CODE`/`VERSION_NAME` (sudah
  tersedia via BuildConfig) dan header di interceptor `data/Api.kt`.
- Deteksi kanal `play`/`apk` (`PackageManager`), kirim `X-App-Channel`.
- `PembaruanAplikasi.kt`: hanya untuk kanal `play`; tambahkan penanganan 426 → layar
  blocking + tombol Play Store.
- Kanal `apk`: layar blocking + unduh APK (DownloadManager/HTTP) + verifikasi SHA-256 +
  installer via FileProvider; manifest `REQUEST_INSTALL_PACKAGES` dan `FileProvider`,
  jalur file di `res/xml/`.
- `Api.kt`: penanganan global 426 (`app_update_required`), hentikan retry/antrean,
  simpan state pembaruan; jangan tampilkan error generik. `Api.urlAbsolut` me-resolve
  `apk_url` relatif `/api/v1/aplikasi/apk/...` dari unggahan dashboard terhadap origin server.

### iOS

- `ios/SiapBali/Core/API/Endpoint.swift`: `ApiHeader` dinamis dari `Bundle.main`
  (`CFBundleVersion`, `CFBundleShortVersionString`) + `X-App-Platform: ios`,
  `X-App-Channel: appstore`; kirim di `ApiClient.swift` dan `TokenRefresher.swift`.
- Layar blocking 426 + tombol buka App Store; integrasikan dengan `RootView`/
  `AppSession` agar tidak bisa ditutup.
- `PembaruanAplikasi.swift`: tetap cek App Store sebagai peringatan dini; pertimbangkan
  memakai endpoint `/aplikasi/versi` sebagai sumber kebijakan minimum.
- Tambah unit test `PembaruanAplikasi`/`ApiClient` untuk header dan 426 (belum bisa
  dikompilasi di Windows; jalankan di macOS).

### Dokumentasi

- Perbarui `docs/PRD.md` (FR baru atau perluasan FR-16/FR-20), `docs/play-store.md`
  (alur update Play + kanal APK), `backend/openapi.json`, dan `docs/HANDOFF.md`.

## 11. Pengujian yang disiapkan

- Sudah berjalan otomatis: unit test `domain::enums::platform_dan_kanal_aplikasi_bolak_balik`,
  `service::versi_aplikasi::*` (validasi `min <= latest`, platform/kanal, URL HTTPS, SHA-256,
  `wajib_update`/`penegakan_aktif` versi lama/baru/header hilang), parsing header & fallback login,
  allowlist middleware, validasi `apk_url` unggahan & sanitasi nama berkas APK,
  `routes::versi_aplikasi::*`; total `cargo test` **91 lulus**, `cargo fmt --check`,
  `cargo clippy --all-targets -- -D warnings`, `cd dashboard; bun run check` + `bun run build`,
  `bun tools/uji/openapi-check.js` **136 path / 27 schema**,
  `gradlew :app:compileProduksiDebugKotlin` lulus. Test iOS (header versi, 426, refresh 426)
  sudah ditambahkan di `ApiClientTests` tetapi belum dijalankan di Windows.
- Masih perlu diuji manual/e2e (API DB uji + perangkat):
- Backend unit: validasi `min <= latest`, platform/kanal, URL HTTPS, SHA-256; evaluasi
  `wajib_update`/`penegakan_aktif` untuk versi lama/baru/header hilang dan kondisi env
  on/off.
- Env off: semua request versi lama/hilang tetap sukses (tidak 426), endpoint versi
  mengembalikan `penegakan_aktif=false` dan `wajib_update=false`.
- Env on: request versi lama/hilang ditolak 426; kanal dengan `aktif=false` tetap lolos.
- API dengan curl/Postman:
  - Unggah APK (`POST /pengaturan/versi-aplikasi/upload-apk` multipart `file`): superuser 200
    + `apk_url`/`apk_sha256`/`apk_size_bytes`, non-superuser 403, non-APK 422, >128 MB 413;
    `GET /api/v1/aplikasi/apk/{nama}` 200 dengan `Content-Type:
    application/vnd.android.package-archive` tanpa login; APK bisa diunduh Android & dipasang.
  - Header versi lama → 426 pada login, refresh, `POST /absensi`, `POST /ph/absensi`,
    `POST /lokasi`.
  - Header versi baru → 200/201 normal.
  - Header hilang → 426 saat penegakan aktif.
  - `/api/v1/aplikasi/versi` dan `/api/v1/waktu` tetap dapat diakses tanpa header.
  - Dashboard web superuser tidak terkena 426.
- RBAC dashboard/API: `admin_sistem` bisa GET/PUT; `admin_polda`, admin satker, pimpinan,
  personel → 403; menu hanya tampil untuk superuser.
- Audit log mencatat `PUT /api/v1/pengaturan/versi-aplikasi/...`.
- Android:
  - Emulator/HP dengan Play Store: batalkan update → login/absen 426 → layar blocking
    → update Play.
  - APK sideload: build `app-produksi-release.apk` versi lama, pasang manual, ubah
    `min_version_code` di dashboard, buka app → 426/layar update → unduh APK → install →
    login normal. Uji juga checksum salah dan signature berbeda.
  - Antrean offline: buat absensi offline di versi lama, kirim setelah `min` naik → 426
    dan antrean tidak retry berulang.
- iOS (di macOS): header versi terkirim, 426 menampilkan layar blocking, tombol membuka
  App Store, update dari App Store lalu login normal.

## 12. Risiko & keputusan yang perlu dikonfirmasi

1. **Kanal Android resmi**: Play Store saja, APK saja, atau dua-duanya dengan kebijakan
   terpisah. Rekomendasi: Play Store utama + kanal `apk` didukung selama masih ada
   personel lapangan yang memasang dari berkas.
2. **Rollout Play/App Store**: jangan naikkan `min` melebihi versi yang sudah 100%
   tersedia. Untuk iOS, perhitungkan review dan phased release.
3. **Tanda tangan APK vs Play App Signing**: pastikan APK kanal `apk` ditandatangani
   konsisten; migrasi ke Play membutuhkan uninstall bila sertifikat berbeda (antrean
   offline hilang).
4. **APK hosting**: sudah diselesaikan dengan unggah langsung dari dashboard (route unggah
   berbatas 129 MB, route API lain tetap 64 MB; siapkan nginx `client_max_body_size 130m`).
   Berkas lama tidak dihapus otomatis; bersihkan manual bila versi lama sudah tidak dipakai.
   Alternatif URL `https://` eksternal tetap didukung.
5. **Kebijakan “selalu terbaru”**: memaksa update setiap rilis menambah risiko personel
   lapangan tertahan saat sinyal lemah/review toko tertunda. Minimal pertahankan
   `min` dan `latest` terpisah, lalu superuser memutuskan kapan `min` dinaikkan.
6. **Aplikasi lama tanpa header versi**: perlu rilis jembatan atau komunikasi manual
   tautan APK; jangan aktifkan penegakan (`APP__VERSION_GATE_ENABLED=true`) sebelum jalur
   update untuk ketiga kanal siap.
7. **Kebutuhan restart saat mengubah env**: `APP__VERSION_GATE_ENABLED` hanya berubah
   setelah backend di-restart. Untuk mematikan sementara tanpa restart, gunakan
   `aktif=false` per kanal di dashboard superuser.
8. **Izin `REQUEST_INSTALL_PACKAGES` di Play Store**: fitur unduh APK kanal sideload
   memakai izin ini dan membuka pemasang via `FileProvider`. Google Play membatasi izin
   ini; siapkan deklarasi di **App content → Request install packages** (teks ada di
   [`play-store-permissions.md`](play-store-permissions.md) §6). Bila reviewer menolak,
   fallback aman: arahkan tombol ke `apk_url` di browser tanpa mengunduh di dalam
   aplikasi. Kanal Play Store tidak memakai izin ini (memakai Play In-App Updates).
