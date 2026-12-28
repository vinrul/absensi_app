# Aplikasi Robot Absensi

Aplikasi web terpisah (`robot/`) untuk **superuser/admin sistem** yang mengelola absensi
otomatis personel tertentu. Absensi yang dihasilkan langsung masuk ke tabel `absensi` /
`absensi_ph` sehingga tampil di dashboard, rekap, dan laporan seperti absensi biasa.

## Login & akses

- Login memakai akun superuser yang sudah ada (`admin_sistem`, mis. `superuser` dari seed)
  dengan kanal `client=robot` dan cookie refresh terpisah `kinerja_robot_refresh`.
- Endpoint `/api/v1/robot/*` menolak akun selain `admin_sistem` (403). Akun admin lain
  (admin Polda/Polres/satker) juga ditolak saat login kanal robot.
- Hanya personel yang sudah **ditambahkan ke daftar Anggota Robot** yang dapat dibuatkan
  absensi robot dan diedit/dihapus lewat halaman **Kelola Absensi**.

## Daftar anggota robot & pengaturan dinas kantor

1. Buka **Anggota Robot** → **Tambah Personel**, cari dari data `personel`, lalu tambahkan.
2. Klik **Atur** untuk mengisi:
   - **Rentang jam masuk kantor** (mis. `07:00`–`07:30`).
   - **Rentang jam pulang kantor** (mis. `16:00`–`16:30`).
   - **Kanal absensi di laporan** (`Android` atau `iOS`, default `Android`) — kanal perangkat yang
     dicatat pada `absensi`/`absensi_ph` sehingga laporan dashboard menampilkan badge kanal
     Android/iOS biasa, bukan kanal khusus robot.
   - **Aktif** untuk mengizinkan robot berjalan.
   - **Foto wajah referensi robot** (JPG/PNG, maks. 5 MB/foto, maks. 50 foto/anggota).
3. Unggah foto dilakukan di browser: MediaPipe Face Landmarker mendeteksi wajah lalu
   memotongnya persegi **tepat di area wajah** (skala 1,22× kotak wajah, JPEG maks. 640 px).
   Server menormalkan lagi menjadi JPEG persegi maks. 640 px.
4. Menghapus anggota dari daftar tidak menghapus data personel, absensi lama, atau penempatan
   strong point; hanya pengaturan robot, foto robot, dan jadwal robot miliknya yang dihapus.

## Alur otomatis harian

Penjadwal latar belakang berjalan di backend (`APP__ROBOT_ENABLED`, default `true`, interval
`APP__ROBOT_INTERVAL_DETIK`, default 30 detik). Setiap anggota aktif mendapat rencana di
tabel `robot_aksi` untuk tanggal hari ini (WITA), lalu rencana dieksekusi saat `rencana_at`
terlewati. Tombol **Jalankan Scheduler Sekarang** di dashboard robot atau `POST
/api/v1/robot/jalankan` menjalankan satu putaran secara manual.

Di produksi **tidak perlu** memanggil `POST /api/v1/robot/jalankan`: selama
`APP__ROBOT_ENABLED=true` (default), penjadwal mulai otomatis saat backend dinyalakan atau
restart (tick pertama ±5 detik kemudian, lalu tiap `APP__ROBOT_INTERVAL_DETIK`, default 30
detik). Endpoint/tombol tersebut hanya untuk memicu putaran saat itu juga.

### Tanpa jadwal → Dinas Kantor

- Hanya berjalan pada **hari kerja satker** (`satker.hari_kerja`) dan bukan `hari_libur` aktif
  (nasional atau khusus satker).
- Jam check-in dipilih acak dalam rentang jam masuk; jam check-out acak dalam rentang jam
  pulang. Bila jam yang terpilih memiliki menit yang sama dengan absensi sebelumnya
  (status/jenis sama), sistem memilih ulang agar tidak sama.
