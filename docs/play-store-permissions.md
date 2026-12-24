# Deklarasi izin Play Store — SIAP Bali

Dokumen ini berisi teks siap salin untuk **Play Console → App content** dan panduan
video demonstrasi. Terakhir diperbarui: 30 November 2026.

---

## 1. Background location access (Location permissions)

Jawaban formulir: **Yes**, aplikasi mengakses lokasi di latar belakang.

### 1.1 Deskripsi fitur (English — untuk Play Console)

```
SIAP Bali is an attendance application for authorized personnel of the agency.
The app uses background location to send the personnel's last known location at
most once per hour, only while the personnel is checked in for duty and before
17:00 local time. The location is shown to authorized supervisors on a
"Personnel Tracking" page so they can monitor on-duty personnel. Tracking stops
automatically after check-out or at 17:00, and users can revoke the location
permission at any time in Android settings. Location is never used for
advertising and is never sold.
```

### 1.1a Formulir Location permissions — Main purpose of your app

Teks siap tempel (304 karakter, batas 500):

```
SIAP Bali is an attendance app for authorized personnel of an organization. Personnel check in and out with GPS validation and a selfie, record strong point duty, and view attendance history. Authorized supervisors monitor attendance and the latest location of on-duty personnel through a web dashboard.
```

### 1.1b Formulir Location permissions — Location-based feature

Teks siap tempel (443 karakter, batas 500):

```
Personnel Tracking: while a user is checked in for duty, the app sends the last known location at most once per hour via WorkManager so authorized supervisors can see it on the Personnel Tracking dashboard. Tracking stops after check-out or at 17:00 local time. Users can revoke the location permission at any time, and a prominent in-app disclosure explains this before the permission request. Location is never used for advertising or sold.
```

### 1.2 Deskripsi singkat (Indonesian — untuk catatan internal)

> Aplikasi mengirim titik lokasi terakhir maksimal sekali per jam **setelah check-in**
> dan **berhenti pukul 17.00 WITA** atau saat check-out. Lokasi hanya dilihat
> atasan/pimpinan/admin dalam cakupan satker pada halaman Tracking Personel.
> Pengguna dapat mencabut izin kapan saja.

### 1.3 Prominent disclosure di aplikasi

Disclosure tampil di wizard izin sebelum login:

- Langkah **“Lokasi Latar Belakang”** menjelaskan pengiriman lokasi setelah check-in,
  batas pukul 17.00, dan cara mencabut izin.
- Tombol **“Izinkan Lokasi Latar Belakang”** meminta izin sistem; tersedia juga tombol
  **“Buka Pengaturan Izin”** untuk mengaktifkan “Izinkan sepanjang waktu”.
- Pengguna lama dapat meninjau ulang disclosure lewat
  **Profil → Tracking Lokasi → Lihat Penjelasan Izin**.

### 1.4 Video

Berkas: `store/play/tracking-demo.mp4` (32 detik, 720×1600, H.264). Rekaman
wizard izin dari emulator Android digabung dengan rekaman halaman Tracking
Personel dari browser.

Isi video:

1. Wizard **“Izin Aplikasi”** langkah 1–2 (penjelasan izin dan akses lokasi).
2. Langkah **“Lokasi Latar Belakang”** dengan penjelasan tracking maksimal 1 titik
   per jam setelah check-in sampai pukul 17.00 WITA.
3. Layar pengaturan Android: memilih **“Allow all the time”** lalu kembali ke wizard.
4. Halaman dashboard **Tracking Personel**: kartu ringkasan, peta penanda anggota,
   dan tabel lokasi terakhir beserta waktu WITA.

Unggah video ke **YouTube sebagai Unlisted**, lalu tempel tautannya di Play Console.
Jangan memakai video yang menampilkan data personel nyata. Rekaman dashboard memakai
data seed dengan nama satker netral (tanpa nama instansi).

### 1.5 Alasan izin (permission justification)

```
ACCESS_BACKGROUND_LOCATION is required because the hourly location update runs
through WorkManager while the app is not in the foreground. Without this
permission, on-duty personnel tracking cannot work. The app accesses location
only after an attendance check-in and stops at 17:00 or after check-out. A
visible in-app disclosure explains this before the permission is requested.
```

---

## 2. Foreground service lokasi (pemantauan radius strong point)

Aplikasi menjalankan foreground service bertipe **location** hanya selama personel
check-in strong point. Service memeriksa lokasi tiap ±30 detik, mengirim titik ke server
untuk pemantauan atasan, dan menampilkan notifikasi lokal bila personel keluar radius.
Service berhenti saat check-out atau 30 menit setelah jam selesai sesi.

### 2.1 Teks untuk Play Console

```
SIAP Bali runs a foreground service with the "location" type only while a personnel is
checked in to a strong point session. The service checks the device location approximately
every 30 seconds, sends the point to the server for supervisor monitoring, and shows a
local notification if the personnel leaves the strong point radius. It stops automatically
after check-out or 30 minutes after the session's scheduled end time.
```

