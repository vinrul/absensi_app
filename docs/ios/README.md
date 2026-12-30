# Handoff — Aplikasi iOS SIAP Bali (SwiftUI)

> **Status:** Tahap 5 selesai (13 Desember 2026): alur absensi lengkap
> (status → QR → lokasi/radius → selfie → kirim), QR titik/apel, Strong Point,
> antrean offline dengan hapus per item, profil (ubah data/foto wajah/password/logout),
> serta riwayat absensi + strong point. **21–22 Desember 2026:** deployment target
> diturunkan ke **iOS 16.0**, panduan oval selfie, foto profil dari gambar wajah,
> perbaikan resize foto, dan 94 unit test lulus di simulator iPhone 15 Pro iOS 17.2;
> build `1.0.1 (2)` diunggah ke App Store Connect 22 Desember 2026 pukul 10.01 WITA
> (delivery `886358d4-b001-4499-be90-605485a22253`, status `PROCESSING`).
> Dokumen ini adalah sumber kebenaran untuk agent yang mengerjakan aplikasi iOS di
> MacBook Air.
>
> **Baca juga:** [`../../AGENTS.md`](../../AGENTS.md), [`../HANDOFF.md`](../HANDOFF.md),
> [`../PRD.md`](../PRD.md), [`../CHECKLIST.md`](../CHECKLIST.md), [`../selfie.md`](../selfie.md),
> [`../fake-gps.md`](../fake-gps.md), [`../deploy-vps.md`](../deploy-vps.md).

## 1. Keputusan yang sudah disepakati

| Hal | Keputusan |
|---|---|
| Platform | **iOS native, SwiftUI** (bukan Compose Multiplatform, bukan wrapper web) |
| Distribusi | **Unlisted App Store** (tautan langsung, tidak muncul di pencarian) |
| Perangkat pengembangan | **MacBook Air M1** + iPhone fisik untuk uji kamera/GPS/QR |
| Repo | Mono-repo yang sama; aplikasi iOS di folder `ios/` |
| Backend | Memakai API yang sama (`/api/v1`), tanpa backend terpisah |
| Background tracking | **Tidak wajib di v1**; arsitektur disiapkan agar bisa ditambah nanti |
| Bahasa | UI, pesan error, komentar, dan dokumentasi **Bahasa Indonesia** |
| Target minimum | **iOS 16+** (turun dari iOS 17; UI memakai `ObservableObject`/`@Published` dan `MKMapView` agar tetap kompatibel) |
| Perangkat | iPhone saja, portrait |
| Bundle ID | `id.jagradewata.siapbali` — cek ketersediaan di Apple Developer/App Store Connect; jika bentrok, pakai `id.jagradewata.siapbali.ios` |
| Nama tampilan | **SIAP Bali** |
| Logo | `personel/static/siap_bali_rev.png` untuk login/header; ikon App Store 1024×1024 tanpa alpha |

**Prinsip:** jangan mengubah Android, web personel, atau backend kecuali untuk menambah
kanal login `ios` (lihat §7.1). Semua keputusan UI/UX mengikuti Android dan web personel
yang sudah berjalan.

## 2. Konteks proyek

SIAP Bali adalah aplikasi absensi dan strong point personel Polda Bali.

| Folder | Isi | Teknologi |
|---|---|---|
| `backend/` | REST API, auth, geofencing, penilaian | Rust (axum, sqlx, PostgreSQL) |
| `dashboard/` | Dashboard admin & pimpinan | SvelteKit SPA |
| `personel/` | Web personel & atasan | SvelteKit SPA, Tailwind, Leaflet |
| `android/` | Aplikasi personel | Kotlin, Jetpack Compose |
| `ios/` | **Aplikasi iOS (Tahap 5: absensi, Strong Point, profil, riwayat)** | Swift, SwiftUI, XcodeGen |

Backend produksi: `https://absensi.jagradewata.id/api/v1/`.

### 2.1 Status saat ini

- **Android** sudah lengkap: login, wizard izin, beranda, absensi (status → scan QR →
  lokasi → selfie → kirim), strong point, riwayat, profil, antrean offline, deteksi
  fake GPS, pengingat lokal. AAB siap unggah 1.5.0 (versionCode 7).
- **Web personel** sudah lengkap: alur yang sama (status → scan QR → GPS → selfie →
  kirim), strong point, antrean offline, branding SIAP Bali.
- **Backend** sudah menyediakan seluruh endpoint yang dibutuhkan Android/web,
  termasuk kanal login `client=ios` untuk aplikasi iOS.
- **iOS** sudah mencapai Tahap 5: login `client=ios`, `device_id=ios-<UUID>` stabil,
  token di Keychain, `must_change_password`, wizard izin, Beranda dengan jam server WITA,
  alur absensi (status → QR → lokasi/radius → selfie → kirim), QR titik/apel,
  Strong Point, antrean offline (termasuk hapus per item), profil (ubah data/foto wajah/
  ganti password/logout), dan riwayat absensi + strong point. Selfie dipotong ke area
  wajah lalu diperkecil ke maksimal 640 px JPEG; ikon aplikasi memakai `siap_bali_rev.png`
  tanpa alpha. 94 unit test lulus pada build target iOS 16.0 (22 Desember 2026).
- **Uji perangkat:** simulator iPhone 15 Pro iOS 17.2 lulus build/test dengan deployment target 16.0 (runtime iOS 16 belum terpasang); build Debug
  terbaru sudah terpasang dan berjalan di **iPhone 13 fisik**. Mode gelap dipaksa
  `Light` agar teks input tetap terbaca. Kamera, QR, dan GPS perlu uji manual lanjutan.
- **App Review:** archive Release + export IPA App Store sukses. App record **SIAP Bali**
  (ID `6846654876`) memakai bundle ID `id.jagradewata.siapbali`. Build `1.0.0 (1)`
  diunggah 13 Desember 2026 pukul 15.42 WITA (delivery `81529fe9-c55f-4af3-893f-363bf7d189ec`),
  lalu disubmit ke App Review pukul 17.37 WITA dengan release method **manual**. Build
  `1.0.1 (2)` diunggah 22 Desember 2026 pukul 10.01 WITA (delivery
  `886358d4-b001-4499-be90-605485a22253`), build `1.0.2 (3)` diunggah 23 Desember 2026
  pukul 20.50 WITA (delivery `91300a59-e528-4191-85e3-0e1bcbcaa1de`). Build `1.0.2 (3)`
  **ditolak App Review 28 Desember 2026** (Guideline 5.1.1(iv): tombol kustom "Izinkan" pada
  wizard izin sebelum dialog izin sistem). Perbaikan
  ada di `1.0.2 (4)` (`ios/project.yml`, resubmission versi 1.0.2): wizard memakai tombol
  netral **Lanjut** yang memicu dialog izin iOS; `SiapBali.xcodeproj` diregenerasi
  `xcodegen generate`; build simulator + **102 unit test lulus** di simulator iPhone 15 Pro
  iOS 17.2 (29 Desember 2026). Build `1.0.3 (4)` sempat diunggah 29 Desember 2026 06.46 WITA
  (delivery `0a5ceab1-9a24-424b-8d8f-0152c0d55140`) tetapi tidak dipakai; **build
  `1.0.2 (4)` diunggah 29 Desember 2026 pukul 07.04 WITA** (delivery
  `ed398ef4-efba-4906-94a9-7f5f9fd4751e`, status `PROCESSING`) dan disubmit ulang lewat
  **Update Review** di halaman versi 1.0.2; **disetujui Apple dan dirilis di App Store
  30 Desember 2026**. Build `1.0.2 (4)` sudah membawa gerbang versi minimum di klien;
  penegakan server (`APP__VERSION_GATE_ENABLED`) diatur terpisah di `docs/versi-aplikasi.md`.
  Runbook, draft balasan, dan checklist ada di [`app-store.md`](app-store.md); metadata siap salin:
  [`app-store-metadata.md`](app-store-metadata.md).
- **Akun uji VPS `99999991`** memiliki `must_change_password=true`, sehingga login dari
  aplikasi berhenti di layar Ganti Password. Password diminta ke admin satker dan tidak
  disimpan di repo. Akun demo App Review adalah `99999992`; password diisi langsung di
  App Store Connect.
- Rate limit API sedang **dinonaktifkan** (`APP__RATE_LIMIT_ENABLED=false`).

## 3. Alur bisnis yang harus ditiru

### 3.1 Alur absensi Android (referensi utama)