- Lokasi dipilih acak di dalam radius titik dinas **kantor** satker (jenis `kantor`; bila
  tidak ada, titik aktif pertama). Lokasi yang sama dengan absensi sebelumnya dipilih ulang.
  `jarak_m` dan `dalam_radius` dihitung terhadap titik tersebut.
- Foto dipilih acak dari foto referensi robot, menghindari foto yang sama dengan hari
  sebelumnya bila tersedia lebih dari satu. Setiap foto diberi **variasi ringan**
  (zoom/crop ±90–98%, kecerahan, kontras, suhu warna) sehingga walau hanya satu foto referensi
  hasilnya tetap berbeda tiap hari.
- Metadata liveness (`liveness_passed=true`, `kedip_tengok`, skor 0,86–0,99) dan face match
  (`face_match_lulus=true`, skor di atas ambang `APP__FACE_MATCH_THRESHOLD`) diisi acak yang
  wajar. `kanal` mengikuti pengaturan kanal absensi anggota (`android` atau `ios`),
  `perlu_verifikasi=false`. Penanda internal `device_id='robot'` dipakai untuk pasangan
  check-in/out robot dan tidak diekspos di laporan dashboard.

### Ada jadwal → jadwal menggantikan Dinas Kantor

Jadwal disusun di halaman **Jadwal Robot** untuk anggota robot:

| Status | Perilaku robot |
|---|---|
| **PH / Strong Point** | Anggota harus punya penempatan di titik strong point (`penempatan_ph`). Saat jadwal disimpan, backend membuat/menautkan `jadwal_ph` + `jadwal_ph_personel` (sesi pagi bila mulai < 12:00, sore bila ≥ 12:00). Check-in acak **10–15 menit sebelum** jam mulai PH; check-out acak **10–15 menit setelah** jam selesai PH. Lokasi acak di dalam radius titik strong point. Tercatat di `absensi_ph` **dan** cermin `absensi` status `ph` (`jadwal_ph_id` terisi). |
| **Operasi / Pam** | Jam check-in, jam check-out, dan lokasi diisi saat menyusun jadwal (boleh memilih titik operasi untuk mengisi koordinat otomatis). Robot mencatat dua baris `absensi` status `operasi` dengan `grup_id` sama, lokasi sesuai jadwal. |
| **Dinas Luar** | Jam check-in, jam check-out, dan koordinat lokasi tugas luar diisi saat menyusun jadwal (dapat dipilih lewat peta Leaflet/geocode). Robot mencatat dua baris `absensi` status `dinas_luar` dengan `grup_id` sama, lokasi sesuai jadwal; tidak dibatasi radius titik dinas, jarak ke titik dinas terdekat tetap dihitung untuk `jarak_m`/`dalam_radius`. |
| **Izin / Cuti / Sakit** | Satu baris `absensi` jenis `masuk` pada jam yang diisi; bila jam dikosongkan dipilih acak dalam rentang jam masuk kantor. Foto tetap dari foto referensi robot. |

Semua baris absensi yang dibuat robot (Dinas Kantor, PH, Operasi, Dinas Luar, Izin/Cuti/Sakit,
maupun tambah/edit manual di **Kelola Absensi**) memakai kanal pengaturan anggota
(`android`/`ios`).
Dashboard tidak menampilkan label/badge robot untuk absensi tersebut.

Aturan prioritas: bila ada jadwal robot pada tanggal tersebut, **Dinas Kantor tidak
dijalankan**. Satu tanggal hanya boleh memiliki satu jenis jadwal non-PH; PH boleh lebih dari
satu sesi selama jamnya tidak tumpang tindih. Jadwal PH yang sudah memiliki absensi tidak
dapat diubah.

Rencana hanya dibuat untuk anggota yang sudah memiliki minimal satu foto wajah referensi.
Rencana yang gagal karena prasyarat (foto belum diunggah atau titik dinas belum tersedia)
dihapus dan dibuat ulang otomatis pada putaran penjadwal berikutnya setelah prasyarat tersedia,
sehingga tidak ada lagi rencana gagal permanen. Rencana yang terlewat karena tanggalnya sudah
lewat ditandai `dilewati`; kegagalan lain dicatat di `robot_aksi` beserta pesannya dan tampil
di halaman **Aktivitas Robot**.