### 2.2 Langkah Play Console

- **App content → Foreground service permissions**: pilih tipe **Location**.
- Jelaskan bahwa service hanya aktif setelah check-in strong point, berhenti saat check-out,
  dan tidak dipakai untuk iklan atau pelacakan di luar tugas.
- Video yang sama dengan deklarasi background location (`store/play/tracking-demo.mp4`) dapat
  dipakai; pastikan rekaman memperlihatkan wizard izin dan halaman Tracking.
- Video khusus foreground service strong point: **`store/play/strongpoint-demo.mp4`** (±19 detik).
  Rekaman menampilkan sesi strong point, notifikasi persisten **“Sedang bertugas di Strong Point…”**,
  lalu notifikasi **“Anda keluar dari area strong point”** setelah lokasi dipindah keluar radius 100 m.
  Unggah ke YouTube sebagai **Unlisted** dan tempel tautannya di formulir *Foreground service
  permissions* (pilihan **Other**).
- Pastikan rilis berikutnya memuat `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_LOCATION`, dan
  deklarasi `android:foregroundServiceType="location"` pada manifest.

---

## 3. Data safety

| Pertanyaan | Jawaban |
|---|---|
| Lokasi perkiraan | Dikumpulkan; tidak dibagikan; absensi + tracking; wajib untuk absensi |
| Lokasi tepat | Dikumpulkan; tidak dibagikan; absensi + tracking; wajib untuk absensi |
| Lokasi di latar belakang | Dikumpulkan; tidak dibagikan; maksimal 1 titik/jam setelah check-in sampai 17.00; dapat dimatikan lewat izin |
| Foto | Dikumpulkan; selfie absensi wajib untuk status presensi; dokumentasi strong point; foto profil opsional |
| Data dienkripsi saat transit | Ya (HTTPS/TLS) |
| Pengguna dapat meminta penghapusan | Ya — halaman `hapus-data.html` |

---

## 4. Checklist Play Console

- [ ] **App content → Location permissions → Background location**: pilih *Yes*.
- [ ] **App content → Foreground service permissions**: pilih tipe **Location** (§2).
- [ ] Isi deskripsi fitur (§1.1) dan unggah tautan video YouTube Unlisted.
- [ ] **Data safety**: lokasi latar belakang, foto, dan data terkait sudah diisi.
- [ ] Kebijakan privasi memuat tracking lokasi berkala (sudah diperbarui).
- [ ] Video tidak menampilkan data personel nyata; gunakan akun uji.
- [ ] Pastikan APK/AAB yang diunggah memuat wizard izin terbaru.
- [ ] Setelah rilis, pantau email Play Console untuk permintaan klarifikasi.

---

## 5. Catatan review

- Tracking hanya berjalan saat ada check-in terbuka; akun tanpa check-in tidak
  mengirim lokasi.
- Batas 17.00 WITA membuat shift malam tidak terlacak. Jika fitur ini diperlukan
  untuk piket malam, batas jam harus diubah dan deklarasi diperbarui.
- Fitur dapat dinonaktifkan pengguna dengan mencabut izin lokasi; aplikasi tetap
  dapat dipakai untuk absensi selama izin lokasi “saat digunakan” tersedia.

---

## 6. Request install packages (pembaruan APK kanal sideload)

Aplikasi mendeklarasikan `android.permission.REQUEST_INSTALL_PACKAGES` agar kanal APK
(bukan Play Store) dapat mengunduh APK pembaruan, memverifikasi SHA-256, lalu membuka
pemasang sistem (`FileProvider` + intent `application/vnd.android.package-archive`).
Pengguna tetap melihat dan menyetujui dialog instalasi Android; aplikasi tidak memasang
diam-diam.

- **Play Console → App content → Request install packages**: bila formulir muncul,
  pilih kategori yang paling mendekati (mis. *App updates* / *App functionality*) dan
  isi:

  > SIAP Bali is an attendance app for police personnel. The app checks a server-side
  > minimum version policy. On devices where the app was sideloaded as an APK (not
  > installed from Google Play), the app can download the newer APK from the official
  > server over HTTPS and open the Android package installer for the user to confirm.
  > Installation always requires explicit user confirmation; nothing is installed
  > silently. The permission is never used to install apps from other sources.

- **Fallback bila reviewer menolak**: hapus izin `REQUEST_INSTALL_PACKAGES` dari
  `AndroidManifest.xml`, ganti tombol **Unduh APK Terbaru** di `LayarPembaruan.kt`
  menjadi membuka `apk_url` di browser (`Intent.ACTION_VIEW`); pengguna mengunduh dan
  memasang lewat browser/berkas. Kanal Play Store tidak terpengaruh karena memakai Play
  In-App Updates.
- Checklist: tambahkan centang deklarasi ini di Play Console bila izin tetap dipakai.