```
Beranda
  → tombol Absensi / Check-out
  → GET /absensi/konteks
      aksi = selesai   → pesan "sudah lengkap"
      aksi = checkout  → status terkunci; DK → Scan QR, lainnya → Lokasi
      aksi = checkin   → Pilih Status
  → (Dinas Kantor) Scan QR titik dinas/apel
  → Validasi Lokasi GPS
  → Selfie
  → Kirim / simpan offline
```

- **Check-in**: pengguna memilih status lebih dulu.
- **Check-out**: status dikunci dari check-in yang masih terbuka; pengguna tidak memilih
  status lagi.
- **Dinas Kantor**: wajib scan QR (titik dinas atau titik apel) **sebelum** lokasi.
- **Apel**: hanya untuk check-in; check-out wajib QR titik dinas.
- **Status lain**: langsung ke lokasi (tanpa QR).
- **Cuti/Izin/Sakit**: lokasi dan selfie tidak wajib; sekali sehari, tanpa check-out.
- **PH**: bukan lewat `POST /absensi`; gunakan menu Strong Point (`/ph/absensi`).

### 3.2 Alur web personel (referensi UX)

`personel/src/routes/(app)/absensi/+page.svelte` memakai urutan:

```
Pilih Status → (Scan QR jika Dinas Kantor) → Validasi Lokasi → Selfie → Kirim
```

Web dan Android sudah memakai aturan server yang sama. Untuk iOS, ikuti Android karena
targetnya aplikasi native.

## 4. Lingkungan kerja

### 4.1 MacBook Air M1

1. Install **Xcode** terbaru yang didukung macOS di mesin tersebut (App Store).
2. Buka Xcode sekali, setujui license, install additional components.
3. Masuk dengan **Apple ID** yang terdaftar di Apple Developer Program.
4. Pastikan `xcodebuild` tersedia:
   ```bash
   xcodebuild -version
   xcode-select -p
   ```
5. Clone repo:
   ```bash
   git clone https://github.com/vinrul/absensi_app.git
   cd absensi_app
   ```
6. Folder iOS dibuat di `ios/` pada repo yang sama.

Kondisi mesin saat ini (13 Desember 2026):

- macOS 26.7.3 (25G342), MacBook Air M1, 8 GB RAM.
- Xcode 27.2 (27B52), Swift 6.4.2, iOS SDK 27.2.
- Runtime simulator iOS 17.2 dan iOS 27.2; build/test memakai iPhone 15 Pro (iOS 17.2).
  Runtime iOS 16 belum terpasang; untuk uji runtime iOS 16 perlu unduh runtime tersebut
  atau gunakan perangkat fisik iOS 16.
- Project digenerate dengan **XcodeGen 2.49.1** dari `ios/project.yml`.

### 4.2 iPhone fisik

- Diperlukan untuk menguji kamera, QR, GPS, dan selfie. Simulator tidak bisa menguji
  kamera/QR secara realistis.
- Aktifkan **Developer Mode** di iPhone (Settings → Privacy & Security → Developer Mode).
- Percayai sertifikat developer di Settings → General → VPN & Device Management.

### 4.3 Backend pengujian

**Default build Debug/Staging: server staging** (`https://absensi-staging.vinrul.my.id/api/v1/`).
Build **Release produksi** (scheme `SiapBali`, `ios/build-release.sh`) memakai
`https://absensi.jagradewata.id/api/v1/`. Scheme `SiapBaliStaging` dipakai untuk archive/uji
staging; scheme `SiapBaliVps` memakai configuration `Release` sehingga UI test VPS tetap
mengarah ke produksi.

- Akun uji produksi (untuk scheme `SiapBaliVps`/Release): NRP/username `99999991`
  (login iOS memakai `client: "ios"`). Password diminta ke admin satker dan **tidak
disimpan di repo**. Akun ini memiliki `must_change_password=true`; aplikasi akan membuka
layar Ganti Password sebelum Beranda. Jangan mengganti password akun peninjau Play Store
tanpa izin.
- Akun demo App Review: NRP `99999992`; password disimpan terpisah dan diisi langsung
di App Store Connect.
- Untuk staging gunakan akun yang dibuat admin di server staging.
- Tidak perlu pengecualian ATS karena HTTPS.
- Backend VPS (produksi maupun staging) harus sudah memuat kode dengan kanal `ios`. Gejala
  bila belum: `422 unknown variant 'ios'`; deploy dulu commit kanal iOS.
- Build staging: `bash ios/build-staging.sh` — bundle ID `id.jagradewata.siapbali.staging`,
nama **SIAP Bali Staging**, server staging. Build produksi: `bash ios/build-release.sh` —
bundle ID `id.jagradewata.siapbali`, nama **SIAP Bali**, server produksi.

**Push notification (FCM):**
- `project.yml` mengimpor Swift Package `firebase-ios-sdk` (product `FirebaseCore` dan
`FirebaseMessaging`); jalankan `xcodegen generate` di Mac setelah menarik perubahan.
- `ios/GoogleService-Info.plist` (produksi) dan `ios/Staging-GoogleService-Info.plist`
(staging) disalin sebagai resource ke bundel; `FIREBASE_PLIST_NAME` di xcconfig diisi ke
`Info.plist` (`FirebaseConfigName`) lalu `SiapBaliApp` memilih `FirebaseOptions` sesuai
build. Jangan menaruh kedua plist dengan nama berkas yang sama.
- Aktifkan capability **Push Notifications** pada App ID `id.jagradewata.siapbali` dan
`id.jagradewata.siapbali.staging`, lalu unggah **APNs Auth Key (.p8)** ke project Firebase
masing-masing (`siap-bali-release` dan `siap-bali-staging`). Entitlements Debug memakai
`aps-environment=development`; Release/Staging memakai `production`.
- Token FCM didaftarkan otomatis setelah login + wizard izin selesai (`PushNotificationManager`
→ `POST /push/token`) dan dinonaktifkan sebelum logout/ganti password. Uji push di
**iPhone fisik** (simulator tidak menerima APNs).

Backend lokal (opsional, hanya bila perlu mengubah server):

- Jalankan backend di Mac: `cd backend && cargo run --bin kinerja-api` (butuh PostgreSQL
  dan `.env`).
- Simulator dapat memakai `http://localhost:8080/api/v1/`.
- iPhone fisik memakai IP LAN Mac (`http://<ip-mac>:8080/api/v1/`) atau langsung produksi
  HTTPS.
- Jangan mengaktifkan `APP__ALLOW_FAKE_TIME` di produksi.

### 4.4 Aturan repo

- Jangan commit: `DerivedData/`, `build/`, `xcuserdata/`, `.swiftpm/`, sertifikat,
  provisioning profile, `ios/keystore.properties` (tidak ada), dan file rahasia lain.
- Gunakan Swift Package Manager; hindari CocoaPods jika tidak perlu.
- Commit `project.pbxproj`; jangan commit `xcuserdata`.
- Jangan membuat `package-lock.json`; repo ini memakai Bun untuk web.

### 4.5 Alur kerja Windows ↔ MacBook

Tujuan: kode ditulis di Windows, build/test di Mac, satu repo dan satu riwayat Git.

Bisa dikerjakan di Windows:

- file Swift, JSON, aset, dokumentasi, backend, dan web;
- commit/push/pull Git.

Wajib di macOS (Xcode):

- membuat/membuka project Xcode, build, simulator, dan run di iPhone;
- signing, archive, upload TestFlight/App Store.

Agar aman:

- Buat project Xcode **sekali** di Mac dengan **synchronized folders** (default Xcode 16+),
  atau pakai XcodeGen (`project.yml`). Dengan begitu, file `.swift` baru yang dibuat dari
  Windows otomatis ikut target setelah `git pull`.
- Jangan mengedit `project.pbxproj` dari Windows; perubahan target/capability dilakukan di Mac.
- Jangan commit `DerivedData/`, `xcuserdata/`, `ios/build/`, atau artefak build lain.

Alur harian:

1. Windows: implementasi fitur, commit, push (branch `ios/...`).
2. Mac: `git pull`, buka project, build/test di simulator dan iPhone, perbaiki error,
   commit, push.
3. Windows: `git pull`.
4. Satu penulis per area (iOS vs backend/web) agar konflik kecil; jangan rebase/force-push
   branch yang sedang dipakai Mac.

## 5. Arsitektur iOS yang disarankan

### 5.1 Struktur folder