### Anti-double absensi (manual vs penjadwal)

Robot tidak akan mencatat absensi lagi bila personel **sudah memiliki absensi manual** atau
absensi yang dibuat lewat halaman **Kelola Absensi Robot** pada tanggal tersebut (baik Dinas
Kantor, Operasi, PH, maupun status lain). Pemeriksaan dilakukan dua kali:

1. Sebelum membuat rencana harian (`pastikan_rencana_hari`) — rencana tidak dibuat sama sekali.
2. Sebelum mengeksekusi rencana (`jalankan_rencana`) — rencana ditandai `dilewati` dengan pesan
   "Sudah ada absensi manual atau dari Kelola Absensi pada tanggal ini; robot tidak mencatat
   absensi lagi".

Yang dihitung sebagai absensi manual adalah baris `absensi`/`absensi_ph` yang tidak tertaut ke
`robot_aksi` lewat kolom `absensi_id`/`absensi_ph_id`. Pada Dinas Kantor, bila check-in sudah
ada tetapi bukan buatan robot, check-out robot juga dilewati. Dengan demikian absensi yang
ditambahkan manual sebelum atau sesudah rencana robot terbentuk tidak akan menghasilkan baris
ganda.

## Kelola Absensi

Halaman **Kelola Absensi** menampilkan kelompok absensi (pasangan masuk/pulang) anggota robot
beserta status, kanal, dan lokasi. Superuser dapat menambah, mengedit, dan menghapus absensi;
semua absensi manual memakai `kanal` pengaturan anggota (`android`/`ios`) dan penanda internal
`device_id='robot'`.

### Status PH / Strong Point

- Status **PH / Strong Point** tersedia di form **Tambah Absensi**. Titik lokasi mengikuti
  **penempatan strong point anggota** (`penempatan_ph`): pilih dari dropdown **Titik Strong
  Point (Penempatan Anggota)**; bila anggota hanya punya satu penempatan, titik dipilih otomatis.
- Bila koordinat masuk/pulang dikosongkan, lokasi diacak di dalam radius titik strong point
  terpilih. Jam pulang wajib diisi dan harus setelah jam masuk.
- Menyimpan PH manual akan mencari `jadwal_ph` pada titik, tanggal, dan sesi yang sama (sesi
  pagi bila mulai < 12:00, sore bila ≥ 12:00); bila belum ada, `jadwal_ph` + `jadwal_ph_personel`
  dibuat otomatis. Data ditulis ke `absensi_ph` **dan** cermin `absensi` status `ph` dengan
  `jadwal_ph_id` dan `grup_id` yang sama. Duplikat PH pada jadwal yang sama ditolak `409`.
- Saat mengedit absensi PH, dropdown titik strong point dapat diganti (ditolak `422` bila
  `jadwal_ph` tersebut dipakai lebih dari satu personel); jadwal PH ikut diperbarui dan bila
  koordinat dikosongkan lokasi diacak ulang di radius titik baru. Tanggal absensi PH tidak
  dapat diubah. Menghapus kelompok absensi PH ikut menghapus baris `absensi_ph` terkait.
- Daftar absensi menampilkan nama strong point (`strong_point_nama`) di bawah status PH.
- Status PH tidak dapat dipilih lewat edit absensi non-PH; tambahkan sebagai absensi PH baru.

### Titik dinas, titik strong point, peta, dan geocode

- Untuk status **Dinas Kantor**, dropdown **Titik Dinas Personel** memuat titik dinas yang
  menjadi penempatan personel (satker/personel) dan mengisi koordinat masuk/pulang otomatis.
- Untuk status **PH / Strong Point**, dropdown **Titik Strong Point (Penempatan Anggota)**
  memuat titik strong point penempatan personel tersebut.
