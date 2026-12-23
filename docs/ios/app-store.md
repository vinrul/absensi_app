# App Store & TestFlight — SIAP Bali (iOS)

Dokumen ini adalah runbook rilis iOS. Status terakhir: **23 Desember 2026, 20.50 WITA — build `1.0.2 (3)` diunggah ke App Store Connect (PROCESSING)**.

## 1. Identitas build

| Item | Nilai |
|---|---|
| Nama tampilan | **SIAP Bali** |
| Apple ID pengembang | `nuwiarul@gmail.com` |
| Team | Nur Widyastomo |
| **Team ID** | `NNLKN2Q54M` |
| Bundle ID | `id.jagradewata.siapbali` |
| Bundle ID staging | `id.jagradewata.siapbali.staging` (nama **SIAP Bali Staging**) |
| Version / Build | `1.0.2` / `3` (sebelumnya `1.0.1` / `2` dan `1.0.0` / `1`) |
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

Hasil yang sudah diverifikasi (23 Desember 2026):

- Unit test: **99/99 lulus** di simulator iPhone 15 Pro iOS 17.2 dengan deployment target 16.0.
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

**Upload 23 Desember 2026 pukul 20.50 WITA berhasil.**

- Delivery UUID: `91300a59-e528-4191-85e3-0e1bcbcaa1de`
- Status awal: `PROCESSING`
- App record: **SIAP Bali**, ID `6846654876`, bundle ID `id.jagradewata.siapbali`
- Build yang diunggah: `1.0.2 (3)`
- Perlu tindakan di App Store Connect: buat/pilih versi App Store `1.0.2`, lalu pilih build `1.0.2 (3)` setelah processing selesai.

Riwayat upload sebelumnya: **22 Desember 2026 pukul 10.01 WITA**, build `1.0.1 (2)`,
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
2. Tunggu build `1.0.2 (3)` berstatus **Ready to Submit**/processing selesai.
3. Buka **Internal Testing** → **+** grup, misalnya `Pilot Polda Bali`.
4. Tambahkan tester internal menggunakan email Apple ID mereka.
5. Pilih build `1.0.2 (3)`.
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
- [x] Version `1.0.2` / build `3`
- [x] Ikon 1024 tanpa alpha
- [x] Permission strings kamera, lokasi, galeri
- [x] `PrivacyInfo.xcprivacy`
- [x] Archive Release
- [x] IPA tersigned Apple Distribution + profile TestFlight
- [x] 99/99 unit test lulus
- [x] Build Debug terbaru dipasang di iPhone 13 fisik
- [x] Akun demo diverifikasi login
- [x] Privacy policy, support, dan hapus data URL aktif
- [x] Metadata App Store siap salin (`app-store-metadata.md`)
- [x] App Store Connect app record (ID `6846654876`)
- [x] Upload build `1.0.2 (3)` ke App Store Connect (delivery `91300a59-e528-4191-85e3-0e1bcbcaa1de`, 23 Des 2026 20.50 WITA)
- [ ] Build `1.0.2 (3)` selesai processing dan versi `1.0.2` dibuat di App Store Connect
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
