# App Store & TestFlight — SIAP Bali (iOS)

Dokumen ini adalah runbook rilis iOS. Status terakhir: **29 Desember 2026, 07.04 WITA — build `1.0.2 (4)` diunggah ke App Store Connect (delivery `ed398ef4-efba-4906-94a9-7f5f9fd4751e`, status `PROCESSING`) untuk resubmission versi `1.0.2` yang ditolak. Di App Store Connect: tunggu processing, buka halaman **iOS App Version 1.0.2**, ganti build 3 dengan build 4, klik **Update Review**, lalu balas pesan 5.1.1(iv).**

## 1. Identitas build

| Item | Nilai |
|---|---|
| Nama tampilan | **SIAP Bali** |
| Apple ID pengembang | `nuwiarul@gmail.com` |
| Team | Nur Widyastomo |
| **Team ID** | `NNLKN2Q54M` |
| Bundle ID | `id.jagradewata.siapbali` |
| Bundle ID staging | `id.jagradewata.siapbali.staging` (nama **SIAP Bali Staging**) |
| Version / Build | `1.0.2` / `4` di `ios/project.yml` (resubmission versi `1.0.2` yang ditolak pada build 3; sebelumnya `1.0.1` / `2` dan `1.0.0` / `1`; build `1.0.3` / `4` sempat diunggah lalu tidak dipakai) |
| Deployment target | iOS 16.0 |
| Perangkat | iPhone, portrait |
| Server produksi | `https://absensi.jagradewata.id/api/v1/` |
| Server staging | `https://absensi-staging.vinrul.my.id/api/v1/` |
| Ikon | 1024×1024, tanpa alpha |
| Kanal login | `client=ios` |
| Device ID | `ios-<UUID>` stabil di Keychain |

Signing otomatis sudah dikunci di `ios/project.yml`:

```yaml
CODE_SIGN_STYLE: Automatic
DEVELOPMENT_TEAM: NNLKN2Q54M
```

## 2. Archive dan export

Skrip otomatis (menjalankan `xcodegen generate`, archive, verifikasi Info.plist, export IPA):

```bash
cd ios
bash build-release.sh   # produksi: scheme SiapBali/Release, IPA -> DerivedData/Export/
bash build-staging.sh   # staging : scheme SiapBaliStaging/Staging, IPA -> DerivedData/Export-staging/
```

Perintah manual produksi (setara dengan skrip):

```bash
cd ios
xcodegen generate

xcodebuild -project SiapBali.xcodeproj \
  -scheme SiapBali \
  -configuration Release \
  -destination 'generic/platform=iOS' \
  -archivePath DerivedData/Archives/SiapBali-produksi.xcarchive \
  -allowProvisioningUpdates archive

xcodebuild -exportArchive \
  -archivePath DerivedData/Archives/SiapBali-produksi.xcarchive \
  -exportOptionsPlist ExportOptions.plist \
  -exportPath DerivedData/Export \
  -allowProvisioningUpdates
```

Hasil yang sudah diverifikasi (29 Desember 2026, build `1.0.2 (4)`):

- Unit test: **102/102 lulus** di simulator iPhone 15 Pro iOS 17.2 dengan deployment target 16.0.
- Archive: `ios/DerivedData/Archives/SiapBali-produksi.xcarchive`
- IPA: `ios/DerivedData/Export/SiapBali.ipa`
- Signature IPA: **Apple Distribution: Nur Widyastomo (NNLKN2Q54M)**
- Embedded profile: **iOS Team Store Provisioning Profile** dengan `beta-reports-active=true` dan `get-task-allow=false`
- Ikon: 1024×1024, `hasAlpha=no`
- `PrivacyInfo.xcprivacy` ikut masuk ke dalam IPA

Upload ke App Store Connect:

```bash
cd ios
xcodebuild -exportArchive \
  -archivePath DerivedData/Archives/SiapBali-produksi.xcarchive \
  -exportOptionsPlist ExportOptions-Upload.plist \
  -exportPath DerivedData/Upload \
  -allowProvisioningUpdates
```

**Upload 29 Desember 2026 pukul 07.04 WITA berhasil (build `1.0.2 (4)`).**

