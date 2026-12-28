# Aplikasi Absensi & Strong Point Personel — Polda Bali

Sistem terintegrasi untuk mencatat **kehadiran berbasis geolokasi** dan **strong point
(perintah hadir)** personel Polda Bali dan Polres jajaran. Modul penilaian kinerja
(bobot 20/20/30/30) masih tersimpan di kode dan database, tetapi **dinonaktifkan dari UI**
sampai ada keputusan produk berikutnya.

Kebutuhan fungsional bersumber dari `aplikasi_nilai_kerja.pdf` (7 halaman: alur per
indikator, integrasi & bobot, Form 1–4, dan dashboard pimpinan).

Dokumen pendamping:

| Dokumen | Isi |
|---|---|
| [`docs/PRD.md`](docs/PRD.md) | Kebutuhan produk, peran, ruang lingkup, metrik |
| [`docs/HANDOFF.md`](docs/HANDOFF.md) | Status, keputusan teknis, jebakan, backlog (untuk agent AI berikutnya) |
| [`docs/CHECKLIST.md`](docs/CHECKLIST.md) | Checklist pekerjaan & sisa backlog |
| [`docs/penilaian.md`](docs/penilaian.md) | Rumus perhitungan nilai per indikator |
| [`docs/UAT.md`](docs/UAT.md) | Checklist uji terima per peran |
| [`docs/fake-gps.md`](docs/fake-gps.md) | Deteksi lokasi tiruan, kebijakan `flag`/`reject`, dan cara menguji di development |
| `docs/deploy-vps.md` | Deploy VPS: systemd, nginx mTLS, dashboard/personel, seed demo Ditreskrimsus |
| [`docs/robot-absensi.md`](docs/robot-absensi.md) | Aplikasi Robot Absensi (login superuser, pengaturan dinas kantor, jadwal PH/operasi/dinas luar/izin, kelola absensi) |
| `AGENTS.md` | Aturan singkat untuk agent AI |

## Isi repositori

| Folder | Isi | Teknologi |
|---|---|---|
| `backend/` | REST API, autentikasi, geofencing, mesin penilaian | Rust (axum 0.8, sqlx 0.9, PostgreSQL 18) |
| `dashboard/` | Dashboard pimpinan & admin (SPA) | Svelte 5, SvelteKit 3, Tailwind CSS 4 — **Bun** |
| `personel/` | Aplikasi web personel & atasan langsung (SPA mobile-first) | Svelte 5, SvelteKit 3, Tailwind CSS 4, Leaflet â€” **Bun** |
| `robot/` | Aplikasi web Robot Absensi khusus superuser (absensi otomatis + jadwal PH/operasi/dinas luar/izin + kelola absensi) | Svelte 5, SvelteKit 3, Tailwind CSS 4, MediaPipe â€” **Bun** |
| `android/` | Aplikasi personel (absensi GPS, offline queue) | Kotlin, Jetpack Compose, OkHttp |
| `deploy/` | Docker Compose, nginx, backup, contoh env | Docker |

## Menjalankan

### 1. Basis data + API

```powershell
cd F:\absensi_polda_bali\deploy
copy .env.example .env          # sesuaikan password & JWT_SECRET
docker compose up -d db         # PostgreSQL 18 di port 5433

cd ..\backend
copy .env.example .env          # APP__DATABASE_URL ke port 5433
cargo run --bin seed -- --reset # data demo + contoh rencana draft/diajukan/perlu revisi
cargo run --bin seed -- --reset --personel-saja # 1 satker + akun personel saja, tanpa absensi/jadwal
cargo run                       # API di http://127.0.0.1:8080
```

Dokumentasi API interaktif: **http://127.0.0.1:8080/docs** (spesifikasi mentah di
`/api-docs/openapi.json`).

Akun demo (seed):

| Peran | Username / NRP | Password |
|---|---|---|
| Admin Sistem | `superuser` | `Superuser#2026` |
| Admin Polda | `admin_polda` | `AdminPolda#2026` |
| Admin Satker Polda | `admin_satker_polda` | `AdminSatker#2026` |
| Admin Polres | `admin_polres` | `AdminPolres#2026` |
| Admin Satker Polres | `admin_satker_polres` | `AdminSatker#2026` |
| Pimpinan Polda | `000002` | `Pimpinan#2026` |
| Pimpinan Polres | `000022` | `PimpinanPolres#2026` |
| Pimpinan Satker Polda | `000012` | `PimpinanSatker#2026` |
| Pimpinan Satker Polres | `000023` | `PimpinanSatker#2026` |
| Atasan | `000100` | `Atasan#2026` |
| Personel | `85000001` | `Polri#2026` |

> Kredensial di atas **hanya untuk development/seed**. Pada server produksi, ganti seluruh
> password demo (termasuk `superuser`) dan nonaktifkan akun yang tidak dipakai.