- Koordinat latitude/longitude dapat diisi manual, dipilih dari dropdown, atau diambil dari
  **peta interaktif Leaflet** (klik peta atau geser marker; ada toggle **Lokasi Masuk** /
  **Lokasi Pulang** serta pilihan tampilan Peta/Satelit). Lingkaran radius titik terpilih ikut
  ditampilkan.
- **Geocode:** kolom pencarian alamat memakai Nominatim (OpenStreetMap) untuk mencari koordinat
  dari alamat; setelah koordinat terisi, alamat sekitar ditampilkan lewat reverse geocode
  (debounce 500 ms). Peta, pencarian, dan reverse geocode membutuhkan internet; tanpa internet
  koordinat tetap dapat diisi manual.
- Form **Jadwal Robot** untuk status **Operasi / Pam** dan **Dinas Luar** juga memiliki peta
  interaktif + pencarian alamat yang mengisi `latitude`/`longitude` jadwal. Status Operasi
  dapat memilih titik operasi untuk mengisi koordinat otomatis; status Dinas Luar tidak
  dibatasi radius (koordinat lokasi tugas luar wajib diisi lewat peta/geocode atau manual).

Aplikasi robot memakai paket `leaflet` (beserta `@types/leaflet` untuk TypeScript); modul
geocode ada di `robot/src/lib/geocode.ts` dan komponen peta di
`robot/src/lib/components/PetaPicker.svelte`.

## Uji di staging dengan jam palsu (tanpa menunggu jam)

Jam palsu memungkinkan uji staging kapan saja tanpa menunggu jam 07.00/16.00. Prasyarat:

1. Biner API staging sudah memuat migrasi `0045_robot_absensi.sql` dan `0046_robot_kanal_absensi.sql`
   serta rute `/api/v1/robot/*`.
   Tanda cepat: `GET /api/v1/robot/ringkasan` tanpa token menjawab **401** (bila **404**, biner
   belum diperbarui).
2. `APP__ALLOW_FAKE_TIME=true` di env API staging (staging saat ini sudah `true`: cek
   `GET /api/v1/dev/waktu` → 200) dan `APP__ROBOT_ENABLED=true` (default).
3. Hasil `robot/build` tersaji di domain robot staging (mis. `robot-staging.vinrul.my.id`) dengan
   `/api/` di-proxy ke API staging — lihat [`deploy-vps.md`](deploy-vps.md) §8.4.

### Alur uji dengan jam palsu

Jam palsu **dibekukan** (tidak berjalan sendiri) di memori proses API sampai diubah lagi.

1. Set waktu ke hari kerja (mis. Senin) pukul `06:50` WITA:

   ```bash
   curl -X POST https://absensi-staging.vinrul.my.id/api/v1/dev/waktu \
     -H 'Content-Type: application/json' \
     -d '{"tanggal":"2026-12-21","jam":"06:50","zona":"Asia/Makassar"}'
   ```

   Cek `GET /api/v1/waktu` → `palsu: true`; seluruh UI (dashboard, personel, robot) ikut jam ini.
2. Di UI robot (login superuser): **Anggota Robot** → tambah personel → **Atur** lalu unggah
   minimal satu foto wajah, isi rentang masuk `07:00`–`07:30` dan pulang `16:00`–`16:30`.
3. Klik **Jalankan Scheduler Sekarang** di Dashboard robot (atau `POST /api/v1/robot/jalankan`).
   Rencana hari itu dibuat (`menunggu`) karena jam 06:50 belum melewati rentang.
4. Majukan jam palsu ke tanggal yang sama pukul `08:00`, lalu jalankan scheduler lagi (atau
   tunggu tick otomatis 30 detik) → check-in dieksekusi dengan jam acak dalam `07:00`–`07:30`.
5. Majukan ke `17:00`, jalankan scheduler → check-out dieksekusi dengan jam acak `16:00`–`16:30`.
6. Hari berikutnya: set jam ke tanggal berikutnya `06:50`, jalankan scheduler. Rencana hari
   sebelumnya yang belum dieksekusi ditandai `dilewati`, lalu rencana hari baru dibuat; ulangi
   langkah 4–5.
