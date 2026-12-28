# Metadata App Store Connect — SIAP Bali

Teks di bawah siap disalin ke App Store Connect. **Jangan menulis password akun demo
di repository.** Password diisi langsung pada kolom Sign-In Information di App Store Connect.

Status: build `1.0.2 (3)` **ditolak App Review 28 Desember 2026** dengan Guideline 5.1.1(iv)
(tombol kustom "Izinkan" pada wizard izin sebelum dialog izin sistem). Perbaikan tombol
menjadi **Lanjut** ada pada build `1.0.2 (4)` (`ios/project.yml`) yang **diunggah 29 Desember
2026 pukul 07.04 WITA** (delivery `ed398ef4-efba-4906-94a9-7f5f9fd4751e`, status `PROCESSING`)
untuk dipilih di halaman versi `1.0.2` (ganti build 3) lalu **Update Review**. Build
`1.0.3 (4)` sempat diunggah 29 Desember 2026 06.46 WITA (delivery
`0a5ceab1-9a24-424b-8d8f-0152c0d55140`) tetapi tidak dipakai. Sebelumnya: build `1.0.2 (3)`
diunggah 23 Desember 2026 pukul 20.50 WITA (delivery `91300a59-e528-4191-85e3-0e1bcbcaa1de`),
build `1.0.1 (2)` diunggah 22 Desember 2026, dan build `1.0.0 (1)` submitted ke App Review
13 Desember 2026 pukul 17.37 WITA.

## 1. App Information

| Field | Nilai |
|---|---|
| Platform | iOS |
| Name | **SIAP Bali** |
| Subtitle | **Absensi Personel Polda Bali** |
| Primary Language | **Indonesian** |
| Bundle ID | `id.jagradewata.siapbali` |
| SKU | `SIAPBALI-IOS-001` |
| Primary Category | **Business** |
| Secondary Category | **Productivity** (opsional) |
| Content Rights | Aplikasi tidak memuat konten pihak ketiga yang dilisensikan |
| Age Rating | **4+** |
| Price | **Free** |

## 2. URLs

| Field | URL |
|---|---|
| Privacy Policy | `https://absensi.jagradewata.id/privacy-policy.html` |
| Support | `https://absensi.jagradewata.id/privacy-policy.html#kontak` |
| Marketing | `https://absensi.jagradewata.id` |
| Account Deletion | `https://absensi.jagradewata.id/hapus-data.html` |

## 3. Versi 1.0.2

App Store Connect perlu versi baru `1.0.2` untuk memilih build `1.0.2 (3)` setelah processing
selesai; build baru tidak dapat dipakai pada versi `1.0.1` atau `1.0.0` yang sudah diajukan.

### What's New in 1.0.2

```text
Pembaruan:
- Pengingat jadwal Strong Point dan absensi kini dikirim sebagai notifikasi push (FCM),
  termasuk pengingat check-in dan check-out.
- Kartu Izin Aplikasi di halaman Profil: lihat status kamera, lokasi, dan notifikasi,
  buka Pengaturan iOS, serta penjelasan ulang izin lewat wizard.
- Wizard izin dapat meminta izin kamera dan mengarahkan ke Pengaturan iOS bila izin ditolak.
- Pemeriksaan pembaruan otomatis saat aplikasi dibuka; bila tersedia versi baru,
  pengguna diarahkan ke App Store.
- Perbaikan pesan izin kamera pada layar selfie dan pemindai QR.
```

### Promotional Text

```text
Absensi personel Polda Bali: check-in/check-out, QR titik dinas, validasi radius GPS,
selfie, dan Strong Point dalam satu aplikasi.
```

### Description

```text
SIAP Bali adalah aplikasi internal untuk personel Polda Bali yang sudah memiliki akun
dari admin satker. Tidak ada pendaftaran mandiri.

Fitur utama:
- Login dengan NRP dan password personel.
- Absensi check-in/check-out dengan validasi lokasi dan radius titik dinas.
- Scan QR titik dinas dan QR apel.
- Selfie absensi dengan deteksi wajah di perangkat.
- Strong Point: daftar sesi, check-in/check-out, dan riwayat.
- Riwayat absensi dan Strong Point per tanggal.
- Antrean offline: absensi tetap tersimpan saat jaringan tidak tersedia, lalu dikirim
  otomatis ketika koneksi kembali.
- Profil personel: ubah data, foto profil, dan ganti password.

Aplikasi ini hanya untuk personel yang telah terdaftar. Akun dan penempatan dibuat oleh
admin satker.
```

### Keywords

```text
absensi,personel,polda bali,strong point,kehadiran,gps,selfie,qr,parame
```

### Copyright

```text
2026 <isi nama pemilik hak cipta>
```

## 4. App Review Information

| Field | Nilai |
|---|---|
| Sign-In Required | **Yes** |
| Username | **99999992** |
| Password | *isi langsung di App Store Connect, jangan simpan di repo* |
| Contact First Name | **Nur** |
| Contact Last Name | **Widyastomo** |
| Contact Email | `nuwiarul@gmail.com` |
| Contact Phone | *isi nomor yang aktif* |

### Review Notes

