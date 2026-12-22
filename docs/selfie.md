# Selfie absensi dengan MediaPipe

Status: 22 Desember 2026. Berlaku untuk aplikasi Android, iOS, web personel, dan API absensi.

## 1. Tujuan

Menaikkan hambatan **titip absen** (buddy punching): setiap absensi presensi wajib
menyertakan selfie yang benar-benar berisi wajah. Pemeriksaan wajah dilakukan di
perangkat, sehingga server tidak perlu menerima gambar berukuran besar dan tidak ada
foto yang dikirim ke layanan pihak ketiga.

## 2. Aturan

| Status kehadiran | Selfie |
|---|---|
| Dinas Kantor | Wajib |
| Dinas Luar | Wajib |
| Piket / Shift | Wajib |
| Operasi / Pam | Wajib |
| PH (dari menu absensi) | Wajib |
| Strong Point (check-in & check-out) | Wajib di web personel, Android, dan iOS (fallback unggah hanya web) |
| Cuti, Izin, Sakit | Opsional |

- Berlaku untuk check-in **dan** check-out status presensi.
- Server menolak `POST /api/v1/absensi` dengan **HTTP 422** dan pesan
  "Foto selfie wajib dilampirkan untuk status kehadiran ini" bila `foto_base64` kosong.
Wizard Strong Point (web personel, Android, dan iOS) memakai **selfie wajib** dengan active
liveness untuk check-in **dan** check-out. Web personel menyediakan fallback **unggah foto**
yang ditandai `liveness_passed=false` dan `perlu_verifikasi=true`; Android dan iOS mewajibkan
selfie kamera depan dengan tantangan `kedip_tengok`.

## 3. Alur di Android

Modul: `android/app/src/main/java/id/polri/poldabali/kinerja/util/Selfie.kt`,
`ui/KameraSelfie.kt`, dan `DetektorWajah.kt`.

1. **Kamera depan in-app** (`KameraSelfie.kt`, CameraX `DEFAULT_FRONT_CAMERA`) langsung
   terbuka saat pengguna menekan **Ambil Selfie**. Pratinjau penuh layar, tanpa berpindah
   ke aplikasi kamera sistem.
2. Analisis **live** pada frame pratinjau memakai MediaPipe **Face Landmarker**
   (`face_landmarker.task`): wajah harus cukup besar dan personel menyelesaikan tantangan
   active liveness **kedip + tengok** (§5). Tombol foto baru aktif setelah lulus; bila
   kamera depan tidak tersedia, layar menampilkan pesan galat dan tombol tutup.
3. Foto diambil lewat `ImageCapture` ke cache (dicerminkan horizontal seperti selfie),
   lalu diproses:
   - Gambar dimuat dengan `inSampleSize` agar sisi terpanjang ≤ 1280 px (hemat memori).
   - Orientasi EXIF (90/180/270) dibetulkan sebelum deteksi.
   - MediaPipe **Face Detector** mode `IMAGE` menjalankan
     `blaze_face_short_range.tflite` dengan ambang keyakinan 0,5 sebagai pemeriksaan akhir.
   - Bila tidak ada wajah, atau wajah terlalu kecil (< 12% dimensi gambar), proses
     ditolak dan pengguna diminta mengambil ulang.
   - Kotak wajah terbesar dipotong dengan margin 45% horizontal dan 55% vertikal agar
     kepala dan bahu tetap terlihat.
   - Hasil dipotong diperkecil ke maksimal **640 px**, dikompres **JPEG kualitas 80**
     (biasanya ±40–90 KB), lalu dikirim sebagai base64.
   - Sebelum dikirim, UI menampilkan "Selfie siap diunggah (±xx KB)". Tombol kirim
     tetap nonaktif sampai selfie berhasil diproses.

Dependensi:

- `com.google.mediapipe:tasks-vision:0.10.35` (native lib 16 KB page-aligned,
  memenuhi syarat Play Store untuk perangkat Android 15+).
- `androidx.camera:camera-core`, `camera-camera2`, `camera-lifecycle`, dan `camera-view`
  versi **1.4.2** untuk kamera depan in-app.