- Delivery UUID: `ed398ef4-efba-4906-94a9-7f5f9fd4751e`
- Status awal: `PROCESSING`
- App record: **SIAP Bali**, ID `6846654876`, bundle ID `id.jagradewata.siapbali`
- Build yang diunggah: `1.0.2 (4)` (version string `1.0.2`, build number 4)
- Tindakan di App Store Connect (halaman **iOS App Version 1.0.2** yang ditolak): setelah
  processing selesai, buka versi `1.0.2`, hapus build 3 (tombol minus) lalu pilih build **4**
  di bagian **Build**, klik **Save**, lalu **Update Review**. Tidak perlu membuat versi baru /
  mencari tombol **+**. Setelah itu balas pesan App Review memakai draft §7.1 (sebut build
  `1.0.2 (4)`).
- Catatan: build `1.0.3 (4)` (delivery `0a5ceab1-9a24-424b-8d8f-0152c0d55140`, diunggah
  29 Des 2026 06.46 WITA) sempat terunggah tetapi tidak dipakai karena halaman versi `1.0.2`
  hanya menerima build ber-version string `1.0.2`. Biarkan kadaluarsa/tidak dipilih.

Riwayat upload sebelumnya: **29 Desember 2026 pukul 06.46 WITA**, build `1.0.3 (4)`,
delivery `0a5ceab1-9a24-424b-8d8f-0152c0d55140` (tidak dipakai); **23 Desember 2026 pukul
20.50 WITA**, build `1.0.2 (3)`, delivery `91300a59-e528-4191-85e3-0e1bcbcaa1de` (ditolak
App Review 28 Des 2026); **22 Desember 2026 pukul 10.01 WITA**, build `1.0.1 (2)`,
delivery `886358d4-b001-4499-be90-605485a22253`; **13 Desember 2026 pukul 15.42 WITA**,
build `1.0.0 (1)`, delivery `81529fe9-c55f-4af3-893f-363bf7d189ec`, disubmit ke App Review
pukul 17.37 WITA dengan release method **manual**.

Catatan: untuk `destination=upload`, `-exportPath` tidak menghasilkan folder IPA;
log upload ada di folder sementara `SiapBali_*.xcdistributionlogs`.

## 3. Privacy manifest

File: `ios/SiapBali/Resources/PrivacyInfo.xcprivacy`.

Data yang dideklarasikan:

- Name
- Email Address
- Phone Number
- Precise Location
- Photos or Videos
- User ID
- Device ID

Semua data:

- linked to user: **ya**
- used for tracking: **tidak**
- purpose: **App Functionality**

Required reason API:

- `NSPrivacyAccessAPICategoryUserDefaults` → `CA92.1`

Tidak ada third-party SDK, analytics, iklan, atau pelacakan.

## 4. App Privacy di App Store Connect

Isi menu **App Privacy** dengan jawaban berikut:

| Pertanyaan | Jawaban |
|---|---|
| Do you or your third-party partners collect data from this app? | **Yes** |
| Data used to track you | **No** |
| Data linked to you | **Yes** |
| Data not linked to you | **None** |
| Third-party advertising | **No** |
| Third-party analytics | **No** |

Data types:

| Data type | Linked | Tracking | Purpose |
|---|---|---|---|
| Contact Info → Name | Yes | No | App Functionality |
| Contact Info → Email Address | Yes | No | App Functionality |
| Contact Info → Phone Number | Yes | No | App Functionality |
| Location → Precise Location | Yes | No | App Functionality |
| User Content → Photos or Videos | Yes | No | App Functionality |
| Identifiers → User ID | Yes | No | App Functionality |
| Identifiers → Device ID | Yes | No | App Functionality |

Data yang **tidak** dikumpulkan: health, fitness, payment, credit, sensitive info, contacts, email/text messages, audio, gameplay, browsing/search history, purchase history, product interaction, advertising data, crash/performance/diagnostic data.

Catatan:

- Selfie diproses di perangkat dengan Vision, lalu foto hasil crop diunggah untuk absensi.
- Lokasi diambil hanya saat pengguna menekan absensi, bukan background tracking.
- Foto profil dan selfie disimpan di server internal dengan kontrol akses.

## 5. App Store Connect — app record

