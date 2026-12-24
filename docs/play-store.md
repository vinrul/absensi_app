# Publikasi SIAP Bali ke Google Play Store

Panduan ini merangkum kesiapan teknis, aset yang sudah dibuat, langkah di Play Console,
serta keputusan yang harus diambil sebelum unggahan pertama.

> Status terakhir: 24 Desember 2026. Kode siap untuk rilis jembatan **versionCode 8 / versionName 1.6.0**
> (header versi `X-App-*`, penangkapan HTTP 426, dan layar pembaruan wajib untuk kanal Play/APK). AAB release
> bertanda tangan **versionCode 7 / versionName 1.5.0** sebelumnya sudah tersedia; aset store listing, kebijakan
> privasi, dan akun peninjau produksi sudah disiapkan.

---

## 1. Identitas aplikasi

| Item | Nilai |
|---|---|
| Nama tampilan | **SIAP Bali** |
| Application ID | `id.jagradewata.siapbali` |
| Version code / name | `8` / `1.6.0` (rilis jembatan; AAB 7/1.5.0 sebelumnya) |
| minSdk / targetSdk | 26 / 36 |
| Kanal login | Android (`client=android`) |
| Server produksi | `https://absensi.jagradewata.id/api/v1/` |
| Server staging (testing) | `https://absensi-staging.vinrul.my.id/api/v1/` (flavor `staging`, applicationId `id.jagradewata.siapbali.staging`) |
| AAB siap unggah | `android/app/build/outputs/bundle/produksiRelease/app-produksi-release.aab` (±37,2 MB) |
| APK uji release produksi | `android/app/build/outputs/apk/produksi/release/app-produksi-release.apk` |
| APK release staging | `android/app/build/outputs/apk/staging/release/app-staging-release.apk` |
| Sertifikat upload | `E:/new_disposisi/siopa.jks` (lewat `android/keystore.properties`) |

Build ulang kapan saja:

```powershell
cd F:\absensi_polda_bali\android
.\build-release.bat    # produksi: APK + AAB
.\build-staging.bat    # staging/testing: APK saja
```

AAB `7 / 1.5.0` sudah ditandatangani dengan sertifikat upload (SHA-256 `46:04:75…`); APK release
produksi dari build yang sama terverifikasi `application-id=id.jagradewata.siapbali`, `versionCode=7`,
`versionName=1.5.0`, dan `targetSdk=36`. Jalankan `build-release.bat` lagi untuk menghasilkan AAB/APK
rilis jembatan `8 / 1.6.0` sebelum menaikkan versi minimum di dashboard backend.

---

## 2. Keputusan penting sebelum unggah

### 2.1 Nama paket

`applicationId` final: **`id.jagradewata.siapbali`**, memakai domain pengembang. Nama paket
bersifat permanen setelah unggahan pertama. Identitas Play tidak memakai nama instansi, sehingga
listing tidak mengklaim afiliasi dengan Polda Bali/Polri. `namespace` internal Android masih
`id.polri.poldabali.kinerja`, tetapi yang menentukan identitas Play adalah `applicationId`.

Jika suatu saat ingin menerbitkan aplikasi resmi berlabel instansi, gunakan aplikasi dan akun
developer terpisah dengan izin resmi.

### 2.2 Tipe akun developer

Akun yang dipakai adalah **akun personal yang sudah lama**. Kewajiban closed testing (minimal
12 tester selama 14 hari) berlaku untuk akun personal **baru**; karena akun sudah lama,
kemungkinan besar kewajiban tersebut tidak berlaku. Tetap cek **Play Console → Testing
requirements** sebelum mengajukan produksi.

### 2.3 Akun peninjau (sudah dibuat di produksi)

Reviewer Google Play harus dapat masuk ke aplikasi. Akun uji khusus sudah dibuat di server
produksi:

```
NRP     : 99999999
Nama    : Peninjau Google Play
Satker  : DITRESKRIMSUS

Password disimpan terpisah dan hanya diisi di Play Console. Jangan menaruh password akun
produksi di repository.
```

Akun ini **hanya untuk peninjauan**. Nonaktifkan atau ganti password secara berkala setelah
aplikasi disetujui. Jangan memakai akun personel nyata.

### 2.4 Kebijakan privasi

Halaman sudah dibuat:

- `dashboard/static/privacy-policy.html` → `https://absensi.jagradewata.id/privacy-policy.html`
- `dashboard/static/hapus-data.html` → `https://absensi.jagradewata.id/hapus-data.html`