- Model `android/app/src/main/assets/blaze_face_short_range.tflite` (±230 KB,
  MediaPipe Models, Apache 2.0) untuk Face Detector akhir (potong wajah).
- Model `android/app/src/main/assets/face_landmarker.task` (±3,7 MB, MediaPipe Models,
  Apache 2.0) untuk Face Landmarker (liveness).

## 4. Penyimpanan dan tampilan

- Foto tetap dikirim lewat `foto_base64` dan disimpan server sebagai `foto_path`
  (`storage::kunci_absensi`), sama seperti foto absensi sebelumnya.
- Dashboard dapat menampilkan selfie lewat galeri `/absensi/foto` dan detail
  Masuk/Pulang pada matriks. Akses berkas dibatasi pemilik atau pengelola satker.
- Batas ukuran server tetap 5 MB (JPG/PNG); selfie hasil kompresi jauh di bawahnya.

## 5. Active liveness tahap 1 (kedip + tengok)

Selain memastikan ada wajah, klien meminta personel menyelesaikan tantangan gerak
sederhana sebelum tombol foto aktif. Tantangan seragam untuk semua klien:
`kedip_tengok` — (1) **kedipkan mata** (tutup lalu buka), (2) **tengok kepala ke satu
sisi**, (3) **tengok ke sisi sebaliknya**.

| Platform | Teknologi | Aset |
|---|---|---|
| Android | MediaPipe Face Landmarker, mode `IMAGE`, `tasks-vision:0.10.35` | `android/app/src/main/assets/face_landmarker.task` (±3,7 MB) |
| iOS | Vision `VNDetectFaceLandmarksRequest` (landmark 2D) | bawaan sistem |
| Web personel | `@mediapipe/tasks-vision` Face Landmarker, mode `VIDEO` (WASM) | `personel/static/mediapipe/face_landmarker.task` + `wasm/vision_wasm_internal.{js,wasm}` (±17,5 MB) |

Ambang yang dipakai bersama (MediaPipe Face Mesh; iOS memakai landmark Vision):

- **Kedip:** Android dan web memakai rasio tinggi/lebar mata < `0,16` tertutup dan
  > `0,22` terbuka; kedua mata dirata-rata. Indeks MediaPipe:
  33/133/159/145 dan 362/263/386/374. iOS (Vision) memakai ambang adaptif terhadap
  median 9 sampel terakhir: tertutup bila rasio < `60%` median, terbuka kembali bila
  > `80%` median (minimal 3 sampel untuk kalibrasi), sehingga tetap bekerja untuk bentuk
  mata dan kacamata berbeda. Urutan tutup lalu buka harus terdeteksi.
- **Tengok:** Android/web memakai ujung hidung (indeks 1) yang bergeser terhadap tengah
  pipi (234/454) lebih dari `0,08 × lebar pipi` ke salah satu sisi. iOS memakai yaw
  wajah Vision (`VNFaceObservation.yaw`) dengan ambang ±`0,30` rad (±17°); bila yaw
  tidak tersedia, fallback ke rata-rata X hidung − 0,5 pada bounding box dengan ambang
  `0,06`. Arah pertama harus diikuti arah sebaliknya.
- **Kualitas:** wajah minimal `14%` bingkai dan berada di area tengah (0,15–0,85);
  sampel tanpa wajah atau wajah kecil diabaikan tanpa mereset langkah.
- Frekuensi analisis: web tiap ≥ 90 ms, iOS tiap ≥ 50 ms (sesi kamera selfie memakai
  preset `.high`), Android pada analyzer kamera pratinjau.

Klien mengirim metadata pada `POST /api/v1/absensi` dan `POST /api/v1/ph/absensi`:

- `liveness_passed` (boolean/null), `liveness_challenge` (teks ≤ 40 karakter, mis.
  `kedip_tengok`), `liveness_skor` (0..1). Skor di luar 0..1 ditolak HTTP 422.
- Lulus: `liveness_passed=true` dan absensi tidak ditandai perlu verifikasi.
- Gagal/fallback (web personel menyediakan **unggah foto** bila kamera/liveness tidak
  tersedia): `liveness_passed=false`, `liveness_challenge=unggah_file`,
  `liveness_skor=0`; server menyimpan `perlu_verifikasi=true`.