Admin memakai **username** dan hanya dapat login lewat dashboard web. Pimpinan memakai **NRP** dan
dapat login dashboard web maupun Android/iOS. **Atasan langsung dan personel** memakai Android,
iOS, atau **aplikasi web personel** (`personel/`); dashboard menolak login mereka dengan 403.

Bila database tidak perlu diisi data demo dan hanya memerlukan akun admin global, jalankan
`backend/sql/seed_admin_global.sql` (idempoten):

```bash
psql "$APP__DATABASE_URL" -f backend/sql/seed_admin_global.sql
```

Aplikasi web personel memakai kanal login `personel_web`: hanya akun personel (termasuk
atasan/pimpinan) yang diterima. Access token disimpan di memori dan refresh memakai cookie
httpOnly (`device_id = "web-personel"`). Aplikasi iOS memakai kanal `ios` dengan
`device_id = "ios-<uuid>"` dan menyimpan token di Keychain.

Deteksi lokasi tiruan diatur server: `APP__MOCK_LOCATION_POLICY=flag` untuk development
(simpan + `perlu_verifikasi`) dan `reject` untuk produksi (HTTP 422). Panduan lengkap:
[`docs/fake-gps.md`](docs/fake-gps.md).

Liveness Strong Point/absensi bersifat opsional di server pada default
(`APP__ABSENSI_REQUIRE_LIVENESS=false`, `APP__STRONG_POINT_REQUIRE_LIVENESS=false`) agar
kompatibel dengan aplikasi lama. Set keduanya ke `true` setelah aplikasi Android/iOS baru
tersebar untuk mewajibkan selfie + metadata liveness lulus (HTTP 422 bila tidak ada).

Data demo ada di database `kinerja_db`. Untuk uji otomatis gunakan database terpisah
`kinerja_test` (lihat `tools/uji/api-smoke.js`).

Seed menyertakan contoh rencana kerja untuk akun `85000001` pada tiga status:
**Draft** (dapat diubah/diajukan), **Diajukan** (menunggu persetujuan atasan), dan
**Perlu Revisi** (dengan catatan atasan), di samping dua rencana yang sudah disetujui.
Ada juga satu rencana `diajukan` milik atasan `000100` yang ditujukan ke pimpinan `000002`,
untuk menguji rantai dual-role (atasan sekaligus bawahan).

Contoh hasil kerja dan output juga tersedia: hasil `draft`, `diajukan`, `perlu_revisi`, dan
`terverifikasi`, serta output `draft`, `dalam_verifikasi` (PDF + PNG), `perlu_revisi`, dan
`disetujui` — semuanya dapat dibuka dari tab Hasil/Output Android tanpa membuat data baru.

Pengajuan contoh juga dilengkapi lampiran nyata di folder upload:

- `85000001` — Patroli siber media sosial: **PDF + PNG**.
- `85210022` (personel lain) — Pengungkapan jaringan penipuan daring: **PDF + PNG**.
- `000100` — Supervisi penyelesaian perkara: **PDF**.
- `85000001` — Sosialisasi pencegahan penipuan daring: **PDF** (status perlu revisi).
- `85000001` — Penyelesaian berkas perkara tahap 1: **PDF** (status disetujui, untuk uji detail pasca-persetujuan).

### 2. Dashboard (Bun)

```powershell
cd F:\absensi_polda_bali\dashboard
bun install                    # wajib Bun; jangan memakai npm/package-lock.json
bun run dev                    # http://localhost:5173 (proxy /api → :8080)
bun run check                  # type-check Svelte/TS
bun run build                  # hasil statis di dashboard/build
```

> Catatan: shell mesin pengembangan ini menetapkan `NODE_ENV=production`, sehingga
> `npm install` akan melewati devDependencies. Bun tidak terpengaruh.
>
> **Ekspor PDF dashboard** (mis. Rencana Kerja) dirender server memakai **Chrome/Edge
> headless**. Pastikan salah satunya terpasang; lokasi dideteksi otomatis, atau set
> `APP__CHROME_PATH` di `backend/.env` (contoh ada di `backend/.env.example`).

### 3. Aplikasi web personel (Bun)

```powershell
cd F:\absensi_polda_bali\personel
bun install                    # lockfile resmi: bun.lock
bun run dev                    # http://localhost:5174 (proxy /api → :8080)
bun run check
bun run build                  # hasil statis di personel/build
```

Aplikasi ini memakai desain mobile-first dengan bottom navigation dan alur yang sama dengan
Android: Beranda, Absensi, dan Strong. Halaman Rencana/Hasil/Output/Persetujuan masih ada di
disk tetapi tidak dijangkau navigasi. Untuk produksi, sajikan isi `personel/build` pada
host/port terpisah. Contoh: salin ke `deploy/data/web-personel/` lalu jalankan
`docker compose up -d web-personel` (port default `8089`).

> Web personel **wajib memakai HTTPS** di produksi (kecuali `localhost`) agar browser
> mengizinkan geolocation dan kamera.