7. Periksa **Aktivitas Robot** dan **Kelola Absensi** (baris dengan `kanal` sesuai pengaturan
   anggota android/ios, lokasi dalam radius, metadata liveness/face match, foto).
8. Selesai uji: `POST /api/v1/dev/waktu/reset` (atau restart API — override hanya di memori).
   Bila staging tidak dipakai uji lagi, set `APP__ALLOW_FAKE_TIME=false` lalu restart karena
   endpoint `/api/v1/dev/*` tidak memakai autentikasi.

**Jadwal PH/Operasi/Dinas Luar/Izin:** set jam palsu ke tanggal target, buat jadwal di
**Jadwal Robot** sebelum scheduler membuat rencana Dinas Kantor untuk tanggal itu, lalu majukan
jam dan jalankan scheduler. PH check-in jatuh pada `jam_mulai - 10..15 menit` dan check-out
pada `jam_selesai + 10..15 menit`; Operasi, Dinas Luar, dan Izin mengikuti jam jadwal. Bila anggota sudah terlanjur
punya rencana Dinas Kantor pada tanggal itu, hapus anggota dari daftar lalu tambahkan lagi +
unggah foto, kemudian buat jadwal sebelum menjalankan scheduler.

### Opsi tanpa jam palsu (jam nyata)

1. Login superuser, tambah personel, unggah minimal satu foto wajah, lalu atur rentang jam yang
   **sudah lewat hari ini** (WITA), mis. masuk `08:00`–`08:10`, pulang `08:15`–`08:20`.
2. Klik **Jalankan Scheduler Sekarang**; rencana yang `rencana_at`-nya sudah lewat langsung
   dieksekusi dengan jam acak dalam rentang tersebut.
3. Alternatif: isi rentang beberapa menit ke depan lalu biarkan penjadwal mengeksekusi otomatis.

### Catatan saat uji staging

- Header aplikasi menampilkan **jam server WITA realtime** dari `GET /api/v1/waktu` (badge
  **PALSU** muncul saat jam palsu aktif). Tampilan robot memakai tema indigo–cyan dengan
  navigasi atas, berbeda dari dashboard absensi.
- Jam palsu berlaku **global** untuk semua pengguna staging selama aktif; koordinasikan agar tidak
  mengganggu uji lain, dan data absensi uji akan tercatat pada tanggal palsu tersebut.
- **Dinas Kantor** hanya dibuat pada hari kerja satker dan bukan `hari_libur`. Bila memakai jam
  palsu, pilih tanggal hari kerja; bila memakai jam nyata pada Sabtu/Minggu/libur, pakai
  **Jadwal Robot** status Operasi/Dinas Luar/Izin/Cuti/Sakit.
- Rencana dibuat **sekali per hari** per anggota. Bila rentang jam diubah setelah rencana hari
  itu terbentuk, hapus anggota dari daftar lalu tambahkan lagi + unggah foto (hapus anggota
  menghapus `robot_aksi` lewat cascade). Rencana yang gagal karena foto belum diunggah otomatis
  diulang setelah foto tersedia — cukup klik **Jalankan Scheduler Sekarang** atau tunggu tick
  berikutnya.
- Setelah uji, nonaktifkan **Aktif** atau hapus anggota, lalu hapus absensi uji lewat **Kelola
  Absensi** (menghapus anggota tidak menghapus baris `absensi`).

## Halaman web