Keduanya ikut masuk ke `dashboard/build/` saat `bun run build`. **Belum ter-deploy**; saat ini
URL tersebut masih mengembalikan fallback SPA. Deploy dashboard ke VPS lalu pastikan halaman
benar-benar tampil (lihat §8).

### 2.5 Keamanan kredensial produksi

- Akun `superuser` produksi masih memakai password default yang tertulis di README. **Ganti
  segera** melalui **Profil Saya → Ganti Password** sebelum aplikasi dipublikasikan.
- Ganti atau nonaktifkan seluruh akun demo (`admin_polda`, `000002`, `85000001`, dan seterusnya)
  yang tidak diperlukan pada server produksi.
- Password akun peninjau **tidak disimpan di repo**; isi langsung di Play Console. Rotasi
  password setelah aplikasi disetujui.
- Jangan pernah commit `backend/.env`, `deploy/.env`, `android/keystore.properties`, atau berkas
  keystore.

### 2.6 Izin lokasi latar belakang (tracking)

Aplikasi mengirim titik lokasi terakhir maksimal **sekali per jam** memakai
`ACCESS_BACKGROUND_LOCATION`, hanya **setelah personel check-in** dan **berhenti pukul
17.00 WITA** atau saat check-out, untuk halaman **Tracking Personel**. Ini izin sensitif:

- Isi **Play Console → App content → Location permissions → Background location** dan
  jelaskan bahwa fitur dipakai untuk memantau anggota saat bertugas.
- Siapkan video singkat yang menunjukkan wizard izin, penjelasan tracking, dan halaman
  `/tracking`.
- Perbarui **Data safety** (lokasi perkiraan/tepat, termasuk latar belakang) dan kebijakan
  privasi.
- Jika reviewer menolak, opsi lanjutan: batasi tracking hanya saat ada check-in terbuka
  (on-duty) agar lebih mudah dijustifikasi.
- Pengguna dapat mencabut izin kapan saja; aplikasi berhenti mengirim lokasi secara otomatis.
- **Foreground service lokasi**: pemantauan radius strong point memakai foreground service
  bertipe `location` selama sesi terbuka. Isi **App content → Foreground service permissions →
  Location** dan jelaskan bahwa service berhenti saat check-out/akhir sesi. Teks siap pakai ada
  di `docs/play-store-permissions.md` §2.

---

## 3. Aset store listing (siap pakai)

Semua ada di `store/play/`:

| Berkas | Ukuran | Kegunaan |
|---|---|---|
| `icon-512.png` | 512×512 | Ikon aplikasi Play Store |
| `feature-graphic-1024x500.png` | 1024×500 | Feature graphic |
| `screenshot-1-beranda.png` | 720×1600 | Screenshot Beranda |
| `screenshot-2-absensi.png` | 720×1600 | Screenshot menu Absensi |
| `screenshot-3-validasi-gps.png` | 720×1600 | Screenshot validasi GPS |
| `screenshot-4-riwayat.png` | 720×1600 | Screenshot riwayat absensi |
| `icon.html`, `icon-foreground.html` | — | Sumber ikon pin netral untuk aplikasi Android |
| `icon-parame.html` | — | Sumber ikon Play Store dari `siap_bali_rev.png` |
| `feature-graphic.html` | — | Sumber feature graphic Play Store |

Persyaratan Play: ikon 512×512 PNG 32-bit, feature graphic 1024×500 PNG/JPEG, screenshot
minimal 2 (disarankan 4–8) dengan sisi 320–3840 px. Semua aset di atas memenuhi.

### 3.1 Kepatuhan Impersonation policy (ikon)

Versi pertama ditolak karena **Misleading Icon**: ikon lama memakai perisai, lambang, bintang,
dan pita yang menyerupai atribut instansi. Aset dipisahkan:

- **Materi Play Store** (ikon dan feature graphic) memakai `siap_bali_rev.png`: logo tanpa lambang
  instansi, dengan teks "Parame".
- **Aplikasi Android dan dashboard** tetap memakai logo netral pin + centang
  (`logo-siap-bali.png`) dan istilah **Personel**; aset ini tidak diunggah ke listing.
- **Web personel** memakai `siap_bali_rev.png` di halaman login dan header aplikasi, dengan
  judul **SIAP Bali**; aset ini tidak diunggah ke listing.