### 4. Aplikasi Robot Absensi (Bun)

```powershell
cd F:\absensi_polda_bali\robot
bun install                    # lockfile resmi: bun.lock
bun run dev                    # http://localhost:5175 (proxy /api → :8080)
bun run check
bun run build                  # hasil statis di robot/build
```

Aplikasi terpisah khusus **superuser** (`admin_sistem`) untuk mengelola absensi otomatis
anggota tertentu: rentang jam masuk/pulang kantor, foto wajah referensi yang dipotong pas
wajah, jadwal PH/Operasi/Dinas Luar/Izin/Cuti/Sakit, serta halaman tambah/edit/hapus absensi. Detail
lengkap: [`docs/robot-absensi.md`](docs/robot-absensi.md). Untuk produksi, salin isi
`robot/build` ke `deploy/data/web-robot/` lalu jalankan `docker compose up -d web-robot`
(port default `8090`).

### 5. Aplikasi Android

```powershell
cd F:\absensi_polda_bali\android
.\gradlew.bat :app:assembleProduksiDebug
# APK: app\build\outputs\apk\produksi\debug\app-produksi-debug.apk

# opsional: uji di emulator
adb install -r app\build\outputs\apk\produksi\debug\app-produksi-debug.apk
```

Build Android memiliki dua **flavor**:

| Flavor | Server release | Application ID | Nama aplikasi |
|---|---|---|---|
| `produksi` | `https://absensi.jagradewata.id/api/v1/` | `id.jagradewata.siapbali` | SIAP Bali |
| `staging` | `https://absensi-staging.vinrul.my.id/api/v1/` | `id.jagradewata.siapbali.staging` | SIAP Bali Staging |

Build debug `produksi` memakai `http://10.0.2.2:8080/api/v1/` (emulator; dapat ditimpa dengan
`-PalamatDebug=http://<ip-pc>:8080/api/v1/`), sedangkan build debug `staging` memakai server
staging. Input alamat server di layar login sudah dihapus.

#### Build release (APK + AAB)

Signing release dibaca dari `android/keystore.properties` yang **tidak di-commit**.
Salin contohnya lalu isi nilainya:

```powershell
cd F:\absensi_polda_bali\android
copy keystore.properties.example keystore.properties
notepad keystore.properties
```

```properties
storeFile=E:/new_disposisi/siopa.jks
storePassword=...
keyAlias=siopa
keyPassword=...
```

Build release produksi (APK + AAB):

```powershell
.\build-release.bat
# APK  : app\build\outputs\apk\produksi\release\app-produksi-release.apk
# AAB  : app\build\outputs\bundle\produksiRelease\app-produksi-release.aab
```

Build release staging untuk testing (APK, applicationId `id.jagradewata.siapbali.staging`):

```powershell
.\build-staging.bat
# APK  : app\build\outputs\apk\staging\release\app-staging-release.apk
```

APK release produksi memakai `applicationId` `id.jagradewata.siapbali` (tanpa `.debug`),
sedangkan staging memakai `id.jagradewata.siapbali.staging` sehingga keduanya dapat terpasang
berdampingan. Untuk produksi dan staging, server memakai HTTPS dan
`src/main/res/xml/network_security_config.xml` menetapkan `cleartextTrafficPermitted="false"`.
Build debug memakai override `src/debug/res/xml/network_security_config.xml` yang masih
mengizinkan HTTP untuk emulator (`http://10.0.2.2:8080`).

#### Publikasi Google Play

AAB release siap unggah ada di `app/build/outputs/bundle/produksiRelease/app-produksi-release.aab`. Panduan
lengkap (store listing, data safety, content rating, akun peninjau, checklist) ada di
`docs/play-store.md`. Ikon, feature graphic, dan screenshot ada di `store/play/`. Kebijakan
privasi dan halaman hapus data ada di `dashboard/static/` dan harus di-deploy ke VPS sebelum
mengisi URL privasi di Play Console.

#### Menjalankan emulator & memasang APK lewat command line

Pastikan backend sudah berjalan di `http://127.0.0.1:8080` (emulator mengaksesnya lewat
`10.0.2.2`). Jalankan dua terminal terpisah: satu untuk emulator, satu untuk `adb`.

```powershell
# 1. Lihat AVD yang tersedia
emulator -list-avds

# 2. Jalankan emulator (contoh: AVD API 36; sesuaikan nama AVD)
emulator -avd Pixel_Fold -gpu host -cores 4 -memory 4096

# 3. Terminal lain: tunggu emulator siap
adb wait-for-device
adb shell getprop sys.boot_completed   # keluaran "1" berarti sudah siap
adb devices                            # harus tampil "emulator-5554  device"
```

Jika `emulator`/`adb` tidak ada di `PATH`, panggil langsung dari Android SDK:

```powershell
$sdk = "$env:LOCALAPPDATA\Android\Sdk"
& "$sdk\emulator\emulator.exe" -avd Pixel_Fold -gpu host -cores 4 -memory 4096
& "$sdk\platform-tools\adb.exe" devices
```

Setelah emulator siap, build dan pasang APK dari root proyek:

```powershell
cd F:\absensi_polda_bali\android
.\gradlew.bat :app:assembleProduksiDebug

# APK debug memakai applicationId id.jagradewata.siapbali.debug
adb install -r app\build\outputs\apk\produksi\debug\app-produksi-debug.apk

# Buka aplikasi tanpa menyentuh layar
adb shell am start -n id.jagradewata.siapbali.debug/id.polri.poldabali.kinerja.MainActivity
```

Perintah pemeliharaan yang sering dipakai:

```powershell
# Hapus data aplikasi (sesi login & wizard izin kembali awal)
adb shell pm clear id.jagradewata.siapbali.debug

# Copot aplikasi dari emulator
adb uninstall id.jagradewata.siapbali.debug

# Matikan emulator
exit   # pada terminal emulator, atau:
adb -s emulator-5554 emu kill
```

Catatan:

- `seed --reset` mengganti id personel sehingga **sesi Android lama dapat gagal**; login ulang
  dengan akun demo (mis. `85000001` / `Polri#2026`).
- Jika `adb install` menolak karena versi lama berbeda tanda tangan, jalankan
  `adb uninstall id.jagradewata.siapbali.debug` lalu pasang ulang.
- Emulator berjalan lebih cepat dengan `-gpu host -cores 4 -memory 4096`; bila emulator crash,
  ganti ke `-gpu swiftshader_indirect`.

### 6. Fake server / jam server palsu (development)

Backend dapat memakai tanggal dan jam palsu untuk menguji absensi tanpa mengubah jam
komputer. Fitur ini **hanya untuk development** dan hanya aktif bila
`APP__ALLOW_FAKE_TIME=true` pada `backend/.env`.

```env
# backend/.env
APP__ALLOW_FAKE_TIME=true
```

Jalankan API seperti biasa, lalu gunakan perintah `fake` dari terminal lain:

```powershell
cd F:\absensi_polda_bali\backend

# aktifkan jam palsu: 20 November 2026 pukul 07:45 WITA
cargo run --bin fake -- 20-11-2026 07:45

# cek jam yang sedang dipakai
cargo run --bin fake -- status

# kembalikan ke jam sistem
cargo run --bin fake -- reset
```

Format tanggal `DD-MM-YYYY` dan jam `HH:MM`. Zona waktu default `Asia/Makassar` (WITA);
opsional gunakan `--zona Asia/Jakarta` atau `--zona Asia/Jayapura`:

```powershell
cargo run --bin fake -- 20-11-2026 07:45 --zona Asia/Jakarta
```

Catatan penting:

- API harus **sudah berjalan** (`cargo run`) karena perintah `fake` mengirim ke endpoint
  development `/api/v1/dev/waktu`; tidak perlu restart API saat mengganti jam.
- Gunakan `--bin fake --`, bukan `-p fake`; proyek ini bukan workspace Cargo.
- Jam palsu memengaruhi tanggal/jam absensi, `GET /absensi/hari-ini`, validasi tanggal,
  dan periode berjalan. Produksi tetap memakai jam sistem karena
  `APP__ALLOW_FAKE_TIME` default `false` dan route `/dev/*` tidak dipasang.
- Override hilang saat proses API di-restart.
- Data seed demo sudah memiliki absensi tanggal 1–16 November 2026. Untuk menguji
  "belum absen" dari nol, pilih tanggal setelahnya, misalnya **20-11-2026**;
  tanggal **11-11-2026** sudah berisi data contoh.

## Fitur utama

- **Organisasi 3 level**: Polda → Polres → Satker, dengan 12 peran ber-scope
  (admin/pimpinan Polda, Polres, dan Satker).
- **Akun admin terpisah**: admin memakai username (tanpa NRP), hanya login dashboard web,
  dan dikelola di halaman **Akun Admin**; personel (termasuk pimpinan) memakai NRP dan
  dikelola di halaman **Data Personel**. Form personel meminta NRP, nama, pangkat (combobox
  22 tingkat Polri termasuk Brigpol, 17 pangkat ASN/PNS, atau 4 golongan PPPK: III, V, VII, IX),
  jabatan, satker, dan atasan — tanpa unit/email.
- **Pagination seragam**: semua tabel daftar di dashboard memakai komponen `Pagination`
  (10 baris per halaman); modul besar memakai pagination server-side.
- **Master & jam kerja**: tambah/ubah satker, zona waktu (WIB/WITA/WIT), jam masuk/pulang,
  hari kerja, dan jam pulang Sabtu untuk hari kerja setengah hari (mis. 10:00/12:00).
- **Titik dinas dengan peta interaktif**: tambah/edit titik langsung di peta OpenStreetMap
  (klik atau geser penanda), lingkaran radius, dan input koordinat manual tetap tersedia.