```
ios/
├── project.yml                 # sumber project XcodeGen
├── Config/                     # xcconfig scheme/host/path API
│   ├── Shared.xcconfig
│   ├── Debug.xcconfig
│   └── Release.xcconfig
├── SiapBali.xcodeproj/         # hasil `xcodegen generate`
├── SiapBali/
│   ├── App/
│   │   ├── SiapBaliApp.swift
│   │   └── AppEnvironment.swift
│   ├── Core/
│   │   ├── API/
│   │   │   ├── APIConfiguration.swift       # scheme/host/path dari Info.plist
│   │   │   ├── ApiClient.swift
│   │   │   ├── ApiError.swift
│   │   │   ├── AuthDto.swift
│   │   │   ├── Endpoint.swift
│   │   │   └── TokenRefresher.swift         # actor single-flight
│   │   ├── Auth/
│   │   │   ├── SessionStore.swift        # Keychain
│   │   │   └── AuthRepository.swift
│   │   ├── Location/
│   │   │   └── LocationService.swift
│   │   ├── Camera/
│   │   │   └── CameraService.swift
│   │   ├── QR/
│   │   │   ├── QrParser.swift
│   │   │   └── QrScannerView.swift
│   │   ├── Selfie/
│   │   │   ├── FaceDetector.swift
│   │   │   └── SelfieProcessor.swift
│   │   ├── Offline/
│   │   │   ├── AbsensiQueue.swift
│   │   │   └── QueueStore.swift
│   │   └── DesignSystem/
│   │       ├── Colors.swift
│   │       ├── Typography.swift
│   │       └── Components.swift
│   ├── Features/
│   │   ├── Login/
│   │   ├── Onboarding/
│   │   ├── Home/
│   │   ├── Absensi/
│   │   ├── StrongPoint/
│   │   ├── History/
│   │   └── Profile/
│   └── Resources/
│       ├── Assets.xcassets
│       ├── Info.plist
│       └── PrivacyInfo.xcprivacy
├── SiapBaliTests/
└── SiapBaliUITests/
```

Implementasi Tahap 2 menambahkan `App/AppSession.swift`, `App/MainTabView.swift`,
`App/SplashView.swift`, `Core/Clock/ServerClock.swift`,
`Core/Absensi/AbsensiRepository.swift`, `Core/API/AbsensiDto.swift`,
`Core/Location/LocationPermissionRequester.swift`, `Support/Labels.swift`,
dan `Features/Home/HomeViewModel.swift`.

Tahap 3 menambahkan `Core/Offline/AbsensiQueue.swift`,
`Core/Location/LocationService.swift`, `Core/QR/QrParser.swift`,
`Core/QR/QrScannerView.swift`, `Core/Selfie/FaceDetector.swift`,
`Core/Selfie/SelfieProcessor.swift`, `Core/Selfie/SelfieCameraView.swift`,
`Core/Map/AttendanceMapView.swift`, `Features/Absensi/AbsensiViewModel.swift`,
dan `Features/Absensi/AbsensiFlowView.swift`.

Tahap 4 menambahkan `Core/API/StrongPointDto.swift`,
`Core/StrongPoint/StrongPointRepository.swift`, `Core/StrongPoint/StrongPointQueue.swift`,
`Support/WaktuWITA.swift`, `Features/StrongPoint/StrongPointViewModel.swift`,
`Features/StrongPoint/StrongPointView.swift`, dan
`Features/StrongPoint/StrongPointWizardView.swift`.

Tahap 5 menambahkan `Support/FormatTanggal.swift`, `Support/FotoProfil.swift` (legacy; tidak
dipakai UI karena avatar kini mengikuti foto wajah pertama),
`Core/Media/AuthenticatedImage.swift`, `Features/Profile/ProfileViewModel.swift`,
`Features/Profile/ProfileChangePasswordView.swift`, `Features/History/HistoryViewModel.swift`,
dan `Features/Offline/OfflineQueueView.swift`.

### 5.2 Pola

- **SwiftUI + MVVM ringan**: View + `ObservableObject`/`@Published` (iOS 16+), dengan
  `@EnvironmentObject` untuk `AppEnvironment`/`AppSession`/`ServerClock` dan `@ObservedObject`
  untuk view model layar. Peta memakai `MKMapView` lewat `UIViewRepresentable`.
- **async/await** untuk API, lokasi, dan kamera.
- **Actor** untuk token refresh dan antrean offline agar tidak ada race.
- **Dependency injection** lewat `AppEnvironment` agar mudah diuji.
- Tidak ada third-party SDK di v1; gunakan framework Apple:
  - `URLSession` + `Codable` untuk API.
  - `Security`/Keychain untuk token.
  - `CoreLocation` untuk GPS.
  - `AVFoundation` untuk kamera dan QR.
  - `Vision` untuk deteksi wajah.
  - `MapKit` untuk peta.
  - `UserNotifications` untuk pengingat lokal (opsional).
  - `Network`/`NWPathMonitor` untuk status jaringan.

### 5.3 Konfigurasi environment

Implementasi memakai `ios/Config/*.xcconfig`:

- `Shared.xcconfig`: `API_SCHEME=https`, `API_HOST=absensi.jagradewata.id` (produksi),
  `API_PATH=/api/v1`, dan `APP_DISPLAY_NAME=SIAP Bali`.
- `Release.xcconfig`: mewarisi `Shared.xcconfig` (server produksi).
- `Staging.xcconfig`: mewarisi Shared lalu menimpa `API_HOST=absensi-staging.vinrul.my.id`
  dan `APP_DISPLAY_NAME=SIAP Bali Staging`.
- `Debug.xcconfig`: mewarisi `Staging.xcconfig`, sehingga build debug/testing memakai server
  staging (bukan produksi).
- `Info.plist` memetakan `API_SCHEME`/`API_HOST`/`API_PATH` serta memakai
  `$(APP_DISPLAY_NAME)` untuk nama tampilan.
- `APIConfiguration` menyusun `baseURL` menjadi `https://<host>/api/v1/` sesuai konfigurasi.
- `project.yml` mendefinisikan build configuration `Debug`, `Release`, dan `Staging` (tipe
  release). Konfigurasi `Staging` memakai bundle ID `id.jagradewata.siapbali.staging` dan
  scheme `SiapBaliStaging`; scheme `SiapBali` (archive `Release`) untuk produksi.

Script build di macOS: `ios/build-release.sh` (produksi) dan `ios/build-staging.sh` (staging).
Keduanya menjalankan `xcodegen generate`, archive, memverifikasi `API_HOST`, bundle ID, dan
nama di Info.plist arsip, lalu mengekspor IPA.

Jangan menulis URL penuh `https://...` langsung di `.xcconfig`: karakter `//`
dibaca sebagai komentar oleh Xcode. Untuk backend lokal, timpa `API_SCHEME` menjadi
`http` dan `API_HOST` menjadi `localhost:8080` di `Debug.xcconfig` (di bawah baris include),
lalu tambahkan pengecualian ATS khusus Debug.

- Jangan pernah menaruh token di `UserDefaults`.
- ATS: jangan aktifkan `NSAllowsArbitraryLoads` di release.

## 6. Scope

### 6.1 MVP (v1) — wajib

1. Login/logout/refresh sesi, Keychain, `must_change_password`.
2. Wizard izin pertama kali (lokasi, kamera, notifikasi opsional).
3. Beranda: sapaan, kehadiran hari ini, strong point hari ini, jam server, antrean.
4. Absensi lengkap:
   - status, scan QR, lokasi/radius, selfie, kirim.
   - checkout terkunci.
   - QR titik dinas & apel.
   - offline queue.
5. Strong Point: daftar sesi hari ini, check-in/out, riwayat singkat.
6. Riwayat absensi (bulan berjalan, filter tanggal).
7. Profil: lihat/ubah nama, pangkat, jabatan, telepon, email; avatar dari foto wajah pertama; ganti password.
8. Jam server (`GET /waktu`) dan tampilan WITA.
9. Penanganan izin ditolak, kehilangan jaringan, token kedaluwarsa, dan error server.
10. Branding SIAP Bali.

### 6.2 Fase 2 — tidak wajib di v1

- Background location tracking (worker 1 jam seperti Android).
- Push notification APNs (notifikasi lokal hanya saat app dibuka).
- Face matching dengan foto acuan (backend sudah menyiapkan upload foto wajah).
- Widget/Live Activity.
- iPad/landscape/dark mode.
- In-app update check (tidak perlu; App Store).

## 7. Kontrak API