1. Buka **https://appstoreconnect.apple.com** → **My Apps** → **+** → **New App**.
   Akun harus memiliki peran **Account Holder/Admin/App Manager** agar tombol **+** tersedia.
2. Platform: **iOS**.
3. Name: **SIAP Bali**.
4. Primary Language: **Indonesian**.
5. Bundle ID: `id.jagradewata.siapbali`.
6. SKU: misalnya `SIAPBALI-IOS-001`.
7. User Access: pilih akses penuh untuk akun Anda.
8. Jika nama **SIAP Bali** sudah dipakai akun lain, pilih nama lain (mis. **SIAP Bali Personel**);
   bundle ID tetap `id.jagradewata.siapbali`.
9. Setelah app record dibuat, ulangi upload di §2.

App record sudah dibuat pada 13 Desember 2026 (ID `6846654876`). Versi App Store
saat ini `1.0`; samakan menjadi `1.0.0` dengan build sebelum submit.

Metadata yang siap disalin ke App Store Connect ada di
[`app-store-metadata.md`](app-store-metadata.md).

### App Information

- Category: **Business** atau **Productivity**.
- Privacy Policy URL:
  `https://absensi.jagradewata.id/privacy-policy.html`
- Support URL:
  `https://absensi.jagradewata.id/privacy-policy.html#kontak`
- Marketing URL (opsional):
  `https://absensi.jagradewata.id`
- Account deletion URL:
  `https://absensi.jagradewata.id/hapus-data.html`
- Pricing and Availability → **iPhone apps on Mac**: matikan jika aplikasi tidak ingin
  tampil di Mac App Store (app record baru default-nya aktif).

## 6. TestFlight internal

Setelah upload dan processing selesai:

1. App Store Connect → app **SIAP Bali** → **TestFlight**.
2. Tunggu build `1.0.2 (4)` berstatus **Ready to Submit**/processing selesai.
3. Buka **Internal Testing** → **+** grup, misalnya `Pilot Polda Bali`.
4. Tambahkan tester internal menggunakan email Apple ID mereka.
5. Pilih build `1.0.2 (4)`.
6. Bagikan TestFlight link.
7. Internal tester tidak melewati App Review; build berlaku hingga 90 hari.

Daftar email Apple ID tester internal **belum tersedia**. Kirim daftar tersebut ke pengembang;
setiap tester harus sudah tergabung di App Store Connect (Users and Access) atau diundang
sebagai internal tester.

Jika build belum muncul:

- Pastikan app record memakai bundle ID yang sama.
- Cek email App Store Connect untuk status processing/export compliance.
- `ITSAppUsesNonExemptEncryption=false` sudah ada di Info.plist.

## 7. Review notes

Isi **App Review Information → Notes**:

```text
Aplikasi ini adalah aplikasi internal untuk personel Polda Bali yang telah
memiliki akun yang dibuat oleh admin satker. Tidak ada pendaftaran mandiri.

Akun demo:
NRP: 99999992
Password: <isi password demo langsung di App Store Connect; jangan simpan di repo>

Akun demo sudah diverifikasi dapat login dengan client=ios dan tidak meminta
ganti password. Kamera dipakai untuk scan QR titik dinas dan selfie absensi.
Lokasi hanya diambil saat pengguna menekan absensi; tidak ada background tracking.
Selfie diproses di perangkat (deteksi wajah), lalu diunggah ke server internal
https://absensi.jagradewata.id.

Data absensi Strong Point bergantung pada jadwal yang dibuat admin satker.
Untuk alur check-in baru diperlukan akun yang belum memiliki absensi hari ini
dan berada dalam radius titik yang ditentukan.
```

Password demo **tidak ditulis di repo**. Isi password akun demo langsung di App Store Connect.

### 7.1 Penolakan App Review 5.1.1(iv) — 28 Desember 2026

Submission ID `1a941bd6-073d-4d6e-ac93-40d1145947aa`, build `1.0.2 (3)`, perangkat
iPhone 17 Pro Max.

Apple menolak dengan Guideline 5.1.1(iv) (Legal – Privacy – Data Collection and Storage):
wizard izin menampilkan pesan kustom sebelum dialog izin sistem dengan tombol
**"Izinkan Lokasi"**, **"Izinkan Kamera"**, dan **"Aktifkan Notifikasi"**. Apple meminta tombol
dipakai kata netral seperti **"Continue"** atau **"Next"**.

