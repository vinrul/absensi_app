# Narasi paparan

Poin bicara singkat per slide. Angka dan tampilan mengikuti data demo
4 Desember 2026 (seed development lengkap).

## 1. Sampul
- SIAP Bali = Sistem Informasi Absensi Personel Bali.
- Paparan menjelaskan alur kerja nyata, bukan hanya daftar fitur.
- Tiga kanal: Android, web personel, dan dashboard.

## 2. Tiga kanal
- Personel dan atasan memakai Android atau web personel.
- Admin dan pimpinan memakai dashboard.
- Semua kanal memakai API dan database yang sama, sehingga tidak ada rekap ganda.

## 3. Arsitektur
- Backend Rust/axum adalah satu-satunya pintu validasi.
- Perangkat tidak menentukan sah/tidaknya absensi; server menghitung jarak,
  jam, radius, dan kebijakan mock location.
- Data pendukung: PostgreSQL, berkas unggahan, PDF via Chrome headless, audit log.

## 4. Peran
- Struktur Polda → Polres → Satker; setiap peran punya cakupan satker.
- Admin hanya dashboard; personel/atasan hanya Android atau web personel.
- Ini mencegah personel melihat data rekan dan admin masuk dari kanal yang salah.

## 5. Login
- Wizard izin muncul sekali di Android (lokasi, kamera, notifikasi).
- Login NRP/username; server memeriksa kanal dan peran.
- Access token 15 menit, refresh 30 hari berotasi; login dibatasi 5 kali/menit/IP.

## 6. Absensi harian
- Alur: status → GPS → selfie → kirim.
- GPS menampilkan peta, titik terdekat, radius, jarak, dan akurasi.
- Selfie wajib untuk status presensi; cuti/izin/sakit tidak.
- Di luar radius ditolak 422; tanpa sinyal masuk antrean offline.
- Data offline/mock/akurasi rendah ditandai perlu verifikasi atasan.

## 7. Tampilan Android
- Empat layar: Beranda, mulai absensi, validasi GPS, riwayat.
- Riwayat disusun satu baris per tanggal, menggabungkan absensi dan strong point.
- Jam mengikuti server (WITA), resync berkala.

## 8. Strong point — pengelolaan
- Titik strong point dapat dimiliki Polda, Polres, atau satker (satker tanpa titik sendiri memakai titik induk).
- Satu anggota dapat ditempatkan pada beberapa titik tetap.
- Jadwal disusun per bulan (sesi pagi/sore, jam, regu, anggota).
- Bila lupa menyusun, sistem menyalin jadwal bulan terakhir dan menandainya.

## 9. Strong point — pelaksanaan
- Check-in dibuka 30 menit sebelum jam mulai; check-out sampai 23:59.
- Telat dan pulang cepat dihitung per sesi.
- Badge Lengkap/TC/TA memudahkan pemantauan.
- Kehadiran strong point tercermin ke absensi harian (status PH).

## 10. Dashboard pimpinan
- Filter tanggal + satker, lalu baca kartu ringkasan.
- Peta dipisah menjadi dua tab: Peta Absensi dan Peta Strong Point.
- Marker memakai ikon satker yang diunggah admin; tanpa ikon memakai marker bawaan.
- Peringatan jadwal bulan depan muncul otomatis.

## 11. Rekap & laporan
- Rekap memakai rentang tanggal, bukan periode bulanan.
- Empat tab: Rekap Kehadiran, Rekap Harian, Verifikasi, Detail per Orang.
- Klik sel membuka lokasi dan rincian sesi.
- Peta rekap diberi nomor per baris dan daftar personel diurutkan pangkat tertinggi.
- PDF ringkasan/matriks dihasilkan server dengan kop Polda Bali.

## 12. Master data
- Satker & jam kerja: zona waktu, hari kerja, Sabtu setengah hari.
- Setiap satker dapat diberi ikon unggahan untuk marker peta dashboard.
- Titik dinas: koordinat, radius, peta OSM/satelit, pencarian alamat.
- Hari libur, data personel, dan akun admin dikelola terpisah.

## 13. Tracking
- Android mengirim lokasi tiap jam lewat WorkManager (tanpa push server).
- Dashboard menampilkan lokasi terakhir sesuai cakupan satker dan refresh 60 detik.
- Izin lokasi latar belakang dijelaskan ke pengguna.

## 14. Keamanan
- Validasi server, RBAC per satker, rate limit login.
- Kebijakan fake GPS: `flag` untuk development, `reject` untuk produksi.
- Semua mutasi tercatat di audit log (aktor, IP, status, before/after).
- Berkas hanya dapat diakses pemilik atau pengelola dalam cakupan satker.

## 15. Alur end-to-end
- Empat lintasan: Admin menyiapkan → Personel melaksanakan → Server memvalidasi
  dan menghitung → Pimpinan memantau dan membuat laporan.
- Ujungnya: catatan kehadiran objektif, rekap strong point terukur, laporan PDF.

## 16. Status
- Demo: 1 Polda, 9 Polres, 21 Satker, 145 personel, 5 admin.
- ±96 endpoint terdokumentasi, 40 unit test, 89 cek API.
- AAB release ±32 MB siap Play Store; deploy VPS systemd + nginx mTLS.
- Modul kinerja/periode masih dorman (kode dan data dipertahankan).

## 17. Penutup
- Nilai utama: absensi objektif, strong point terukur, laporan siap pakai.
- Langkah berikutnya: verifikasi identitas selfie, push FCM, ekspor CSV,
  integrasi SSO/AD Polri.
- Terima kasih.