Semua path di bawah relatif terhadap `API_BASE_URL` (`/api/v1`).
JSON memakai **snake_case**. Gunakan `JSONDecoder.keyDecodingStrategy = .convertFromSnakeCase`
atau `CodingKeys` eksplisit.

### 7.1 Autentikasi

| Method | Path | Body/Response |
|---|---|---|
| POST | `/auth/login` | `{nrp, password, device_id, client}` → `{access_token, refresh_token, token_type, expires_in, user}` |
| POST | `/auth/refresh` | `{refresh_token}` → token baru (mobile memakai body, bukan cookie) |
| GET | `/auth/me` | Profil pengguna |
| PATCH | `/auth/profile` | `{nama?, pangkat?, jabatan?, phone?, email?}` |
| POST | `/auth/foto` | legacy: multipart `file` (JPG/PNG, maks. 5 MB); avatar kini memakai foto wajah pertama |
| GET | `/foto-wajah` | Daftar foto wajah milik sendiri (`id`, `foto_url`, `created_at`) |
| POST | `/foto-wajah` | multipart `foto` (boleh banyak; JPG/PNG maks. 5 MB, 10/unggah, total 20) → daftar terbaru |
| DELETE | `/foto-wajah/{foto_id}` | Hapus foto wajah milik sendiri (404 bila bukan milik sendiri) |
| POST | `/auth/change-password` | `{old_password, new_password}`; server mencabut semua refresh token |
| POST | `/auth/logout` | Mencabut refresh token |

**Kanal login:** backend sudah mengenal `web`, `android`, `personel_web`, dan `ios`
(`backend/src/domain/enums.rs` → `KanalLogin`). Aplikasi iOS mengirim `client: "ios"`;
kanal ini hanya menerima akun personel (termasuk pimpinan/atasan), sedangkan akun admin
ditolak 403. Jangan memakai `client: "android"` di produksi.

**device_id:** UUID stabil per instalasi, disimpan di Keychain, mis. `ios-<UUID>`.
Jangan memakai nama model perangkat saja.

**must_change_password:** jika `true`, setelah login arahkan ke layar ganti password;
jangan masuk ke beranda.

**Akun admin:** server menolak akun admin di kanal mobile. Tampilkan pesan bahwa akun
admin harus memakai dashboard.

### 7.2 Waktu

| Method | Path | Keterangan |
|---|---|---|
| GET | `/waktu` | `{epoch_ms, tanggal, jam, zona, palsu}`; tanpa token |

Gunakan untuk menghitung offset jam server dan detak lokal tiap detik. Resync setiap
5 menit dan saat app kembali aktif. Tampilkan badge **PALSU** hanya di development.

### 7.3 Absensi

| Method | Path | Keterangan |
|---|---|---|
| GET | `/absensi/konteks` | Aksi check-in/check-out/selesai, status terkunci, jam kantor, sesi strong point |
| GET | `/absensi/hari-ini` | Catatan masuk/pulang hari ini |
| GET | `/absensi/saya?dari&sampai` | Riwayat absensi |
| GET | `/absensi/titik-terdekat?latitude&longitude&akurasi_m` | Daftar titik + `terdekat`; setiap titik punya `kode` |
| GET | `/titik-apel/kode/{kode}` | Detail titik apel dari QR |
| POST | `/absensi` | Kirim absensi |

`GET /absensi/konteks` (contoh field):

```json
{
  "tanggal": "2026-12-12",
  "jam": "10:00",
  "aksi": "checkin",
  "jenis": "masuk",
  "status_terkunci": null,
  "catatan": null,
  "buka_kantor": "07:00",
  "tutup_kantor": "15:30",
  "ada_jadwal_strong": false,
  "ada_jadwal_strong_pagi": false,
  "strong_terbuka": false,
  "jadwal_strong": [
    {
      "jadwal_ph_id": "uuid",
      "strong_point_nama": "…",
      "latitude": -8.65,
      "longitude": 115.22,
      "radius_m": 20,
      "jam_mulai": "08:00",
      "jam_selesai": "10:00",
      "sesi": "pagi",
      "sudah_masuk": false,
      "sudah_pulang": false,
      "bisa_masuk": true,
      "bisa_pulang": false
    }
  ]
}
```

`POST /absensi` body:

```json
{
  "client_uuid": "UUID",
  "jenis": "masuk",
  "status_kehadiran": "dinas_kantor",
  "captured_at": "2026-12-12T02:00:00Z",
  "latitude": -8.2534289,
  "longitude": 114.5036154,
  "akurasi_m": 5.0,
  "is_mock_suspect": false,
  "is_offline": false,
  "device_id": "ios-…",
  "foto_base64": "…",
  "kode_titik": "4B4FBB1E4567",
  "kode_apel": null
}
```

- `client_uuid` menjamin idempotensi; jangan mengirim ulang dengan UUID baru.
- `captured_at` ISO8601 UTC.
- `foto_base64` JPEG tanpa prefix data URL.
- `kode_titik` untuk QR titik dinas; `kode_apel` untuk QR apel; hanya saat
  `status_kehadiran = "dinas_kantor"`.
- `is_offline=true` hanya untuk item antrean; saat mengirim langsung `false`.
- Server tetap memvalidasi radius untuk status yang membutuhkan radius.

Error JSON:

```json
{ "error": { "code": "…", "message": "…" } }
```

Status penting: 401 (token), 403 (kanal/role), 409 (duplikat), 413 (foto terlalu besar),
422 (validasi/radius/mock/QR salah).

### 7.4 Strong Point

| Method | Path | Keterangan |
|---|---|---|
| GET | `/ph/jadwal/saya?dari&sampai` | Jadwal PH/strong point milik personel |
| GET | `/ph/absensi/saya?dari&sampai` | Riwayat absensi PH |
| POST | `/ph/absensi` | Kirim check-in/out strong point |

Body `POST /ph/absensi`:

```json
{
  "client_uuid": "UUID",
  "jadwal_ph_id": "UUID",
  "jenis": "masuk",
  "captured_at": "2026-12-12T02:00:00Z",
  "latitude": -8.65,
  "longitude": 115.22,
  "akurasi_m": 5.0,
  "is_mock_suspect": false,
  "is_offline": false,
  "foto_base64": "…"
}
```

Aturan:
- Selfie wajib.
- Radius dari `radius_m` jadwal.
- Check-in/out per jadwal; sesi pagi/sore.
- PH pagi memblokir Dinas Kantor; PH sore tidak.
- Jangan memakai `POST /absensi` untuk status `ph`; server menolak check-in PH lewat
  endpoint itu.

### 7.5 Foto profil & lampiran

- Avatar/profil: `GET /auth/foto/{id}` adalah foto wajah (face match) pertama yang diunggah;
  fallback ke foto profil lama (`personel.foto_path`). `POST /auth/foto` dipertahankan legacy.
- Absensi: foto disimpan server; `foto_url` ada di respons/riwayat.
- Resolusi URL: ikuti `personel/src/lib/api/client.ts` (`urlBerkas`) atau
  `android/.../data/Repo…`; path dapat berupa `auth/foto/...`, `lampiran/...`, atau
  `/files/...`.
- Jangan menyimpan foto selfie di galeri pengguna.

## 8. Spesifikasi fitur per layar

### 8.1 Login

- Input NRP (numerik) dan password; tombol mata untuk menampilkan password.
- Logo SIAP Bali, judul **SIAP Bali**, subjudul **Sistem Informasi Absensi Parame Bali**.
- Panggil `POST /auth/login` dengan `client=ios`, `device_id`.
- Simpan access + refresh token di Keychain.
- Jika `must_change_password`, buka layar ganti password.
- Tampilkan error server (401/403/422) apa adanya.
- Jangan menyediakan pendaftaran akun; akun dibuat admin.

### 8.2 Wizard izin (sekali)

Tampil sekali setelah login pertama (flag di UserDefaults, bukan Keychain), 5 halaman:

1. Penjelasan aplikasi.
2. Izin lokasi (`When In Use`) — jelaskan hanya saat absensi.
3. Penjelasan kamera — untuk scan QR, selfie, dan foto wajah.
4. Notifikasi (opsional).
5. Ringkasan status izin + penyimpanan offline, lalu **Mulai**/**Selesai**.

Aturan tombol (wajib untuk App Review, Guideline 5.1.1(iv)):

- Halaman penjelasan hanya menjelaskan alasan izin. **Jangan** memakai tombol berlabel
  "Izinkan"/"Aktifkan" untuk memicu dialog izin sistem.
- Tombol utama wizard berlabel netral **Lanjut** (setara Continue/Next) dan saat ditekan
  memicu dialog izin iOS untuk halaman tersebut (lokasi/kamera/notifikasi) bila status masih
  `notDetermined`, lalu pindah ke halaman berikutnya.
- Bila izin ditolak/dibatasi, tampilkan penjelasan + tombol **Buka Pengaturan** ke Settings iOS;
  pengguna tetap boleh melewati izin.
- Jangan meminta `Always` location di v1.

### 8.3 Beranda

- Sapaan, nama, pangkat, jabatan, satker, peran.
- Jam server WITA + badge PALSU di development.
- Kartu kehadiran hari ini: masuk/pulang, status.
- Tombol **Absen / Check-out** sesuai `konteks.aksi`.
- Kartu strong point hari ini.
- Jumlah antrean offline + tombol kirim.
- Navigasi bawah: **Beranda, Absensi, Strong** (mirip web/Android).

### 8.4 Absensi

#### Tahap 1 — Status (check-in)

Ambil `GET /absensi/konteks`.

- `aksi = selesai`: tampilkan pesan lengkap, jangan lanjut.
- `aksi = checkout`: lanjut ke scan (jika status terkunci DK) atau lokasi.
- `aksi = checkin`: tampilkan pilihan status.

Status yang boleh dipilih:
`dinas_kantor`, `dinas_luar`, `piket`, `operasi`, `cuti`, `izin`, `sakit`.

Jangan tampilkan/aktifkan:
- `ph` — arahkan ke menu Strong Point.
- `libur_nasional`, `tanpa_keterangan` — server menolak dari aplikasi.

Aturan aktif:
- `dinas_kantor`: aktif hanya jika `!ada_jadwal_strong_pagi`, `!strong_terbuka`, dan
  jam server di antara `buka_kantor`–`tutup_kantor`.
- `ph`: hanya lewat Strong Point.
- Status lain: aktif.

#### Tahap 2 — Scan QR (hanya Dinas Kantor)

- Kamera belakang; overlay kotak scan.
- Format QR:
  - `SIAPBALI:TITIK:<12 hex>`
  - `SIAPBALI:APEL:<12 hex>`
- Trim, uppercase, validasi 12 karakter hex.
- Input manual 12 karakter + pilihan **Titik Dinas / Titik Apel**.
- QR titik: simpan kode; validasi terhadap titik terdekat setelah GPS.
- QR apel: hanya check-in. Panggil `GET /titik-apel/kode/{kode}`; jika jaringan gagal,
  tandai untuk validasi server saat terkirim (mode offline).
- Check-out: QR apel ditolak; wajib titik dinas.
- Tombol **Lanjut ke Lokasi** aktif setelah QR terbaca dan (untuk apel) terverifikasi.

#### Tahap 3 — Lokasi GPS

- Minta izin `When In Use`; ambil satu lokasi dengan akurasi terbaik, timeout ±25 detik.
- `GET /absensi/titik-terdekat`.
- Tampilkan peta (MapKit), titik terdekat, radius, akurasi, jarak.
- Validasi:
  - `butuh_radius` untuk `dinas_kantor` dan `piket`.
  - QR titik harus cocok dengan titik terdekat.
  - QR apel memakai radius apel (hitung Haversine lokal + `radius_m` apel).
  - `cuti/izin/sakit`: lokasi tidak wajib.
- Tombol **Lanjut ke Selfie** aktif jika lokasi valid (atau tidak diwajibkan), radius
  valid (atau offline), dan QR valid.
- Jika QR salah titik: tampilkan pesan dan tombol **Scan Ulang**.

#### Tahap 4 — Selfie & Kirim

- Kamera depan; pratinjau; deteksi wajah dengan Vision.
- Selfie wajib untuk: `dinas_kantor`, `dinas_luar`, `piket`, `operasi`, `ph`.
  Opsional untuk `cuti`, `izin`, `sakit`.
- Kompresi: crop area wajah dengan margin 45% lebar dan 55% tinggi, sisi maksimal
  640 px, JPEG kualitas ~0.8, base64 tanpa prefix.
- Ringkasan: aksi, status, titik, QR, koordinat.
- Tombol **Kirim Absensi**; bila jaringan gagal, absensi disimpan otomatis ke antrean offline
  (tanpa tombol **Simpan Offline** manual di iOS).
- Setelah sukses: kembali ke beranda, muat ulang `hari-ini`/`konteks`, tampilkan pesan
  jam absensi.

**Catatan implementasi Tahap 3 (iOS):**

- PH tidak muncul di daftar status; tombol **Buka Strong Point** mengarahkan ke tab
  Strong. Sejak Tahap 4 tab Strong berisi daftar sesi dan wizard check-in/out.
- Selfie memakai Vision (deteksi wajah live + pemeriksaan akhir), mirror, crop
  area wajah dengan margin 45% horizontal/55% vertikal seperti Android, resize
  maksimal 640 px, JPEG 0.8.
- Antrean offline absensi harian dan Strong Point disimpan di dua file terpisah;
  item disimpan otomatis saat pengiriman gagal karena jaringan (tanpa tombol manual di iOS).
  Sinkron dilakukan saat app aktif dan lewat tombol di Beranda/tab Strong.
- iOS tidak memiliki API publik fake GPS; `is_mock_suspect` selalu `false`.

### 8.5 Strong Point

- Daftar sesi hari ini dari `GET /ph/jadwal/saya` + `GET /ph/absensi/saya`.
- Tampilkan sesi, jam, titik, regu, status check-in/out.
- Wizard check-in/out:
  - lokasi + radius,
  - selfie wajib,
  - kirim `POST /ph/absensi`,
  - dukung antrean offline.
- Tautkan dari status `ph` di layar absensi.
- Riwayat strong point 30 hari (opsional v1.1).

**Catatan implementasi Tahap 4 (iOS):**

- `Features/StrongPoint/StrongPointViewModel.swift` memuat jadwal dan absensi hari ini,
  menggabungkan item antrean offline, lalu menghitung tombol check-in/check-out.
  Check-in hanya aktif pada `jam_mulai − 30 menit` s.d. `jam_selesai`; check-out aktif
  setelah check-in pada tanggal jadwal. Server tetap otoritas akhir.
- Radius divalidasi lokal dengan toleransi akurasi GPS (`jarak − akurasi ≤ radius_m`),
  sama seperti `service/geofence.rs`; titik dan radius dipetakan dengan `MapKit`.
- Selfie wajib untuk check-in maupun check-out memakai `SelfieCameraView` + Vision,
  hasil crop wajah 640 px JPEG 0.8. Server saat ini menerima `foto_base64` opsional, tetapi klien
  iOS selalu mengirimkannya.
- Antrean memakai `StrongPointQueueStore` di Application Support
  (`antrean-strong-point.json`), terpisah dari antrean absensi harian. 2xx menghapus item;
  4xx selain 401 dihapus dan dihitung ditolak; 401/5xx/network dipertahankan.
- Antrean dikosongkan saat logout/ganti password dan disinkronkan saat app aktif,
  saat tab Strong dibuka, dan lewat tombol **Kirim Antrean Sekarang**.
- Riwayat strong point 30 hari belum dibuat; daftar saat ini hanya memuat sesi hari ini.

### 8.6 Riwayat

- `GET /absensi/saya?dari&sampai` (default awal bulan–hari ini).
- Kelompokkan per tanggal; tampilkan masuk/pulang, status, telat, pulang cepat, foto.
- Tampilkan sesi strong point pada tanggal yang sama bila data tersedia.
- Format tanggal Indonesia (`id_ID`).

**Catatan implementasi Tahap 5 (iOS):**

- `HistoryView` + `HistoryViewModel` memuat tiga sumber: absensi harian, jadwal PH,
  dan realisasi PH. `RiwayatBuilder` menggabungkan per tanggal, menyembunyikan baris
  cermin `ph` dari absensi harian agar tidak dobel, dan menampilkan sesi strong point
  beserta telat/pulang cepat.
- Filter memakai `DatePicker` dengan zona WITA dan label Indonesia; tombol **Bulan Ini**
  memakai tanggal server. Default rentang awal bulan s.d. hari ini sesuai spesifikasi.
- Baris yang berasal dari apel diberi label **Dinas Kantor (Apel)**. Foto absensi belum
  ditampilkan sebagai thumbnail di daftar; data `foto_url` tetap tersedia di DTO.
- Unit test mencakup penggabungan absensi/PH, jadwal tanpa realisasi, path/query
  `/absensi/saya`, dan format tanggal Indonesia.

### 8.7 Profil

- `GET /auth/me`.
- Ubah nama, pangkat, jabatan, telepon, email (`PATCH /auth/profile`).
- Daftar pangkat: salin dari `personel/src/lib/types.ts` (`PANGKAT_POLRI`,
  `PANGKAT_ASN`, `PANGKAT_PPPK`).
- Avatar memakai foto wajah face match pertama yang diunggah; unggah foto profil manual tidak ada.
- Kelola foto wajah face match: `GET/POST /foto-wajah`, `DELETE /foto-wajah/{foto_id}`.
- Ganti password (`POST /auth/change-password`); setelah sukses logout dan hapus antrean.
- Logout; hapus token dan antrean.

**Catatan implementasi Tahap 5 (iOS):**

- `ProfileView` + `ProfileViewModel` menampilkan identitas, form nama/pangkat/jabatan/
  telepon/email, validasi klien, dan menyimpan lewat `PATCH /auth/profile`.
- Avatar (`AuthenticatedImage`) mengambil `GET /auth/foto/{id}` dengan bearer token; server
  mengembalikan foto wajah pertama yang diunggah atau fallback foto profil lama. `ProfileViewModel`
  memuat ulang `GET /auth/me` dan mengganti `fotoVersi` setelah unggah/hapus foto wajah.
- Foto wajah (face match) memakai kamera (`KameraFotoWajahView`) dan `PhotosPicker` multi-pilih
  (maks. 10) di kartu **Foto Wajah**, menampilkan thumbnail + tombol hapus; gambar diambil lewat
  `Endpoint.berkas(path:)` dengan bearer token dari `foto_url` server. Validasi klien: sisa kuota
  20, JPG/PNG, 5 MB per foto setelah dikompres `FotoWajahProcessor.proses`.
- Ganti password dari Profil memakai sheet terpisah; sukses mencabut sesi dan mengosongkan
  kedua antrean lewat `AppSession`.
- Profil dapat dibuka dari ikon orang di toolbar Beranda. Di dalamnya ada tautan ke
  Riwayat Absensi dan Kelola Antrean Offline.

### 8.8 Antrean offline

- Simpan entri `AbsensiAntrean`/`AbsensiPhRequest` lengkap (termasuk base64 foto) di
  Application Support, mis. satu file JSON atau SQLite.
- Tambah ke antrean saat:
  - pengguna memilih simpan offline, atau
  - server tidak terjangkau saat kirim.
- Sinkronkan saat app aktif/jaringan kembali/tombol kirim antrean.
- Hapus item setelah 2xx; hitung item yang ditolak 422 (mock) sebagai `ditolak`.
  Untuk Strong Point, 4xx selain 401 juga dihapus karena tidak akan pernah diterima.
- Jangan menghapus antrean karena kegagalan jaringan biasa.
- Kosongkan antrean saat logout/ganti password (sama seperti Android).
- Tampilkan jumlah antrean di beranda (absensi + Strong Point) dan di tab Strong.
- Layar **Antrean Offline** memuat kedua antrean, mendukung kirim semua, dan hapus per
  item dengan konfirmasi; dapat dibuka dari Beranda atau Profil.

### 8.9 Jam server

- `GET /waktu` tanpa token.
- Hitung offset terhadap `Date()`; tampilkan jam WITA berdetak tiap detik.
- Resync 5 menit dan saat app kembali aktif.
- Badge **PALSU** hanya jika `palsu=true` dan build development.

### 8.10 Fake GPS

- iOS tidak menyediakan API publik untuk mendeteksi lokasi tiruan seperti Android.
- Kirim `is_mock_suspect=false`.
- Jangan mencoba jailbreak detection di v1.
- Dokumentasikan batasan ini; server tetap punya kebijakan `flag`/`reject`.

## 9. Aturan bisnis ringkas

| Aturan | Nilai |
|---|---|
| Status butuh radius | `dinas_kantor`, `piket` (dan `ph` di strong point) |
| Status wajib selfie | `dinas_kantor`, `dinas_luar`, `piket`, `operasi`, `ph` |
| Status tanpa lokasi/selfie | `cuti`, `izin`, `sakit` |
| Status sekali sehari | `dinas_luar`, `cuti`, `izin`, `sakit` |
| Checkout | `dinas_kantor`, `dinas_luar`, `piket`, `operasi`, `ph` |
| QR | Hanya `dinas_kantor`; apel hanya check-in |
| PH via absensi harian | Ditolak server; gunakan menu Strong Point |
| `libur_nasional`/`tanpa_keterangan` | Tidak dapat dipilih dari aplikasi |
| Idempotensi | `client_uuid` |
| Foto maksimal | 5 MB setelah base64-decode |

## 10. Desain & branding

- Nama: **SIAP Bali**.
- Logo: `personel/static/siap_bali_rev.png` untuk login/header/wizard.
- Ikon App Store: 1024×1024, **tanpa alpha**, logo di atas latar solid (putih/navy).
- Warna:
  - brand: `#14A88D`, `#0B8A74`, `#0E594E`
  - ink: `#2C3A38`, `#4A635F`, `#F6F8F8`
  - sukses: hijau; peringatan: amber; error: rose.
- Sudut membulat 16–24 pt; kartu putih; latar `#F6F8F8`.
- Tipografi: SF Pro; judul tebal; body 14–16 pt.
- Bahasa Indonesia; pesan error jelas dan actionable.
- Aksesibilitas: Dynamic Type, VoiceOver, target sentuh ≥44 pt, kontras cukup.
- Light mode dulu; pastikan dark mode tidak merusak tampilan.

## 11. Testing

### 11.1 Unit test

- `QrParser`: prefix, uppercase, 12 hex, kode invalid.
- Haversine/radius: titik sama, 1 derajat lintang, batas radius.
- API client: request/response snake_case, error envelope, refresh 401 sekali,
  `/waktu`, `/absensi/hari-ini`, `/absensi/konteks`.
- Auth/session: login `client=ios`, penyimpanan Keychain, logout, routing
  `must_change_password` dan wizard.
- Beranda: pemuatan hari ini/konteks, kegagalan sebagian, status offline.
- Jam server: offset, zona WITA, dan badge `palsu`.
- Queue: tambah, simpan, muat, hapus, item ditolak.
- Format tanggal/jam Indonesia.

### 11.2 UI test / manual

- Login sukses/gagal, `must_change_password`.
- Wizard izin.
- Absensi DK: status → QR (manual/scan) → lokasi → selfie → kirim.
- Absensi DL: tanpa QR.
- Cuti: tanpa lokasi/selfie.
- Checkout terkunci.
- QR salah titik.
- QR apel check-in; QR apel check-out ditolak.
- Di luar radius.
- Offline: simpan, tutup app, buka, sinkronkan.
- Token refresh saat access token kedaluwarsa.
- Kamera/QR/GPS di iPhone fisik.
- Strong point check-in/out.

Perintah build/test:

```bash
xcodebuild -project ios/SiapBali.xcodeproj \
  -scheme SiapBali \
  -destination 'platform=iOS Simulator,name=iPhone 15 Pro,OS=17.2' \
  build

xcodebuild -project ios/SiapBali.xcodeproj \
  -scheme SiapBali \
  -destination 'platform=iOS Simulator,name=iPhone 15 Pro,OS=17.2' \
  test
```

Smoke test login ke VPS (membutuhkan jaringan; berhenti di layar Ganti Password
karena akun uji `must_change_password=true`). Kredensial dibaca dari environment
agar password tidak tersimpan di repo:

```bash
export SIAP_VPS_NRP=99999991
read -s SIAP_VPS_PASSWORD; export SIAP_VPS_PASSWORD
xcodebuild -project ios/SiapBali.xcodeproj \
  -scheme SiapBaliVps \
  -destination 'platform=iOS Simulator,name=iPhone 17' \
  test
unset SIAP_VPS_PASSWORD
```

Jika `SIAP_VPS_PASSWORD` tidak diisi, test di-skip. Sesuaikan nama simulator
dengan yang tersedia (`xcrun simctl list devices`). Scheme `SiapBaliVps` memakai
configuration `Release` (server produksi); build Debug/staging biasa memakai server staging.

## 12. Git & workflow

- Alur lintas mesin (Windows ↔ Mac) ada di §4.5; project Xcode hanya dibuat/diubah di Mac.
- Branch: `ios/feat-login`, `ios/feat-absensi`, dst.
- Selalu `git pull` sebelum mulai di Mac.
- Jangan mengubah file Android/backend/web tanpa koordinasi.
- Commit kecil dan jelas; jangan commit `DerivedData`.
- `.gitignore` yang disarankan:

```gitignore
ios/DerivedData*/
ios/build/
ios/.swiftpm/
ios/Pods/
ios/**/*.xcuserstate
ios/**/xcuserdata/
ios/fastlane/report.xml
ios/fastlane/Preview.html
ios/fastlane/test_output/
```

- Jika memakai Xcode Cloud, hubungkan repo GitHub ke Xcode Cloud dan buat workflow
  untuk branch `main`/PR: build + test; archive/TestFlight saat tag.
- Alternatif CI: GitHub Actions macOS runner + Fastlane (`match`, `gym`, `pilot`).
  Jangan menyimpan sertifikat di repo; gunakan secret/App Store Connect API key.

## 13. Build, TestFlight, dan unlisted App Store

### 13.1 Persiapan App Store Connect

1. Di Apple Developer → Certificates, Identifiers & Profiles:
   - buat **App ID** dengan bundle ID `id.jagradewata.siapbali` (atau `.ios`),
   - aktifkan capability yang dibutuhkan (tidak ada background mode di v1).
2. Di App Store Connect:
   - buat app baru: platform iOS, nama **SIAP Bali**, primary language **Indonesian**,
     bundle ID, SKU unik.
   - isi kategori (Business/Productivity), harga gratis, availability.
3. Di Xcode:
   - target → Signing & Capabilities → pilih team,
   - automatic signing,
   - deployment target iOS 16,
   - device family iPhone,
   - version `1.0.0`, build `1`,
   - App Icons 1024×1024.

### 13.2 Info.plist & privacy

Wajib:

```xml
<key>NSCameraUsageDescription</key>
<string>Kamera dipakai untuk memindai QR titik dinas dan mengambil selfie absensi.</string>
<key>NSLocationWhenInUseUsageDescription</key>
<string>Lokasi dipakai untuk memvalidasi radius titik dinas saat absensi.</string>
```

Tambahkan jika memilih foto dari galeri:

```xml
<key>NSPhotoLibraryUsageDescription</key>
<string>Galeri dipakai untuk memilih foto wajah referensi face match personel.</string>
```

Jangan menambahkan `NSLocationAlwaysAndWhenInUseUsageDescription` di v1.

`PrivacyInfo.xcprivacy`:
- Data yang dikumpulkan: lokasi presisi, foto, ID pengguna (NRP), nama, kontak.
- Tujuan: functionality (absensi), bukan tracking/iklan.
- Required reason APIs yang dipakai (mis. UserDefaults, file timestamp) dideklarasikan.
- Tidak ada third-party SDK di v1.

### 13.3 TestFlight

Runbook lengkap ada di [`app-store.md`](app-store.md). Ringkas:

1. Pilih scheme **Any iOS Device** → Product → Archive.
2. Organizer → Distribute App → App Store Connect → Upload.
3. Tunggu processing; tambahkan internal testers (Apple ID).
4. Uji di iPhone fisik: kamera, QR, GPS, offline, login.
5. Perbaiki; naikkan build number setiap upload.

Build `1.0.0 (1)` sudah di-archive dan di-export sebagai IPA App Store. Upload
menunggu app record dibuat di App Store Connect.

Skrip build tersedia di folder `ios/` (jalankan di macOS):

```bash
bash ios/build-release.sh   # produksi -> https://absensi.jagradewata.id, IPA di DerivedData/Export/
bash ios/build-staging.sh   # staging  -> https://absensi-staging.vinrul.my.id, IPA di DerivedData/Export-staging/
```

Kedua skrip menjalankan `xcodegen generate`, archive sesuai scheme (`SiapBali` /
`SiapBaliStaging`), memeriksa `API_HOST`, bundle ID, dan nama aplikasi di Info.plist arsip,
lalu mengekspor IPA memakai `ExportOptions.plist`. Build staging memakai bundle ID
`id.jagradewata.siapbali.staging` dan nama **SIAP Bali Staging**; untuk upload TestFlight
staging perlu App ID dan app record terpisah di App Store Connect.

### 13.4 Unlisted App Distribution

- Setelah app siap, ajukan **Unlisted App Distribution** melalui App Store Connect /
  Apple Developer Support. App tetap melewati App Review; setelah disetujui, Apple
  memberi tautan distribusi yang tidak muncul di pencarian App Store.
- Siapkan:
  - alasan unlisted (aplikasi internal personel Polda Bali),
  - akun demo untuk reviewer,
  - privacy policy dan support URL,
  - dokumentasi kewenangan instansi jika diminta.
- Alternatif internal: **Apple Business Manager Custom Apps** jika perangkat
  organisasi dikelola MDM.
- TestFlight tetap dipakai untuk pilot sebelum distribusi unlisted.

### 13.5 Review notes (contoh)

```
Aplikasi ini untuk personel Polda Bali yang telah memiliki akun.
Akun dibuat oleh admin satker; tidak ada pendaftaran mandiri.
Demo: NRP 99999992 / password diisi di App Store Connect.
Kamera dipakai untuk scan QR titik dinas dan selfie absensi.
Lokasi hanya diambil saat pengguna menekan absen; tidak ada background tracking.
Data disimpan di server internal https://absensi.jagradewata.id.
Privacy: https://absensi.jagradewata.id/privacy-policy.html
Support: https://absensi.jagradewata.id/privacy-policy.html#kontak
```

### 13.6 App Privacy & kepatuhan

- Privacy policy: deploy `dashboard/static/privacy-policy.html` ke URL publik.
- App Privacy: deklarasikan lokasi, foto, nama, NRP, kontak; tidak ada tracking.
- Export compliance: HTTPS; jawab sesuai enkripsi yang benar-benar dipakai.
- Account deletion: akun dibuat admin; sediakan kontak/URL permintaan hapus data.
- Jangan menampilkan logo/lambang yang menyiratkan afiliasi Apple.
- Siapkan surat kewenangan instansi jika reviewer meminta.

## 14. Checklist sebelum submit

- [ ] Semua fitur MVP berjalan di iPhone fisik (kamera, QR, GPS, selfie).
- [x] Backend VPS sudah memuat kanal `ios`; login `client=ios` berhasil.
- [x] Login demo berhasil; tidak ada data sensitif di screenshot.
- [x] Privacy policy & support URL aktif.
- [x] `PrivacyInfo.xcprivacy` terisi dan ikut masuk ke archive/IPA.
- [x] App Privacy di App Store Connect terisi dan dipublish.
- [x] Ikon 1024×1024 tanpa alpha.
- [x] Screenshot 6,1/6,3 inci tersedia (`docs/ios/screenshots/iphone-6.1-login.png`, `iphone-6.3-login.png`).
- [x] Info.plist permission strings jelas.
- [x] Tidak ada background location di v1.
- [x] Tidak ada password akun review di repo.
- [x] Archive Release sukses; IPA App Store tersigned.
- [x] App Store Connect app record dibuat (ID `6846654876`).
- [x] Build `1.0.0 (1)` diunggah ke App Store Connect.
- [x] Build selesai processing dan dipilih untuk versi.
- [x] Versi App Store disamakan menjadi `1.0.0`.
- [ ] TestFlight internal lulus.
- [x] Review notes + akun demo siap (password diisi di App Store Connect).
- [x] Submitted to App Review (13 Des 2026, 17.37 WITA).
- [ ] Review approved.
- [ ] Ajukan unlisted distribution.

## 15. Prompt untuk agent di MacBook

Gunakan prompt berikut secara berurutan. Ganti bagian `<...>` sesuai kebutuhan.

### Prompt 0 — verifikasi lingkungan & rencana

```text
Kamu adalah agen coding iOS di MacBook Air M1 ini. Baca:
- docs/ios/README.md
- docs/HANDOFF.md
- android/app/src/main/java/id/polri/poldabali/kinerja/ui/AbsensiScreen.kt
- android/app/src/main/java/id/polri/poldabali/kinerja/data/{Api,Dto,Repositori}.kt