- Feature graphic dan keempat screenshot dibuat ulang dengan data seed netral
  (nama satker "Satuan Pusat" / "Direktorat Reserse", tanpa nama instansi).
- Aplikasi tetap tidak mengklaim afiliasi pemerintah; jawaban **Government apps** tetap **No**.
- Risiko: logo Play masih berbentuk perisai dengan pita merah-putih. Jika reviewer tetap
  menolak, ganti ikon listing dengan `store/play/icon-pin-1024.png` (pin + centang).

Saat mengunggah ulang: ganti ikon di **Store listing**, unggah AAB terbaru (`versionCode 7` /
`versionName 1.5.0`), lalu kirim ulang untuk review.

---

## 4. Copy-paste store listing

### Nama aplikasi (maks. 30 karakter)

```
SIAP Bali
```

### Deskripsi singkat (maks. 80 karakter)

```
Absensi GPS, strong point, dan rekap kehadiran parame.
```

### Deskripsi lengkap (maks. 4.000 karakter)

```
SIAP Bali (Sistem Informasi Absensi Parame Bali) adalah aplikasi absensi dan strong point untuk parame pada instansi yang menggunakan aplikasi. Aplikasi membantu pencatatan kehadiran berbasis lokasi, pelaksanaan strong point, serta pemantauan rekap kehadiran secara tertib dan transparan.

Fitur utama:
• Absensi berbasis GPS — check-in dan check-out dengan validasi lokasi dan radius titik dinas.
• Strong Point — jadwal pagi/sore, check-in dan check-out per sesi, serta pemantauan realisasi.
• Tracking lokasi — titik lokasi terakhir anggota dikirim setiap jam (dengan izin lokasi) untuk pemantauan di dashboard.
• Riwayat kehadiran — melihat absensi dan sesi strong point per tanggal.
• Foto dokumentasi — lampiran foto absensi/strong point (opsional).
• Bekerja offline — absensi tersimpan di perangkat lalu dikirim otomatis saat jaringan tersedia.
• Keamanan — sesi login aman dan data hanya dapat diakses parame serta pengelola yang berwenang.

Aplikasi ini diperuntukkan bagi parame yang telah memiliki akun dari admin instansi. Akun tidak dapat didaftarkan sendiri melalui aplikasi.

Catatan: beberapa fitur memerlukan izin lokasi, kamera, dan notifikasi. Izin lokasi hanya digunakan saat proses absensi/strong point, bukan untuk pelacakan terus-menerus.

Kebijakan privasi: https://absensi.jagradewata.id/privacy-policy.html
```

### Catatan rilis pertama (maks. 500 karakter)

```
Rilis perdana SIAP Bali: absensi GPS, strong point, riwayat kehadiran, mode offline, dan pengingat jadwal strong point.
```

### Kategori & tag

- Kategori: **Business**
- Tag yang disarankan: *Attendance*, *Workforce management*, *Business operations*
- Email kontak: `vinrul.id@gmail.com`
- Website: `https://absensi.jagradewata.id`
- Kebijakan privasi: `https://absensi.jagradewata.id/privacy-policy.html`

---

## 5. Langkah di Play Console

1. **Create app**
   - App name: `SIAP Bali`
   - Default language: Indonesian (Indonesia)
   - App or game: **App**
   - Free or paid: **Free**
   - Setujui declaration yang diminta.

2. **Dashboard → Store listing**
   - Isi nama, deskripsi singkat, deskripsi lengkap dari §4.
   - Unggah ikon, feature graphic, dan 4 screenshot.
   - Pilih kategori **Business**, isi email/website.

3. **App content**
   - **Privacy policy**: isi URL `https://absensi.jagradewata.id/privacy-policy.html`
     setelah halaman ter-deploy dan terverifikasi.
   - **App access**: pilih *All functionality is available with login* lalu isi akun peninjau
     dan langkah akses (lihat §7).
   - **Ads**: pilih **No ads**.
   - **Content rating**: isi kuesioner (lihat §6).
   - **Target audience**: pilih **18+** dan centang **Restrict users that Google has
     determined to be minors from my app**; aplikasi bukan untuk anak.
   - **News app**: No.
   - **Data safety**: isi sesuai §6.2.
   - **Government apps**: aplikasi tidak mengklaim afiliasi pemerintah; jawab sesuai fakta.
   - **Financial features**: tidak ada fitur keuangan (tidak ada opsi yang dicentang).
   - **Health apps**: **No** — bukan aplikasi kesehatan.
   - **Advertising ID**: **No** — aplikasi tidak memakai advertising ID.
   - **App category**: Business.

