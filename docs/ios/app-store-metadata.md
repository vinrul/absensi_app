# Metadata App Store Connect — SIAP Bali

Teks di bawah siap disalin ke App Store Connect. **Jangan menulis password akun demo
di repository.** Password diisi langsung pada kolom Sign-In Information di App Store Connect.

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

## 3. Versi 1.0.0

App record di App Store Connect saat ini memakai versi `1.0`. Ubah menjadi `1.0.0`
agar cocok dengan build `1.0.0 (1)` sebelum submit App Review.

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
3. Setelah processing selesai, pilih build **1.0.0 (1)** pada grup internal.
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

Minimal satu screenshot untuk ukuran **iPhone 6,9 inci** (1320×2868 atau 1290×2796).
Screenshot 6,5 inci bersifat opsional bila diminta App Store Connect.

Screenshot login 6,9 inci sudah tersedia:
`docs/ios/screenshots/iphone-6.9-login.png` (1320×2868).

Screenshot mentah dari iPhone (`IMG_*.png`) tidak di-commit karena bisa memuat
koordinat GPS, kode QR, dan nama akun demo. Sanitasi dulu sebelum dipakai publik.

Simulator yang tersedia di mesin ini:

- iPhone 18 Pro Max (iOS 27.2) — ukuran 6,9 inci.
- iPhone 15 Pro Max (iOS 17.2) — ukuran 6,7 inci.

Contoh mengambil screenshot bersih dari simulator:

```bash
xcrun simctl boot "iPhone 18 Pro Max"
xcrun simctl status_bar "iPhone 18 Pro Max" override \
  --time "9:41" --batteryState discharging --batteryLevel 100 --wifiBars 3 --cellularBars 4
xcrun simctl io "iPhone 18 Pro Max" screenshot screenshot-6.9-login.png
```

Screenshot yang disarankan: Login, Beranda, Absensi, dan Riwayat. Jangan menampilkan
data personel nyata; gunakan akun demo. Screenshot tambahan bisa diambil dari
iPhone 18 Pro Max setelah login dengan akun demo.