Perbaikan yang diunggah di `1.0.2 (4)` (upload 29 Desember 2026 07.04 WITA,
delivery `ed398ef4-efba-4906-94a9-7f5f9fd4751e`):

- `ios/SiapBali/Features/Onboarding/PermissionWizardView.swift`: tombol pemicu izin di dalam
  kartu dihapus. Tombol utama wizard berlabel **Lanjut** dan saat ditekan memicu dialog izin
  iOS untuk lokasi/kamera/notifikasi bila status masih `notDetermined`; tidak ada lagi tombol
  berlabel "Izinkan"/"Aktifkan" sebagai pras-izin.
- Bila izin ditolak/dibatasi, halaman menampilkan penjelasan + tombol **Buka Pengaturan** ke
  Settings iOS; pengguna tetap boleh melanjutkan tanpa memberi izin.
- Teks kartu **Izin Aplikasi** di Profil tidak lagi menyuruh "Izinkan lewat tombol".
- `Info.plist` tetap memakai alasan penggunaan yang jelas (`NSCameraUsageDescription`,
  `NSLocationWhenInUseUsageDescription`, `NSPhotoLibraryUsageDescription`).
- `SiapBali.xcodeproj` diregenerasi dengan `xcodegen generate` (sebelumnya belum memuat
  `StatusPembaruan.swift` dan `LayarPembaruanView.swift` dari fitur gerbang versi).
- Verifikasi: `xcodebuild ... build` simulator lulus; **102 unit test lulus** di simulator
  iPhone 15 Pro iOS 17.2 (29 Desember 2026).

Draft balasan di App Store Connect (Reply to this message):

```text
Hello App Review,

Thank you for the feedback. We have fixed the pre-permission flow in the new build
(1.0.2 (4)) for version 1.0.2:

- The explanation screens no longer use an "Izinkan"/"Allow" button to trigger the system
  permission prompt. The button is now labeled "Lanjut" (Continue/Next) and only advances
  to the iOS system permission dialog for location, camera, and notifications.
- If a permission is denied, the app explains why it is needed and provides a button that
  opens the iOS Settings app for SIAP Bali.
- The Info.plist usage descriptions explain why camera access is needed (QR scan, selfie,
  face reference photo) and why location is needed (validating the duty point radius for
  attendance).

Please let us know if you need any other information.

Best regards,
[Pengembang]
```

Koreksi bila balasan sebelumnya sempat menyebut build `1.0.3 (4)` (29 Des 2026):

```text
Hello App Review,

A quick clarification to our previous reply: the fix is included in build 1.0.2 (4)
submitted for version 1.0.2 (replacing rejected build 1.0.2 (3)). The "1.0.3 (4)" number
mentioned earlier was an internal build label; the binary submitted for review is
1.0.2 (4) and contains the same permission-flow changes (pre-permission screen uses a
"Lanjut" / Continue button that opens the iOS system permission dialog, and a "Buka
Pengaturan" button opens iOS Settings when permission is denied).

Please review build 1.0.2 (4).

Best regards,
[Pengembang]
```

Risiko review yang perlu diselesaikan sebelum submit:

- Akun demo saat ini sudah memiliki check-in pada hari verifikasi. Reset data uji atau
  gunakan akun/hari lain agar reviewer dapat mencoba alur check-in.
- Alur absensi membutuhkan posisi di dalam radius titik dinas. Reviewer yang berada di luar
  lokasi hanya dapat menguji login, riwayat, profil, dan tampilan; jelaskan batasan ini di
  Review Notes agar tidak dianggap aplikasi tidak berfungsi.

## 8. Unlisted App Distribution

Berdasarkan panduan Apple:

1. App harus sudah ada di App Store **atau** siap didistribusikan dan sudah diajukan ke App Review.
2. Pada submission pertama, tulis di **Review Notes** bahwa app ditujukan untuk **unlisted distribution**.
3. Setelah app siap/diajukan, kirim permintaan **Unlisted App Distribution** melalui
   https://developer.apple.com/contact/request/unlisted-app-distribution/.
   Permintaan sebaiknya diajukan oleh **Account Holder**.