4. **Testing → Internal testing**
   - Buat release, unggah `app-produksi-release.aab`.
   - Tambahkan email Anda sebagai tester.
   - Bagikan link opt-in, pasang dari Play Store, lalu uji login + absensi + riwayat.

5. **Closed testing (bila diminta Play Console)**
   - Akun personal lama umumnya tidak terkena kewajiban 12 tester/14 hari. Jika Play Console
     menampilkan persyaratan tersebut, tambahkan tester dan jalankan sesuai petunjuk.

6. **Production**
   - Promote release dari testing, pilih negara **Indonesia**, isi catatan rilis.
   - Kirim untuk review. Waktu review biasanya beberapa hari; pantau email Play Console.

---

## 6. Formulir Play Console

### 6.1 App access (salin-tempel)

```
Aplikasi memerlukan akun parame yang dibuat oleh admin satker. Tidak ada pendaftaran mandiri.

Akun uji:
NRP: 99999999
Password: (isi password akun peninjau dari catatan internal; jangan simpan di repo)

Langkah:
1. Buka aplikasi dan selesaikan/lewati wizard izin (lokasi, lokasi latar belakang, kamera, notifikasi).
2. Masukkan NRP dan password di atas, lalu tekan Masuk.
3. Beranda menampilkan kehadiran hari ini dan jadwal strong point.
4. Buka tab Absensi → Mulai Absensi → pilih Dinas Luar (tidak wajib berada dalam radius) → Perbarui Lokasi → Lanjut ke Selfie → **Ambil Selfie** (wajah harus terlihat) → Kirim Absensi.
5. Buka Riwayat Absensi untuk melihat daftar kehadiran bulan berjalan.
6. Opsional: buka Profil → Tracking Lokasi untuk memastikan izin lokasi sepanjang waktu aktif; titik lokasi dikirim maksimal sekali per jam.

Catatan: akun ini hanya untuk peninjauan. Data absensi yang dikirim akan tercatat pada akun uji.
```

### 6.1b Kolom “Any other information required to access your app”

Pada form **App access**, pilih **All or some functionality is restricted**, lalu isi
field **Username** dengan NRP `99999999` dan **Password** dengan password akun peninjau.
Tempel teks berikut (483 karakter, batas 500) ke kolom
**“Any other information required to access your app”**:

```
Use the NRP and password above. There is no self-registration; admins create accounts.

Steps:
1. Complete the permission wizard (location, background location, camera, notifications).
2. Sign in with the NRP and password above.
3. Home shows today's attendance and strong point schedule.
4. Absensi → Mulai Absensi → Dinas Luar → Perbarui Lokasi → Ambil Selfie → Kirim Absensi.
5. Riwayat Absensi shows attendance history.
6. Profil → Tracking Lokasi shows the location permission.
```

Centang **“Sign in details in this declaration provide full access to all the features
and content within this app, including premium or paid content”** karena akun peninjau
dapat memakai seluruh fitur aplikasi Android (tidak ada konten berbayar).

### 6.2 Data safety

Pertanyaan **“Does your app collect or share any of the required user data types?”** → **Yes**.
Badge **Independent security review** dan **UPI Payments verified** tidak dicentang (opsional,
tidak relevan). Rincian tipe data:

| Pertanyaan / jenis data | Jawaban |
|---|---|
| Apakah aplikasi mengumpulkan atau membagikan data pengguna? | **Ya** |
| Nama | Dikumpulkan; tidak dibagikan; fungsi aplikasi & manajemen akun; wajib (dari admin) |
| ID pengguna (NRP) | Dikumpulkan; tidak dibagikan; fungsi aplikasi & manajemen akun; wajib |
| Surel | Dikumpulkan bila diisi; tidak dibagikan; profil; opsional |
| Nomor telepon | Dikumpulkan bila diisi; tidak dibagikan; profil; opsional |
| Foto | Dikumpulkan; tidak dibagikan; selfie bukti absensi (wajib untuk status presensi) dan foto profil; wajib untuk absensi, opsional untuk profil |
| Lokasi perkiraan | Dikumpulkan; tidak dibagikan; absensi dan tracking berkala; wajib untuk absensi, tracking memerlukan izin lokasi |
| Lokasi tepat | Dikumpulkan; tidak dibagikan; absensi dan tracking berkala; wajib untuk absensi, tracking memerlukan izin lokasi |
| Lokasi di latar belakang | Dikumpulkan; tidak dibagikan; titik lokasi terakhir maksimal sekali per jam setelah check-in sampai pukul 17.00 WITA untuk fitur Tracking Personel; dapat dimatikan lewat izin Android |
| Aktivitas dalam aplikasi | Dikumpulkan; tidak dibagikan; kategori **App activity → Other actions** untuk absensi, strong point, dan rekap; wajib |
| ID perangkat atau lainnya | Dikumpulkan; tidak dibagikan; keamanan sesi/login; wajib |
| Log crash / diagnostik | Tidak dikumpulkan |
| ID iklan | Tidak dikumpulkan |
| Data dienkripsi saat transit | **Ya** (HTTPS/TLS) |
| Pengguna dapat meminta penghapusan data | **Ya** — `https://absensi.jagradewata.id/hapus-data.html` |
| Akun dibuat di aplikasi? | Tidak; akun dibuat admin satker. Pada pertanyaan metode pembuatan akun, pilih **“My app does not allow users to create an account”**, lalu **Yes** pada login dengan akun eksternal dan centang **“Through employment, or enterprise accounts”** |

Kategori yang **tidak** dicentang: Financial info, Health, Messages, Audio, **Files and docs**
(wizard kinerja/lampiran tidak dijangkau dari UI versi ini), Calendar, Contacts, Web browsing,
Installed apps, Crash logs, Diagnostics, Advertising ID.

Catatan: penyedia tile peta (OpenStreetMap/Esri) menerima permintaan teknis untuk menampilkan
peta. Hal ini dijelaskan di kebijakan privasi. Jika tim Play meminta klarifikasi, jelaskan bahwa
penyedia peta hanya memproses permintaan teknis (service provider), bukan menerima data lokasi
terstruktur.

### 6.3 Content rating (IARC)

- Kategori kuesioner: **Utility, Productivity, Communication, or Other** → pilih **Utility**.
- Kekerasan, seksualitas, bahasa kasar, narkoba, perjudian: **Tidak**
- Konten buatan pengguna yang dibagikan publik: **Tidak**
- Membagikan lokasi ke pengguna lain: **Ya, terbatas ke atasan/admin internal** (jelaskan bila
  kuesioner menanyakan; bukan lokasi publik)
- Pembelian dalam aplikasi: **Tidak**
- Iklan: **Tidak**
- Akses web tanpa batas: **Tidak**
- Perkiraan rating: **Everyone / 3+**

Jawaban untuk bagian yang tampil di kuesioner:

| Bagian | Pertanyaan | Jawaban |
|---|---|---|
| Downloaded App | Apakah paket aplikasi memuat konten yang relevan dengan rating (kekerasan, seks, bahasa)? | **No** — hanya kode, logo, dan model deteksi wajah |
| User Content Sharing | Apakah pengguna dapat berinteraksi/bertukar konten lewat suara, teks, atau berbagi gambar/audio? | **No** — tidak ada chat, komentar, atau berbagi foto antar-pengguna; selfie hanya dikirim ke server untuk verifikasi absensi |
| Online Content | Apakah aplikasi menampilkan konten online buatan pengguna/pihak ketiga atau browser? | **No** — peta OSM hanya basemap, bukan konten yang dinilai |
| Promotion or Sale of Age-Restricted Products or Activities | Apakah mempromosikan/menjual produk terbatas usia (alkohol, tembakau, judi, senjata)? | **No** |
| Miscellaneous | Pembelian barang digital / hadiah uang, gift card, play-to-earn, NFT | **No** untuk semuanya |
| Miscellaneous | Apakah aplikasi berupa web browser atau search engine? | **No** |
| Miscellaneous | Apakah aplikasi terutama produk berita atau edukasi? | **No** |
| Miscellaneous | Apakah lokasi pengguna dibagikan ke pengguna lain? | **Yes** — hanya ke atasan/pimpinan/admin dalam satker yang sama saat bertugas, tidak publik; jelaskan bila ada kolom keterangan |

---

## 7. Checklist sebelum menekan Submit

- [ ] `applicationId` final `id.jagradewata.siapbali` dan AAB sudah di-build ulang.
- [ ] Kebijakan privasi & halaman hapus data sudah ter-deploy dan **isinya benar** (bukan
      fallback SPA).