- **Kartu QR titik dinas**: cetak kartu per titik atau massal per satker dari halaman Titik
  Dinas. QR berisi kode titik yang stabil. Aplikasi Android mewajibkan scan QR **hanya untuk
  absensi Dinas Kantor** (check-in/check-out); QR harus cocok dengan titik terdekat. Strong point
  dan status lain tidak memakai QR, dan validasi lokasi tetap menjadi penentu.
- **Absensi**: GPS radius 20 m (validasi server), 8 status kehadiran (termasuk PH/Perintah Hadir
  pada absensi harian), selfie wajib dengan deteksi wajah MediaPipe di perangkat, deteksi mock
  location, antrean offline + sinkronisasi otomatis.
- **Alur absensi Android**: satu tab **Absensi** dengan wizard **pilih status → ambil GPS/radius →
  ambil selfie → kirim**. Status tersedia: Dinas Kantor, Dinas Luar, PH/Strong Point, Piket/Shift,
  Operasi/Pam, Cuti, Izin, dan Sakit. Bila masih ada check-in terbuka, scan berikutnya otomatis
  menjadi check-out tanpa memilih status. **Dinas Luar wajib check-out**; piket/operasi yang
  check-out pada hari berikutnya menandai hari itu sebagai **lepas dinas**. Tab **Strong** dihapus;
  jadwal strong point tampil di Beranda dan diproses lewat tab Absensi.
- **Tracking lokasi 1 jam**: setelah check-in, aplikasi mengirim titik lokasi terakhir setiap
  jam (WorkManager + izin lokasi latar belakang) dan berhenti pukul 17.00 WITA atau saat
  check-out. Dashboard memiliki halaman **Tracking Personel** berisi peta, lokasi terakhir,
  waktu, dan akurasi anggota.
- **Wizard izin**: penjelasan lokasi, lokasi latar belakang (tracking), kamera, notifikasi,
  WorkManager, dan penyimpanan sebelum login. 
- **Kebijakan fake GPS**: Android mendeteksi `Location.isMock`/`isFromMockProvider`, menampilkan
  peringatan bila Developer Options atau aplikasi mock dipilih, lalu mengirim `is_mock_suspect`.
  Server memakai `APP__MOCK_LOCATION_POLICY=flag` (development: simpan + `perlu_verifikasi`) atau
  `reject` (produksi: HTTP 422). Detail dan cara uji ada di [`docs/fake-gps.md`](docs/fake-gps.md).
- **Strong Point v2**: titik strong point dapat dimiliki **Polda/Polres/satker** (satker tanpa titik
  sendiri memakai titik induk), **penempatan anggota boleh beberapa titik per anggota**, dan jadwal
  disusun **per bulan** dengan sesi pagi/sore serta jam per sesi. Tab Jadwal memakai filter **bulan**
  (tanggal 1–akhir bulan).
- **Akses dashboard berjenjang**: `admin_sistem`/`admin_polda` penuh; admin satker Polda,
  admin Polres, dan admin satker Polres dapat mengelola master data, jadwal, penempatan, dan titik
  strong point dalam cakupan satkernya, tetapi tanpa dashboard/peta/tracking; role `pimpinan` hanya
  kartu ringkasan + peta. Radius titik dinas dan strong point hanya dapat diubah admin global atau
  admin Polda (default 20 m).
  Titik pada jadwal ditentukan **otomatis dari penempatan anggota**; form jadwal tidak memilih
  titik. Modal penempatan langsung memilih **satker → titik → checkbox anggota** (tanpa level).
  `POST /ph/jadwal/salin` menyalin jadwal bulan sebelumnya (dipetakan per hari + urutan minggu).
  Jika admin lupa menyusun jadwal bulan berjalan, sistem otomatis memakai jadwal bulan sebelumnya
  dan menandainya di dashboard; `GET /ph/jadwal/status` mengingatkan penyusunan bulan depan.
  Satu jadwal = satu sesi + satu titik; check-in/check-out wajib lokasi dan radius. Check-in dibuka
  30 menit sebelum jam mulai dan ditutup di jam selesai; check-out sesi sampai 23:59. Server mencatat
  **menit telat** dan **menit pulang cepat**; rekap per rentang tanggal menjumlahkannya. Absensi
  strong point juga dicerminkan ke absensi harian berstatus `ph`, sehingga kehadiran strong point
  dihitung sebagai kehadiran kantor. Bila sesi pagi lupa check-out dan sesi sore sudah dibuka,
  aplikasi memprioritaskan check-in sore dan sesi pagi ditandai **tidak check-out**. Hari libur
  nasional tidak mengubah jadwal strong point. Ekspor PDF jadwal berupa tabel
  Tanggal/Sesi/Jam/Titik/Regu/Anggota. Android & web personel menampilkan sesi hari ini dengan
  tombol kondisional dan antrean offline.