Jangan menulis kode dulu. Periksa versi macOS, Xcode, dan simulator yang tersedia.
Buat rencana implementasi bertahap (setup project, core/auth, absensi, strong point,
offline/profile/history, testing, TestFlight) beserta file yang akan dibuat.
Sebutkan risiko dan pertanyaan yang belum terjawab. Berhenti setelah rencana.
```

### Prompt 1 — setup project & core

```text
Lanjutkan dari rencana. Buat project Xcode `ios/SiapBali.xcodeproj` (SwiftUI, iOS 16+,
iPhone, portrait). Tambahkan struktur folder di docs/ios/README.md §5.1.
Implementasikan:
- AppEnvironment + konfigurasi API_BASE_URL Debug/Release
  `https://absensi.jagradewata.id/api/v1/`,
- ApiClient (URLSession, Codable snake_case, error envelope, refresh 401 sekali dengan actor),
- SessionStore Keychain,
- AuthRepository (login/logout/me/refresh),
- DesignSystem dasar (warna, kartu, tombol, input).
Tambahkan unit test untuk ApiClient memakai URLProtocol stub.
Jalankan xcodebuild build/test dan perbaiki error. Laporkan hasil singkat.
```

### Prompt 2 — login, wizard, beranda

```text
Implementasikan layar Login, Wizard Izin, dan Beranda sesuai docs/ios/README.md §8.1–8.3.
Gunakan client "ios", device_id stabil, dan akun uji VPS 99999991 (password diminta
ke admin; jangan disimpan di repo).
Tampilkan jam server dari GET /waktu.
Beranda memuat GET /absensi/hari-ini dan GET /absensi/konteks.
Tambahkan navigasi bawah Beranda/Absensi/Strong.
Build dan jalankan di simulator. Laporkan screenshot/nama file serta error yang tersisa.
```

### Prompt 3 — absensi lengkap

```text
Implementasikan alur absensi Android di SwiftUI:
status → scan QR (DK) → lokasi/radius → selfie → kirim.
Wajib:
- GET /absensi/konteks; aksi checkin/checkout/selesai; checkout terkunci.
- status aktif: DK hanya dalam jam kantor, bukan PH pagi, bukan strong terbuka;
  PH diarahkan ke Strong Point; tanpa_keterangan/libur_nasional tidak dipilih.