- Klien lama atau antrean offline tanpa metadata: field `null`, tetap diterima, dan
  `perlu_verifikasi=false` selama mode longgar (default).
- Mode ketat opsional (default `false`, kompatibel dengan aplikasi lama):
  - `APP__ABSENSI_REQUIRE_LIVENESS=true`: status absensi yang wajib selfie harus mengirim
    `liveness_passed=true` dan `liveness_challenge` tidak kosong; selain itu HTTP 422.
  - `APP__STRONG_POINT_REQUIRE_LIVENESS=true`: `POST /api/v1/ph/absensi` wajib menyertakan
    `foto_base64` serta `liveness_passed=true` dan `liveness_challenge` tidak kosong untuk
    check-in dan check-out; selain itu HTTP 422 (termasuk fallback unggah web
    `liveness_passed=false`).
  - Aktifkan per lingkungan (staging/produksi) setelah aplikasi Android/iOS baru tersebar dan
    antrean offline lama selesai.

Metadata disimpan di tabel `absensi` (migrasi `0033`) dan `absensi_ph` (migrasi `0038`);
cermin absensi harian strong point ikut menyimpan metadata yang sama. Matriks harian memuat
`liveness_passed` agregat (captured_at terbaru) dan dashboard **Rekap Kehadiran**
menampilkan keterangan “liveness lulus (kedip + tengok)” / “liveness gagal” pada rincian
sel serta modal verifikasi. Strong Point di web personel, Android, dan iOS mewajibkan selfie
liveness pada check-in dan check-out; server menandai `perlu_verifikasi` bila
`liveness_passed=false` dan klien lama tanpa metadata tetap diterima pada mode longgar
default (`APP__STRONG_POINT_REQUIRE_LIVENESS=false`, `APP__ABSENSI_REQUIRE_LIVENESS=false`).

## 6. Batasan penting

**Ini deteksi wajah + liveness gerak sederhana, bukan verifikasi identitas.** MediaPipe
hanya memastikan ada wajah dan gerakan yang diminta pada foto. Seseorang masih dapat:

- meminta orang lain berfoto, lalu mengirim absensi dari akun sendiri;
- memakai aplikasi/klien modifikasi yang melewati pemeriksaan di perangkat;
- memanggil API langsung dengan foto wajah siapa pun;
- memutar ulang video/rekaman gerakan yang sama di depan kamera (replay), karena tahap 1
  belum mendeteksi layar, cetakan, atau rekaman.

Langkah lanjutan yang disarankan sebelum mengklaim pencegahan titip absen secara kuat:

1. **Face verification**: simpan embedding wajah acuan saat pendaftaran/pergantian
   perangkat, lalu bandingkan embedding selfie absensi (MediaPipe Face Embedder atau
   model FaceNet) dengan ambang tertentu di server.
2. **Anti-spoofing lapisan kedua**: deteksi foto layar, cetakan, atau video/replay
   (liveness gerak tahap 1 sudah ada).
3. **Pemeriksaan kualitas tambahan**: deteksi blur dan pencahayaan rendah sebelum foto
   dikirim, agar pengguna tidak menunggu proses server untuk foto yang tidak layak.
4. **Uji kamera fisik liveness Strong Point** di Android dan iOS (metadata sudah dikirim ke
   server; uji kamera di perangkat nyata belum).
5. **Audit & tindak lanjut**: admin dapat menandai selfie yang mencurigakan; simpan
   riwayat perangkat dan penolakan.

Kamera depan in-app + deteksi wajah live + active liveness tahap 1 (kedip + tengok)
**sudah diterapkan** pada absensi dan Strong Point web personel, Android, dan iOS; item 1–2
di atas adalah pekerjaan lanjutan untuk verifikasi identitas dan anti-spoofing.

## 7. Privasi

Selfie adalah data pribadi. Foto hanya dipakai sebagai bukti kehadiran, disimpan di
server instansi, dan diakses personel pemilik serta pengelola dalam cakupan satker.
Pastikan kebijakan retensi data dan halaman Data Safety Play Store diperbarui bila
alur ini berubah.
