# Selfie absensi dengan MediaPipe

Status: 30 November 2026. Berlaku untuk aplikasi Android dan API absensi.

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
| PH / Strong Point (dari menu absensi) | Wajib |
| Cuti, Izin, Sakit | Opsional |

- Berlaku untuk check-in **dan** check-out status presensi.
- Server menolak `POST /api/v1/absensi` dengan **HTTP 422** dan pesan
  "Foto selfie wajib dilampirkan untuk status kehadiran ini" bila `foto_base64` kosong.
- Wizard Strong Point masih memakai dokumentasi foto **opsional**. Mewajibkan selfie di
  sana adalah pekerjaan lanjutan (lihat §5).

## 3. Alur di Android

Modul: `android/app/src/main/java/id/polri/poldabali/kinerja/util/Selfie.kt`,
`ui/KameraSelfie.kt`, dan `DetektorWajah.kt`.

1. **Kamera depan in-app** (`KameraSelfie.kt`, CameraX `DEFAULT_FRONT_CAMERA`) langsung
   terbuka saat pengguna menekan **Ambil Selfie**. Pratinjau penuh layar, tanpa berpindah
   ke aplikasi kamera sistem.
2. Deteksi wajah **live** pada frame pratinjau (maks. ±3 frame/detik). Tombol foto baru
   aktif setelah wajah terdeteksi dan ukurannya memadai; status di layar berubah menjadi
   “Wajah terdeteksi — tekan tombol untuk foto”. Bila kamera depan tidak tersedia, layar
   menampilkan pesan galat dan tombol tutup.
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
  MediaPipe Models, Apache 2.0).

## 4. Penyimpanan dan tampilan

- Foto tetap dikirim lewat `foto_base64` dan disimpan server sebagai `foto_path`
  (`storage::kunci_absensi`), sama seperti foto absensi sebelumnya.
- Dashboard dapat menampilkan selfie lewat galeri `/absensi/foto` dan detail
  Masuk/Pulang pada matriks. Akses berkas dibatasi pemilik atau pengelola satker.
- Batas ukuran server tetap 5 MB (JPG/PNG); selfie hasil kompresi jauh di bawahnya.

## 5. Batasan penting

**Ini deteksi wajah, bukan verifikasi identitas.** MediaPipe hanya memastikan ada wajah
pada foto. Seseorang masih dapat:

- meminta orang lain berfoto, lalu mengirim absensi dari akun sendiri;
- memakai aplikasi/klien modifikasi yang melewati pemeriksaan di perangkat;
- memanggil API langsung dengan foto wajah siapa pun.

Langkah lanjutan yang disarankan sebelum mengklaim pencegahan titip absen secara kuat:

1. **Face verification**: simpan embedding wajah acuan saat pendaftaran/pergantian
   perangkat, lalu bandingkan embedding selfie absensi (MediaPipe Face Embedder atau
   model FaceNet) dengan ambang tertentu di server.
2. **Liveness / anti-spoofing**: deteksi foto layar, cetakan, atau video.
3. **Pemeriksaan kualitas tambahan**: deteksi blur dan pencahayaan rendah sebelum foto
   dikirim, agar pengguna tidak menunggu proses server untuk foto yang tidak layak.
4. **Wajibkan selfie pada Strong Point** check-in dan check-out (saat ini opsional).
5. **Audit & tindak lanjut**: admin dapat menandai selfie yang mencurigakan; simpan
   riwayat perangkat dan penolakan.

Kamera depan in-app + deteksi wajah live **sudah diterapkan**; item 1–2 di atas adalah
pekerjaan lanjutan untuk verifikasi identitas dan anti-spoofing.

## 6. Privasi

Selfie adalah data pribadi. Foto hanya dipakai sebagai bukti kehadiran, disimpan di
server instansi, dan diakses personel pemilik serta pengelola dalam cakupan satker.
Pastikan kebijakan retensi data dan halaman Data Safety Play Store diperbarui bila
alur ini berubah.