- **Pengingat jadwal tanpa FCM**: notifikasi lokal Android (WorkManager) H-1 19:00 dan
  60 menit sebelum jadwal.

**Modul kinerja/periode (Dorman — API & data tetap ada, menu dinonaktifkan):**

- **Rencana kerja**: wizard 4 langkah di Android (jenis → dasar SP/TOR → rincian kegiatan →
  lampiran), target kuantitas/kualitas/waktu, beberapa rincian kegiatan per rencana,
  lampiran multi-berkas, date picker untuk semua tanggal, serta simpan draf, ajukan ke atasan,
  dan perbaiki rencana yang diminta revisi dengan catatan persetujuan.
- **Persetujuan rencana**: atasan langsung — termasuk pimpinan yang ditunjuk sebagai `atasan_id` —
  dapat menyetujui, meminta revisi, atau menolak dari dashboard web maupun dari kartu
  **Persetujuan Rencana** di Beranda Android/tombol **Tinjau Persetujuan** pada tab Rencana.
  Lampiran PDF dirender langsung di aplikasi dan gambar dapat dibuka dengan pinch-zoom.
- **Hasil kerja & output**: realisasi + progres (slider 0–100), wizard 3 langkah dengan simpan
  draf dan kirim ke atasan, verifikasi berskor (slider 0–100), 8 jenis output, berkas bukti atau
  tautan, serta layar verifikasi untuk atasan langsung.
- **Penilaian, kesiapan periode, dan dashboard capaian**: kode, API, dan data tetap ada;
  menu Penilaian/Print Laporan/Kesiapan/Periode dihapus dari navigasi.

**Fitur aktif lainnya:**

- **Tracking lokasi personel**: menu **Absensi → Tracking Personel** (`/tracking`) menampilkan
  peta OpenStreetMap, lokasi terakhir, tanggal/jam, akurasi, dan status keterbaruan anggota;
  filter satker dan auto-refresh 60 detik. Data berasal dari worker Android 1 jam sekali
  selama personel bertugas (setelah check-in sampai 17.00 WITA).
- **Rekap absensi berbasis rentang tanggal**: tab **Rekap Kehadiran**, **Rekap Harian**,
  **Verifikasi**, dan **Detail per Orang** dengan filter terpisah. **Rekap Harian** menampilkan
  kartu satu tanggal (default hari ini) + filter satker: Tidak Absen, Jadwal PH (rincian Sudah/
  Belum PH), DK, DL, Piket, Operasi, Cuti, Izin, dan Sakit; klik kartu membuka daftar personel.
  Sub-tab **Peta** menampilkan marker lokasi check-in berwarna sesuai status, titik dinas +
  radius, dan strong point + radius, dengan basemap Jalan/Satelit. Tab Rekap
  Kehadiran memiliki **Matriks Harian** (maks. 31 hari, status + jam + telat/pulang cepat per
  tanggal, klik sel untuk alamat & peta) dan **Ringkasan**; tersedia **PDF Ringkasan** serta
  **PDF Matriks Harian** (dibagi per minggu). Badge status dan penanda **TA/TC/TM** tampil
  terpisah (mis. **DK TC**); sesi strong point pagi/sore ditampilkan beserta realisasinya, dan
  jadwal PH tanpa absensi tampil **PH + TA**. Absen masuk/pulang pada tanggal yang sama digabung
  satu baris.
- **Profil & pengaturan Android**: avatar/foto profil mengikuti foto wajah pertama yang diunggah
  (tidak ada unggah foto profil terpisah), edit nama/pangkat (combobox 22 tingkat
  Polri termasuk Brigpol + 17 pangkat ASN/PNS + 4 golongan PPPK: III, V, VII, IX)/jabatan/telepon/email,
  ganti password, dan antrean offline. Alamat server ditentukan otomatis dari flavor/tipe build (produksi:
  debug `10.0.2.2`, release `absensi.jagradewata.id`; staging: `absensi-staging.vinrul.my.id`); input
  alamat server di layar login sudah dihapus. Form personel
  dashboard memakai **Combobox ber-pencarian** untuk pangkat, satker, dan atasan langsung;
  filter satker/personel pada Rekap Absensi dan Strong Point juga memakai combobox ber-pencarian.
- **Profil Saya di dashboard**: halaman `/profil` untuk admin & pimpinan dengan ganti password;
  setiap kolom password punya ikon mata tampil/sembunyikan. Avatar tampil di sidebar dan header
  mengikuti foto wajah pertama yang diunggah, dan ganti password mencabut seluruh sesi sehingga
  pengguna kembali ke halaman login. Unggah foto profil manual sudah dihapus dari semua platform.
