# Tracking lokasi personel

Status: 30 November 2026.

## 1. Ringkasan

- Aplikasi Android mengirim **titik lokasi terakhir maksimal sekali per jam** selama personel
  **bertugas** (sudah check-in) dan **berhenti pukul 17.00 WITA**. Pengiriman memakai WorkManager,
  sehingga dapat berjalan saat aplikasi ditutup (dengan izin lokasi latar belakang).
- Server menyimpan titik di tabel `lokasi_personel` dan hanya menyajikan **lokasi terakhir**
  per personel untuk halaman dashboard.
- Dashboard memiliki halaman khusus **Tracking Personel** berisi peta, waktu lokasi terakhir,
  akurasi, dan status keterbaruan.

## 2. Alur

1. `App.onCreate` menjadwalkan worker periodik 1 jam dan satu kali kirim saat aplikasi dibuka.
2. Setelah login berhasil, aplikasi juga memicu kirim sekali (`PelacakLokasi.segera`).
3. Worker memeriksa: sesi login ada, izin lokasi + lokasi latar belakang diberikan, jam WITA
   belum pukul 17.00, dan jeda minimal 55 menit sejak kiriman terakhir.
4. Worker memanggil `GET /absensi/konteks`; tracking hanya dilanjutkan bila ada check-in
   terbuka (`aksi=checkout`) atau sesi strong point yang belum check-out.
4. `FusedLocationProviderClient` mengambil posisi dengan prioritas
   `PRIORITY_BALANCED_POWER_ACCURACY` (batas 30 detik). Titik yang lebih tua dari 30 menit
   tidak dikirim; worker meminta percobaan ulang.
5. `POST /api/v1/lokasi` mengirim koordinat, akurasi, waktu ambil lokasi perangkat, dan
   penanda lokasi tiruan.
6. Server menolak duplikat dalam 5 menit terakhir, menolak tracking di luar jam tugas
   (belum check-in atau sudah ≥ 17.00 WITA), lalu menyimpan titik baru.
7. Dashboard memanggil `GET /api/v1/lokasi/terakhir` setiap 60 detik.

WorkManager tidak bersifat real-time: Doze/hemat baterai dapat menunda eksekusi. Untuk
kebutuhan presisi tinggi, fitur ini bukan pengganti live tracking.

## 3. Endpoint

### `POST /api/v1/lokasi`

Hanya akun personel (admin ditolak 403).

```json
{
  "latitude": -8.65629,
  "longitude": 115.22144,
  "akurasi_m": 12.5,
  "captured_at": "2026-11-30T07:25:00Z",
  "is_mock_suspect": false
}
```

- Koordinat divalidasi; `captured_at` dipakai bila masih dalam 24 jam, selain itu jam server.
- Titik kedua dalam 5 menit terakhir diabaikan (`200` dengan pesan "sudah tercatat").

### `GET /api/v1/lokasi/terakhir`

Hanya atasan/pimpinan/admin; hasil dibatasi `satker_akses`.

Parameter opsional: `satker_id`, `personel_id`.

Mengembalikan seluruh personel aktif dalam cakupan, termasuk yang belum pernah mengirim
lokasi (`latitude`, `longitude`, `captured_at` bernilai `null`).

## 4. Dashboard

Menu **Absensi → Tracking Personel** (`/tracking`).

- Peta OpenStreetMap dengan penanda per personel.
- Warna penanda: hijau ≤ 2 jam, kuning ≤ 24 jam, abu-abu lebih lama.
- Popup berisi nama, pangkat/NRP, satker, waktu lokasi, akurasi, dan peringatan lokasi tiruan.
- Tabel lokasi terakhir diurutkan dari yang terbaru, dengan status "Baru saja/x menit lalu".
- Filter satker dan tombol muat ulang; auto-refresh 60 detik.

## 5. Izin dan privasi

- Izin Android: `ACCESS_FINE_LOCATION`/`ACCESS_COARSE_LOCATION` dan
  `ACCESS_BACKGROUND_LOCATION` (Android 10+).
- Wizard izin menjelaskan tracking dan meminta izin latar belakang. Pengguna lama dapat
  mengaktifkannya lewat **Profil → Tracking Lokasi → Aktifkan Lokasi Latar Belakang**
  (membuka Pengaturan Android: Izin → Lokasi → Izinkan sepanjang waktu).
- Tracking hanya berjalan bila pengguna login **dan** memiliki check-in terbuka; pengiriman
  berhenti setelah check-out atau pukul 17.00 WITA. Logout/penghapusan sesi juga menghentikan
  pengiriman karena worker tidak menemukan sesi.
- Lokasi hanya dapat dilihat atasan/pimpinan/admin dalam cakupan satker.

### Play Store

`ACCESS_BACKGROUND_LOCATION` adalah izin sensitif. Sebelum rilis:

1. Isi deklarasi **Location permissions → Background location** di Play Console.
2. Sertakan video singkat yang menunjukkan fitur tracking dan penjelasan izin.
3. Perbarui **Data safety**: lokasi perkiraan/tepat dikumpulkan untuk absensi dan tracking,
   termasuk di latar belakang; tidak dibagikan.
4. Pastikan kebijakan privasi menyebut pengiriman lokasi berkala.
5. Jelaskan manfaat fitur (pemantauan anggota saat bertugas) dan bahwa pengguna dapat
   mencabut izin kapan saja.

Tinjauan Play dapat menolak atau meminta klarifikasi jika tracking dianggap tidak esensial.
Pertimbangan lanjutan: batasi tracking hanya saat ada check-in terbuka (on-duty) agar lebih
mudah dijustifikasi dan mengurangi volume data.

## 6. Batasan

- Tracking **tidak berjalan untuk shift malam** (piket mulai 20.00) karena batas 17.00 WITA.
  Bila shift malam perlu dipantau, batas jam harus diubah menjadi per-status atau configurable.
- Tidak ada halaman riwayat tracking; data mentah disimpan untuk audit.
- Retensi belum otomatis. Contoh pembersihan manual:

```sql
DELETE FROM lokasi_personel WHERE captured_at < now() - interval '90 days';
```

- Lokasi tiruan ditandai `is_mock_suspect` dan ditampilkan di dashboard, tidak otomatis ditolak.
- Di emulator, akurasi GPS bisa ±100 m.
- Tracking tidak menggantikan absensi/strong point; keduanya tetap memakai validasi radius.

## 7. Verifikasi

- API: `POST /lokasi` 200 saat check-in dan sebelum 17.00 WITA; 422 bila belum check-in,
  sudah check-out, atau setelah 17.00; 403 dengan akun admin; 422 koordinat salah.
- Android: logcat `WM-WorkerWrapper` menampilkan `PelacakLokasiWorker` `SUCCESS`; baris
  `lokasi_personel` bertambah.
- Dashboard: `/tracking` menampilkan penanda dan waktu lokasi terbaru.