4. Apple akan menolak jika app belum diajukan ke App Review atau masih beta/prerelease.
5. Jika disetujui, distribution method berubah menjadi **Unlisted App** di **Pricing and
   Availability** dan berlaku untuk versi berikutnya.
6. Apple menghasilkan link langsung; link hanya bisa diakses orang yang memilikinya dan
   tidak muncul di pencarian/kategori/chart.
7. Siapkan alasan: aplikasi internal personel Polda Bali, bukan aplikasi publik.
8. Siapkan akun demo, privacy/support URL, dan surat kewenangan instansi bila diminta.
9. Cantumkan juga niat unlisted pada **Review Notes** submission pertama.

Alternatif untuk perangkat organisasi: **Apple Business Manager Custom Apps**.

## 9. Checklist

- [x] Team ID dan bundle ID
- [x] Version `1.0.2` / build `3` (dinilai App Review, ditolak 28 Des 2026)
- [x] Version `1.0.2` / build `4` di `ios/project.yml` untuk resubmission
- [x] Perbaikan Guideline 5.1.1(iv): tombol pras-izin memakai **Lanjut** (bukan "Izinkan")
- [x] `xcodegen generate` memperbarui `SiapBali.xcodeproj` (memuat file gerbang versi)
- [x] Ikon 1024 tanpa alpha
- [x] Permission strings kamera, lokasi, galeri
- [x] `PrivacyInfo.xcprivacy`
- [x] Archive Release
- [x] IPA tersigned Apple Distribution + profile TestFlight
- [x] 102/102 unit test lulus di simulator iPhone 15 Pro iOS 17.2 (29 Des 2026)
- [x] Upload build `1.0.2 (4)` ke App Store Connect (delivery `ed398ef4-efba-4906-94a9-7f5f9fd4751e`, 29 Des 2026 07.04 WITA, status `PROCESSING`)
- [ ] Build `1.0.2 (4)` selesai processing, dipilih di versi `1.0.2` (ganti build 3), lalu **Update Review** dan balas pesan 5.1.1(iv)
- [x] Build Debug terbaru dipasang di iPhone 13 fisik
- [x] Akun demo diverifikasi login
- [x] Privacy policy, support, dan hapus data URL aktif
- [x] Metadata App Store siap salin (`app-store-metadata.md`)
- [x] App Store Connect app record (ID `6846654876`)
- [x] Upload build `1.0.2 (3)` ke App Store Connect (delivery `91300a59-e528-4191-85e3-0e1bcbcaa1de`, 23 Des 2026 20.50 WITA)
- [x] Build `1.0.2 (3)` selesai processing, versi `1.0.2` dibuat, dan dinilai App Review 28 Des 2026
- [x] Perbaikan 5.1.1(iv) diverifikasi lewat build simulator + 102 unit test (29 Des 2026)
- [x] Build `1.0.2 (4)` diarsipkan & diunggah (29 Des 2026, delivery `ed398ef4-efba-4906-94a9-7f5f9fd4751e`)
- [x] Upload build `1.0.1 (2)` ke App Store Connect (delivery `886358d4-b001-4499-be90-605485a22253`, 22 Des 2026 10.01 WITA)
- [x] Build `1.0.0 (1)` selesai processing dan dipilih untuk versi
- [x] Versi App Store `1.0.0` disamakan dan disubmit ke App Review
- [ ] Reset/bersihkan data absensi akun demo sebelum review
- [ ] Internal tester ditambahkan
- [ ] TestFlight diterima tester
- [ ] Permintaan unlisted distribution
- [x] Screenshot minimal 6,1/6,3 inci tersedia (`docs/ios/screenshots/iphone-6.1-login.png`, `iphone-6.3-login.png`)
- [x] Screenshot Beranda/Absensi/QR ditambahkan (`iphone-6.1-beranda.png`, `iphone-6.1-absensi.png`, `iphone-6.1-qr.png`)
- [x] App Privacy di App Store Connect diisi dan dipublish
- [x] Submitted to App Review (13 Des 2026, 17.37 WITA)
- [ ] Review approved
- [ ] Unlisted distribution disetujui dan dirilis