- **Foto wajah personel (multi-upload)**: Data Personel → tombol **Foto** untuk mengunggah
  banyak foto wajah JPG/PNG (maks. 5 MB/foto, 10/unggahan, total 20/personel), melihat
  thumbnail, dan menghapus per foto. Foto pertama yang diunggah dipakai sebagai foto
  profil/avatar; tabel personel menampilkan foto pertama tersebut atau label **Belum** pada
  kolom **Foto Wajah**. Disimpan di `personel_foto_wajah` dan disiapkan untuk
  pencocokan wajah (face classification) tahap berikutnya.
- **Aplikasi web personel & atasan** (`personel/`): SPA mobile-first dengan bottom navigation
  **Beranda, Absensi, Strong**. Mencakup absensi dengan alur **status → scan QR titik
  dinas/apel → lokasi GPS → selfie → kirim** (kamera belakang, fallback jsQR, input kode
  manual) + peta OSM, antrean offline di browser, daftar sesi strong point hari ini + wizard
  (marker hijau, koordinat, akurasi, reverse-geocode), serta profil (foto wajah dengan avatar
  dari foto pertama, edit, ganti password dengan tombol mata). Halaman kinerja lama tidak dijangkau navigasi.
- **Dashboard baru**: filter tanggal + satker, kartu total/hadir/belum absen/telat/sesi strong
  point/cuti-izin-sakit, tabel strong point dan absensi hari itu. Sidebar: Dashboard, Master Data,
  Absensi, Strong Point (Jadwal/Rekap/Penempatan/Titik), Akun Admin.
- **Kalender hari libur**: libur nasional/cuti bersama dan libur khusus satker; tanggal libur
  otomatis dikeluarkan dari perhitungan absensi harian.
- **Branding**: logo **SIAP Bali** di login (terpusat), sidebar, kop laporan/PDF, aplikasi Android,
  favicon web, dan ikon launcher, dengan nama aplikasi Android **SIAP Bali**. Web personel memakai
  `personel/static/siap_bali_rev.png` di login/wizard/header dan judul halaman **SIAP Bali**.
  Judul **SIAP Bali** memakai subjudul **Sistem Informasi Absensi Parame Bali** di login Android
  dan dashboard. Password pada login Android dapat ditampilkan/disembunyikan lewat ikon mata.
- **Pembaruan Android**: saat aplikasi dibuka, Play In-App Updates (mode **IMMEDIATE**) memeriksa
  versi terbaru; bila ada, Play Store langsung menampilkan layar pembaruan dan aplikasi dimulai
  ulang. Hanya berlaku untuk instalasi dari Play Store, bukan APK sideload/debug.
- **Jam server palsu (development)**: `cargo run --bin fake -- DD-MM-YYYY HH:MM` mengubah jam yang
  dipakai backend untuk absensi; endpoint hanya aktif bila `APP__ALLOW_FAKE_TIME=true`.
- **Operasional**: audit log setiap mutasi, rate limit login 5/menit/IP, RBAC ber-scope,
  backup harian database + berkas.

## Aturan penilaian (ringkas)

> Modul penilaian **dorman** (API & data tetap ada, menu dinonaktifkan). Ringkasan ini
> dipertahankan untuk referensi bila modul diaktifkan kembali.

| Indikator | Bobot | Komponen |
|---|---|---|
| Absensi | 20% | Rata-rata skor harian; telat/pulang cepat −1 per 10 menit (maks 20); tanpa keterangan 0; libur nasional/cuti/izin/sakit netral; pada hari strong point telat kantor diabaikan bila check-in strong point |
| Rencana Kerja | 20% | Ketepatan 40% + kelengkapan 30% + kualitas 30% |
| Hasil Kerja | 30% | Kuantitas 40% + kualitas 30% + waktu 30% |
| Output | 30% | Kelengkapan 40% + kesesuaian 30% + keabsahan 30% |

Kategori: **Sangat Baik ≥ 95**, **Baik 90–94,99**, **Cukup 80–89,99**,
**Perlu Pembinaan < 80**. Detail rumus ada di `docs/penilaian.md`.

## Verifikasi yang sudah dilakukan

- `cargo test` → **40 test lulus** (geofence, scoring, deteksi berkas, kanal login, policy mock GPS, penanda matriks TA/TC/TM dan sesi strong point).
- `bun tools/uji/api-smoke.js` → **89/89 cek lulus** pada database uji `kinerja_test`:
  RBAC ber-scope, pembatasan login dashboard (pimpinan/admin vs atasan/personel), kanal
  `personel_web` (personel & atasan 200, admin 403), CRUD satker/personel/admin, titik dinas
  (termasuk ubah jenis & koordinat), zona waktu & jam Sabtu, kanal login Android, tutup/buka
  periode, kesiapan satker, kalender libur, jadwal & absensi PH, jam server palsu, verifikasi,
  foto dokumentasi, rekap, penandaan **TA/TC** dan sesi strong point pagi/sore pada matriks
  kehadiran, jadwal mendatang yang tidak ditandai TA, dan penandaan mock GPS pada policy `flag`.