| Halaman | Fungsi |
|---|---|
| `/login` | Login superuser kanal `robot` |
| `/dashboard` | Ringkasan anggota, jadwal, rencana, berhasil/gagal/dilewati hari ini + log singkat + tombol jalankan scheduler |
| `/personel` | Daftar anggota robot, tambah dari data personel, atur rentang jam, unggah/hapus foto wajah (crop pas wajah), hapus dari daftar |
| `/jadwal` | Susun/edit/hapus jadwal PH, Operasi, Dinas Luar (dengan peta + geocode lokasi), Izin, Cuti, Sakit per bulan |
| `/absensi` | Daftar kelompok absensi (masuk/pulang) anggota robot; tambah (termasuk PH/Strong Point), edit, hapus; dropdown titik dinas/titik strong point, peta interaktif + geocode, dan input lat/lng |
| `/aktivitas` | Log rencana & hasil eksekusi robot |

## API ringkas (khusus superuser)

```
GET    /api/v1/robot/ringkasan
POST   /api/v1/robot/jalankan
GET    /api/v1/robot/personel?q&page&per_page     POST /api/v1/robot/personel
GET    /api/v1/robot/personel/tersedia?q&page&per_page
GET|PATCH|DELETE /api/v1/robot/personel/{personel_id}
GET|POST /api/v1/robot/personel/{personel_id}/foto-wajah
GET|DELETE /api/v1/robot/foto-wajah/{foto_id}
GET|POST /api/v1/robot/jadwal?dari&sampai&personel_id
       # status jadwal: ph | operasi | dinas_luar | izin | cuti | sakit
PATCH|DELETE /api/v1/robot/jadwal/{id}
GET|POST /api/v1/robot/absensi?personel_id&status&dari&sampai&q&page&per_page
       # POST status ph menerima strong_point_id penempatan anggota; GET memuat strong_point_id/strong_point_nama
PATCH|DELETE /api/v1/robot/absensi/{personel_id}/{grup_id}
GET    /api/v1/robot/aktivitas?tanggal&personel_id&limit
```

Semua mutasi otomatis diaudit middleware (`POST/PATCH/DELETE`).

## Tabel database (`0045_robot_absensi.sql` + `0046`/`0047`)

- `robot_personel` — PK `personel_id`, `aktif`, rentang `jam_masuk_*` dan `jam_pulang_*`,
  `kanal_absensi` (`android`/`ios`, migrasi `0046`).
- `robot_foto_wajah` — foto referensi robot (path berkas di `<APP__UPLOAD_DIR>/robot-wajah/…`).
- `robot_jadwal` — jadwal status `ph/operasi/dinas_luar/izin/cuti/sakit` per tanggal, koordinat
  operasi/dinas luar, `strong_point_id`, `jadwal_ph_id` (constraint status diperbarui migrasi
  `0047_robot_jadwal_dinas_luar.sql`).
- `robot_aksi` — rencana & log eksekusi (`sesi_key` unik per personel/tanggal, `rencana_at`,
  `hasil` menunggu/berjalan/berhasil/gagal/dilewati, `data jsonb` berisi foto/koordinat).
- Check constraint `kanal` di `refresh_token`, `absensi`, `absensi_ph` ditambah nilai `robot`
  (dipakai sesi login robot; absensi sendiri memakai `kanal_absensi` anggota).

## Konfigurasi env backend

| Env | Default | Keterangan |
|---|---|---|
| `APP__ROBOT_ENABLED` | `true` | Jalankan penjadwal robot di backend |
| `APP__ROBOT_INTERVAL_DETIK` | `30` | Interval penjadwal (minimal 5 detik) |

## Menjalankan & verifikasi

```powershell
cd robot
bun install
bun run dev                 # http://localhost:5175 (proxy /api → 127.0.0.1:8080)
bun run check
bun run build

cd ..\backend
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Login: gunakan akun `admin_sistem` (seed development: `superuser` / `Superuser#2026`).

### Deploy statis

Build robot menghasilkan folder `robot/build/`. Sajikan sebagai SPA dengan fallback ke
`index.html` dan proxy `/api` ke backend (Docker Compose: `deploy/nginx-robot.conf`, port host
8090; VPS nginx: [`deploy-vps.md`](deploy-vps.md) §3.4 dan §8.4). Bila diakses lintas origin,
tambahkan origin robot ke `APP__CORS_ORIGINS`.