- [ ] Akun peninjau `99999999` aktif dan bisa login di APK release (password di catatan internal).
- [ ] AAB `app-produksi-release.aab` diunggah (bukan APK) dan ditandatangani.
- [ ] `versionCode` dinaikkan untuk setiap unggahan berikutnya.
- [ ] Keystore `E:/new_disposisi/siopa.jks` dan `keystore.properties` di-backup aman.
- [ ] Ikon, feature graphic, dan minimal 2 screenshot terunggah.
- [ ] Data safety, content rating, ads, target audience, app access terisi.
- [ ] Internal testing lolos (login, absensi Dinas Luar **dengan selfie wajah terdeteksi**, riwayat).
- [ ] Deklarasi **background location** + video + Data safety lokasi diperbarui (fitur Tracking).
- [ ] Deklarasi **Foreground service permissions → Location** diisi (pemantauan radius strong point).
- [ ] Catatan rilis pertama diisi.

---

## 8. Deploy kebijakan privasi ke VPS

Dari mesin pengembang:

```bash
cd dashboard
bun run build
rsync -az --delete build/ user@vps:/tmp/dashboard-build/
```

Di VPS:

```bash
sudo rsync -a --delete /tmp/dashboard-build/ /var/www/absensi/
sudo chown -R www-data:www-data /var/www/absensi
```

Verifikasi (harus menampilkan judul halaman, bukan halaman login SPA):

```bash
curl -s https://absensi.jagradewata.id/privacy-policy.html | grep -q "Kebijakan Privasi SIAP Bali" && echo "privacy OK"
curl -s https://absensi.jagradewata.id/hapus-data.html | grep -q "Permintaan Penghapusan Data" && echo "hapus-data OK"
```

Jika `curl` masih mengembalikan HTML SPA (bukan teks kebijakan), berarti berkas belum tersalin.

---

## 9. Setelah tayang

- Pantau **Play Console → Quality → Android vitals** untuk crash/ANR.
- **Pembaruan otomatis**: aplikasi memakai Play In-App Updates mode **IMMEDIATE** dan memeriksa
  versi baru setiap kali dibuka. Bila tersedia, Play Store menampilkan layar pembaruan penuh lalu
  aplikasi dimulai ulang. Fitur ini hanya bekerja untuk aplikasi yang dipasang dari Play Store
  (bukan APK sideload atau build debug); Android tidak mengizinkan pemasangan sepenuhnya senyap
  dari dalam aplikasi.
- **Gerbang versi minimum server (HTTP 426)**: setiap request Android mengirim
  `X-App-Platform: android`, `X-App-Channel` (`play` bila pemasang `com.android.vending`, selain
  itu `apk`), `X-App-Version-Code`, dan `X-App-Version-Name`. Bila superuser mengisi versi
  minimum di dashboard **Pengaturan → Versi Aplikasi** dan saklar `APP__VERSION_GATE_ENABLED=true`,
  versi di bawah minimum ditolak 426 dan aplikasi menampilkan **layar pembaruan blocking**
  (tidak bisa dilewati): kanal `play` memakai Play In-App Updates/tautan Play Store; kanal `apk`
  mengunduh APK (opsional verifikasi SHA-256) lalu membuka pemasang sistem. Panduan lengkap:
  [`versi-aplikasi.md`](versi-aplikasi.md). Pastikan rollout Play Store sudah 100% dan APK
  sideload sudah tersedia sebelum menaikkan versi minimum.
- Naikkan `versionCode` dan `versionName` di `android/app/build.gradle.kts` untuk setiap rilis.
- Jangan pernah menghapus/kehilangan keystore upload; jika hilang, ajukan reset upload key
  melalui Play Console.
- Perbarui kebijakan privasi bila data yang dikumpulkan berubah.
- Ganti password akun peninjau secara berkala; nonaktifkan bila tidak lagi diperlukan.
- Simpan salinan AAB dan mapping ProGuard (bila minify diaktifkan) untuk setiap rilis.

---

## 10. Berkas terkait

- `android/app/build.gradle.kts` — applicationId, version, signing
- `android/build-release.bat` — build APK produksi + AAB release (`produksi`)
- `android/build-staging.bat` — build APK release staging/testing (`staging`)
- `android/keystore.properties` — kredensial keystore (jangan di-commit)
- `dashboard/static/privacy-policy.html` — kebijakan privasi
- `dashboard/static/hapus-data.html` — permintaan penghapusan data
- `store/play/` — ikon, feature graphic, screenshot, sumber HTML
- `docs/deploy-vps.md` — deployment server