- `bun tools/uji/openapi-check.js` → JSON valid, semua `$ref` ada (96 path).
- `bun run check` → 0 error · `bun run build` → sukses (dashboard dan `personel/`).
- Login `personel_web` diuji pada API: atasan & personel 200, admin 403, refresh cookie 200.
- `gradlew :app:assembleDebug` → APK debug terbentuk (7 tab, termasuk PH).
- Emulator Pixel 6a: login, absen GPS, dan navigasi modul utama.
- Chrome headless: login, Beranda, Absensi, Strong, wizard Rencana, Persetujuan, dan Profil
  aplikasi `personel/` tampil tanpa error pada lebar 500 px.

## Catatan teknis penting

- **Versi dipin & diverifikasi**: axum 0.8.9, sqlx 0.9.0 (butuh Rust ≥ 1.94), tower-http 0.7.1,
  Svelte 5.57, SvelteKit 3.2, Tailwind 4.3, Vite 8.3, Bun 1.4, AGP 9.0.1, Gradle 9.3,
  Compose BOM 2025.06.01, Kotlin 2.4.21, OkHttp 4.12.
- **SvelteKit 3** tidak lagi memakai `svelte.config.js`; konfigurasi (adapter static) berada di
  `vite.config.ts`, dan alias `$lib` diganti subpath `#lib` (didefinisikan di `package.json`).
- **AGP 9** mengaktifkan DSL baru + Kotlin built-in. Proyek ini memakai opt-out resmi
  (`android.newDsl=false`, `android.builtInKotlin=false`) agar DSL klasik tetap dipakai.
  AGP 9.5 memerlukan Gradle lebih baru dari 9.3, dan AGP 9.1+ menuntut `compileSdk 37`
  (platform 37 belum tersedia di SDK manager), sehingga dipin ke **AGP 9.0.1 + Gradle 9.3 +
  compileSdk 36**.
- **HTTP client Android memakai OkHttp, bukan Ktor**: `ktor-client-core-jvm` 3.2.0 mengandung
  nama kelas dengan spasi sehingga gagal di-dex untuk `minSdk 26`.
- **Absensi offline** disimpan di DataStore (JSON antrean) dan dikirim `WorkManager`.
  Deviasi dari rencana awal (Room) diambil agar tidak menambah ketergantungan KSP; sifatnya
  tetap durable dan idempoten karena memakai `client_uuid`.
- **Token**: access token di memori, refresh token di DataStore privat. Backend juga menerima
  `refresh_token` di body agar klien mobile bisa memperbarui sesi tanpa cookie.
- **Berkas**: foto absensi maks 5 MB (JPG/PNG, dikompres di klien), lampiran rencana 10 MB,
  bukti output 50 MB. Validasi tipe memakai magic bytes, bukan ekstensi.

## Keamanan & operasional

- RBAC ber-scope: personel hanya melihat datanya, atasan melihat satuan kerjanya,
  admin/pimpinan melihat sesuai cakupan satker (Polda/Polres/Satker), admin global penuh.
- Setiap mutasi (`POST/PUT/PATCH/DELETE`) otomatis dicatat ke `audit_log`
  (aktor, aksi, entitas, IP, user agent, status) dan dapat ditelusuri admin global maupun
  admin Polda lewat halaman **Pengaturan → Audit Log**.
- Rate limit: login 5/menit/IP, endpoint lain 120/menit/IP (HTTP 429 + `Retry-After`).
- Untuk produksi: aktifkan HTTPS (`APP__COOKIE_SECURE=true`), ganti `JWT_SECRET`,
  ganti seluruh password demo, dan set `cleartextTrafficPermitted=false` pada
  `network_security_config.xml`.
- Backup harian:

  ```bash
  cd deploy
  chmod +x backup.sh      # sekali saja di server Linux
  ./backup.sh             # database + unggahan, retensi 30 hari
  ```

  Cara restore ada di komentar bagian bawah `deploy/backup.sh`.

## Deploy VPS

Panduan lengkap (systemd, nginx mTLS Cloudflare, dashboard di `/var/www/absensi`, web
personel di `/var/www/personel`, backup, dan pemecahan masalah) ada di
[`docs/deploy-vps.md`](docs/deploy-vps.md).

Ringkasnya, API berjalan di `127.0.0.1:7085` sebagai layanan systemd, kedua SPA disajikan
nginx pada `absensi.jagradewata.id` dan `personel.jagradewata.id`, dan database diisi dengan
profil khusus server:

```bash
sudo -u absensi bash -c 'set -a; . /etc/absensi/absensi.env; set +a; /opt/absensi/seed --reset --vps'
```

Profil `--vps` hanya mengisi Polda Bali + Ditreskrimsus, absensi & rekap strong point tanggal
1–19, jadwal strong point tanggal 1–akhir bulan (Regu 1/Regu 2), serta contoh rencana, hasil,
dan output pada status draft/revisi/disetujui. Seed development tanpa `--vps` tetap mengisi
seluruh satker.