- QR SIAPBALI:TITIK/APEL, input manual, validasi 12 hex.
- corelocation one-shot + GET /absensi/titik-terdekat; validasi QR vs titik terdekat;
  apel hanya check-in dan memakai radius apel.
- selfie AVFoundation + Vision; kompres 640 px JPEG; wajib untuk status presensi.
- POST /absensi dengan kode_titik/kode_apel; offline queue.
Bandingkan perilaku dengan AbsensiScreen.kt. Build/test di simulator dan iPhone fisik.
```

### Prompt 4 — Strong Point

```text
Implementasikan Strong Point sesuai docs/ios/README.md §8.5:
daftar sesi hari ini, wizard check-in/out, lokasi/radius, selfie, POST /ph/absensi,
antrean offline. Tautkan status PH di layar absensi ke Strong Point.
Build/test. Laporkan hasil.
```

### Prompt 5 — offline, profil, riwayat, testing

```text
Lengkapi antrean offline (simpan/muat/sinkron/hapus), profil (ubah data, foto, ganti
password, logout), dan riwayat absensi. Tambahkan unit test QrParser, haversine, queue,
dan format tanggal. Jalankan seluruh test. Laporkan cakupan dan sisa masalah.
```

### Prompt 6 — TestFlight & unlisted App Store

```text
Siapkan archive/TestFlight:
1. Pastikan signing team, bundle ID, version/build, ikon 1024 tanpa alpha.
2. Buat PrivacyInfo.xcprivacy, Info.plist permission strings, App Privacy.
3. Arsipkan dan upload ke App Store Connect; tambahkan tester internal.
4. Siapkan review notes + akun demo + privacy/support URL.
5. Dokumentasikan langkah unlisted distribution.
Jangan mengubah kode fitur kecuali bug yang menghalangi build/review.
```

### Prompt backend (sudah dikerjakan)

Kanal `ios` sudah ditambahkan di backend (lihat `docs/HANDOFF.md`). Prompt ini hanya
untuk verifikasi ulang bila ada perubahan:

```text
Verifikasi kanal login iOS tanpa mengubah perilaku web/android:
- backend/src/domain/enums.rs: KanalLogin::Ios tersedia.
- backend/src/service/akses.rs: Ios hanya untuk akun Personel; admin ditolak.
- backend/openapi.json: enum client memuat ios.
- test: admin ditolak di Ios, personel diterima.
- cargo fmt --check; cargo clippy --all-targets -- -D warnings; cargo test.
Laporkan hasil. Jangan ubah perilaku kanal lain.
```

## 16. Definition of Done (MVP)

- Login/logout/refresh berjalan; token di Keychain.
- Beranda menampilkan data server dan jam WITA.
- Absensi DK/DL/Piket/Operasi/Cuti/Izin/Sakit berjalan sesuai aturan.
- QR titik/apel berjalan; QR salah titik ditolak dengan pesan jelas.
- Checkout terkunci; apel check-out ditolak.
- Selfie wajib/opsional sesuai status; foto terkompresi.
- Offline queue bertahan setelah app ditutup dan tersinkron.
- Strong point check-in/out berjalan.
- Riwayat dan profil berjalan.
- Tidak ada crash pada izin ditolak/jaringan putus/token kedaluwarsa.
- Build TestFlight sukses; diuji di iPhone fisik.
- Dokumentasi dan prompt diperbarui bila ada penyimpangan.

## 17. Risiko & open questions

1. **Kanal `ios`** — sudah ditambahkan di backend; pastikan build/deploy terbaru sudah
   dipasang sebelum uji login iOS.
2. **Unlisted App Distribution** — proses dan syarat dapat berubah; konfirmasi ke Apple.
3. **Background tracking** — iOS jauh lebih ketat; tunda ke fase 2 dan siapkan
   justifikasi bila nanti diperlukan.
4. **Notifikasi** — BGTaskScheduler bersifat best-effort; untuk pengingat andal perlu APNs.
5. **Face detection** — Vision hanya mendeteksi wajah, bukan identitas; face matching
   belum tersedia di backend.
6. **Fake GPS** — tidak ada API publik iOS; kirim `is_mock_suspect=false`.
7. **Deployment target** — saat ini **iOS 16+** (turun dari 17.0 pada 21 Des 2026).
   Turun ke iOS 15 masih dimungkinkan toolchain (SDK 27.2 minimum 15.0), tetapi perlu
   refactor `NavigationStack` → `NavigationView`, `PhotosPicker` → `PHPickerViewController`,
   dan `scrollDismissesKeyboard`, lalu diuji pada runtime/perangkat iOS 15.
8. **Bundle ID** — cek ketersediaan; jangan ubah setelah upload pertama.
9. **Review kepolisian** — siapkan akun demo, privacy policy, dan surat kewenangan.
10. **MacBook Air M1** — pastikan macOS/Xcode kompatibel dan ruang disk cukup
    (Xcode + simulator bisa puluhan GB).

## 18. Referensi file

| Kebutuhan | File |
|---|---|
| Alur absensi Android | `android/app/src/main/java/id/polri/poldabali/kinerja/ui/AbsensiScreen.kt` |
| API client Android | `android/.../data/Api.kt` |
| DTO Android | `android/.../data/Dto.kt` |
| Repositori/endpoint | `android/.../data/Repositori.kt` |
| Sesi/token Android | `android/.../data/PenyimpananSesi.kt` |
| Antrean offline Android | `android/.../data/AntreanAbsensi.kt` |
| Lokasi & fake GPS | `android/.../lokasi/Lokasi.kt`, `docs/fake-gps.md` |
| Selfie & face detection | `android/.../util/Selfie.kt`, `docs/selfie.md` |
| Alur web personel | `personel/src/routes/(app)/absensi/+page.svelte` |
| Tipe web | `personel/src/lib/types.ts` |
| Auth backend | `backend/src/routes/auth.rs`, `backend/src/service/akses.rs` |
| Kontrak API | `backend/openapi.json` |
| Branding | `personel/static/siap_bali_rev.png` |
| Deploy | `docs/deploy-vps.md` |

---

**Catatan untuk agent:** jangan menganggap dokumen ini menggantikan kode Android.
Jika ada perbedaan antara dokumen dan kode Android yang sudah berjalan, **kode Android
adalah referensi perilaku**, sedangkan dokumen ini adalah ringkasan. Laporkan setiap
perbedaan sebelum mengubah perilaku.