```text
Aplikasi ini adalah aplikasi internal untuk personel Polda Bali yang telah memiliki
akun yang dibuat oleh admin satker. Tidak ada pendaftaran mandiri.

Akun demo:
NRP: 99999992
Password: diisi pada kolom Sign-In Information.

Akun demo sudah diverifikasi dapat login dengan client=ios dan tidak meminta ganti
password. Kamera dipakai untuk scan QR titik dinas dan selfie absensi. Lokasi hanya
diambil saat pengguna menekan absensi; tidak ada background tracking. Selfie diproses
di perangkat (deteksi wajah), lalu diunggah ke server internal
https://absensi.jagradewata.id.

Layar penjelasan izin hanya menjelaskan alasan izin; tombol lanjutnya berlabel "Lanjut"
(bukan "Izinkan") dan memicu dialog izin sistem iOS untuk lokasi, kamera, atau notifikasi.
Bila izin ditolak, aplikasi menjelaskan fungsinya dan menyediakan tombol Buka Pengaturan
ke Settings iOS. Pengguna dapat menolak izin dan tetap memakai fitur lain.

Alur check-in memerlukan posisi di dalam radius titik dinas yang ditentukan admin.
Jika reviewer berada di luar lokasi, silakan uji login, riwayat, profil, dan tampilan;
hubungi kami bila memerlukan bantuan untuk menguji alur absensi. Video demo alur
absensi dapat dilampirkan pada Review Notes bila diperlukan.

Data absensi Strong Point bergantung pada jadwal yang dibuat admin satker.
```

## 5. App Privacy

Ikuti tabel pada [`app-store.md`](app-store.md) §4. Ringkasnya:

- Data dikumpulkan: **Yes**.
- Tracking: **No**.
- Data linked to user: **Yes**.
- Semua tujuan: **App Functionality**.
- Tipe data: Name, Email Address, Phone Number, Precise Location, Photos or Videos,
  User ID, Device ID.
- Tidak ada third-party advertising, analytics, atau tracking.

## 6. TestFlight Internal

1. Buat grup **Pilot Polda Bali**.
2. Tambahkan email Apple ID tester internal.
3. Setelah processing selesai, pilih build `1.0.2 (4)` pada grup internal.
4. Bagikan link TestFlight.
5. Build internal berlaku 90 hari dan tidak melewati App Review.

Daftar email tester belum tersedia; lengkapi sebelum mengundang.

Sebelum submit ke App Review, pastikan akun demo belum memiliki absensi pada hari
peninjauan. Jika sudah, reset data uji atau gunakan akun demo lain yang bersih.

## 7. Unlisted App Distribution

Ajukan setelah build diajukan ke App Review. Teks permintaan:

```text
Kami mengajukan Unlisted App Distribution untuk aplikasi SIAP Bali
(bundle ID id.jagradewata.siapbali).

Aplikasi ini adalah aplikasi internal untuk personel Polda Bali. Pengguna tidak
mendaftar sendiri; akun dibuat oleh admin satker. Aplikasi tidak ditujukan untuk
pencarian publik dan hanya akan dibagikan melalui tautan kepada personel yang
berwenang.

Kami telah menyiapkan akun demo, privacy policy, support URL, dan dokumentasi
kewenangan instansi bila diperlukan.
```

Alternatif untuk perangkat organisasi: **Apple Business Manager Custom Apps**.

## 8. Screenshot App Store

App Store Connect (2026) meminta screenshot untuk tab **iPhone with Dynamic Island
(medium display)**: 6,1" atau 6,3". Ukuran yang didukung: 2556×1179, 1179×2556,
2622×1206, dan 1206×2622.

Screenshot yang sudah tersedia:

- `docs/ios/screenshots/iphone-6.3-login.png` — 1206×2622 (6,3")
- `docs/ios/screenshots/iphone-6.1-login.png` — 1179×2556 (6,1")
- `docs/ios/screenshots/iphone-6.1-beranda.png` — 1179×2556, dari iPhone fisik
- `docs/ios/screenshots/iphone-6.1-absensi.png` — 1179×2556, dari iPhone fisik
- `docs/ios/screenshots/iphone-6.1-qr.png` — 1179×2556, dari iPhone fisik
- `docs/ios/screenshots/iphone-6.9-login.png` — 1320×2868 (arsip; tidak dipakai di tab medium display)

Screenshot Beranda menampilkan nama akun demo; jika ingin tampil lebih rapi di App Store,
sanitasi nama/satker demo atau gunakan screenshot login sebagai gambar pertama.

**Header and Search Results** bersifat opsional. Untuk aplikasi unlisted yang tidak
muncul di pencarian, kosongkan saja. **App Previews** (video) juga opsional.

Screenshot mentah dari iPhone (`IMG_*.png`) tidak di-commit karena bisa memuat
koordinat GPS, kode QR, dan nama akun demo. Sanitasi dulu sebelum dipakai publik.

Simulator yang tersedia di mesin ini:

- iPhone 18 Pro Max (iOS 27.2) — 6,9 inci.
- iPhone 17 (iOS 27.2) — 6,3 inci, Dynamic Island.
- iPhone 15 Pro (iOS 17.2) — 6,1 inci, Dynamic Island.

Contoh mengambil screenshot bersih dari simulator:

```bash
xcrun simctl boot "iPhone 17"
xcrun simctl status_bar "iPhone 17" override \
  --time "9:41" --batteryState discharging --batteryLevel 100 --wifiBars 3 --cellularBars 4
xcrun simctl io "iPhone 17" screenshot screenshot-6.3-login.png
```

Screenshot yang disarankan: Login, Beranda, Absensi, dan Riwayat. Jangan menampilkan
data personel nyata; gunakan akun demo. Screenshot tambahan bisa diambil dari
iPhone 18 Pro Max setelah login dengan akun demo.
