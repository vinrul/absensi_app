# PRD — Aplikasi Absensi & Strong Point Personel Polda Bali

Versi: 1.2 · Status: MVP terimplementasi · Fokus aktif: **absensi kehadiran + strong point**
(modul kinerja/periode tetap ada di kode tetapi dinonaktifkan dari UI)

## 1. Latar belakang

Penilaian kinerja personel di lingkungan Ditreskrimsus Polda Bali masih dilakukan manual:
rekap kehadiran terpisah dari laporan rencana kerja, hasil kerja, dan bukti output,
sehingga penilaian tidak jarang bersifat subjektif dan sulit dipertanggungjawabkan.

Aplikasi ini menyatukan **absensi kehadiran** dan **strong point** (perintah hadir) dalam satu
alur digital: titik per satker, jadwal bulanan per sesi, penempatan anggota tetap, serta rekap
telat/pulang cepat per sesi. Modul penilaian kinerja (bobot
20/20/30/30, rencana/hasil/output/periode) masih tersimpan di kode dan database, tetapi
**menu serta navigasinya dinonaktifkan** sampai ada keputusan produk berikutnya.

Laporan absensi dan strong point kini memakai **rentang tanggal** (`dari`–`sampai`), bukan
periode bulanan.

## 2. Tujuan & metrik keberhasilan

| Tujuan | Metrik |
|---|---|
| Kehadiran tercatat objektif | ≥ 95% personel absen melalui aplikasi; penyimpangan lokasi < 2% |
| Strong point terlaksana sesuai jadwal | ≥ 95% sesi pagi/sore memiliki check-in & check-out dalam jendela waktu |
| Kepatuhan jam sesi terukur | 100% check-in/check-out menghasilkan `menit_telat`/`menit_pulang_cepat` yang dapat ditelusuri |
| Laporan siap pakai | Rekap absensi & strong point per rentang tanggal dapat diekspor PDF tanpa rekap manual |
| (Dorman) Penilaian transparan | 100% nilai dapat ditelusuri ke `penilaian_detail` bila modul diaktifkan kembali |

## 3. Pengguna & hak akses

Struktur organisasi **3 level**: Polda → Polres → Satker. Satker dapat berada langsung di
bawah Polda maupun di bawah Polres. Peran admin dan pimpinan memiliki **cakupan satker**
(`scope_satker_id`) yang menentukan luas data yang boleh dikelola/dilihat.

Akun dibagi menjadi dua jenis:

- **Admin** — mengelola sistem, memakai **username** (tanpa NRP), hanya login lewat dashboard web,
  dan tidak memiliki kewajiban absensi. Halaman pengelolaannya terpisah: **Akun Admin**.
- **Personel** — pegawai yang wajib absen, memakai **NRP**. Atasan langsung dan personel hanya
  memakai **Android**; pimpinan memakai Android dan dashboard web. Halaman pengelolaannya:
  **Data Personel**.

| Peran | Cakupan data | Kemampuan utama |
|---|---|---|
| **Personel** | Data sendiri | Absen, strong point (check-in/out per sesi), riwayat; modul kinerja dorman |
| **Atasan Langsung** | Satker + bawahan | Semua di atas untuk dirinya + verifikasi absensi/PH, mengelola titik dinas; modul kinerja dorman |
| **Admin Sistem** | Semua | Seluruh master, akun admin, audit log, serta **jam buka absensi & strong point**, **allowlist akses web personel**, dan **versi aplikasi Android/iOS** (khusus superuser); periode/penilaian dorman |
| **Admin Polda** | Polda + seluruh turunannya | Kelola satker/personel (termasuk menandai **sedang pendidikan**), titik strong point, jadwal & penempatan, audit log |
| **Admin Satker Polda** | Satu satker di level Polda | Kelola master data (termasuk menandai personel **sedang pendidikan**), jadwal, penempatan, dan titik strong point **dalam cakupannya**; rekap absensi & strong point; **tanpa dashboard/peta/tracking** |
| **Admin Polres** | Polres + satker di bawahnya | Kelola master data (termasuk menandai personel **sedang pendidikan**), jadwal, penempatan, dan titik strong point **dalam cakupannya**; rekap absensi & strong point; **tanpa dashboard/peta/tracking** |
| **Admin Satker Polres** | Satu satker di level Polres | Kelola master data (termasuk menandai personel **sedang pendidikan**), jadwal, penempatan, dan titik strong point **dalam cakupannya**; rekap absensi & strong point; **tanpa dashboard/peta/tracking** |
| **Pimpinan Polda** | Polda + seluruh turunannya | Dashboard kehadiran, rekap, laporan |
| **Pimpinan Satker Polda** | Satu satker di level Polda | Dashboard & laporan satkernya |
| **Pimpinan Polres** | Polres + satker di bawahnya | Dashboard & laporan lingkungan Polres |
| **Pimpinan Satker Polres** | Satu satker di level Polres | Dashboard & laporan satkernya |
| **Pimpinan** | Global (semua satker) | **Hanya kartu ringkasan + peta** di Dashboard dan peta Tracking; tanpa tabel detail, rekap rinci, master data, atau pengelolaan |

Aturan teknis: setiap query difilter `satker_id = ANY(cakupan)`; cakupan dihitung dari
`personel_role.scope_satker_id` (rekursif ke turunan). Personel biasa hanya menerima baris
miliknya pada daftar absensi/penilaian dan tidak dapat mengakses dashboard pimpinan.
Radius titik dinas hanya dapat diatur/diubah oleh **Admin Sistem** (superuser/admin global)
atau **Admin Polda**. **Titik apel** bersifat global (dipakai semua satker) dan hanya dapat
dikelola oleh superuser, Admin Polda, dan Admin Polres; admin satker Polda/Polres tidak
memperoleh akses pengelolaan titik apel.

## 4. Ruang lingkup

**Termasuk (MVP aktif):**
- Autentikasi NRP (personel) atau username (admin) + password, refresh token, ganti password
- Master organisasi 3 level (Polda → Polres → Satker) + jam kerja & hari kerja per satker,
  zona waktu (WIB/WITA/WIT) dan jam pulang Sabtu untuk hari kerja setengah hari
- **Kalender hari libur** nasional/cuti bersama dan libur khusus satker; tanggal libur
  otomatis dikeluarkan dari perhitungan absensi (tidak mengubah jadwal strong point)
- 12 peran dengan cakupan satker (admin & pimpinan ber-scope)
- Titik dinas dengan radius (default 20 m; **perubahan radius hanya admin global/Polda**), peta OSM + mode satelit + pencarian alamat
- **Titik apel global** untuk semua satker (radius default **20 m**), dikelola hanya oleh superuser, Admin Polda, dan Admin Polres; check-in apel dihitung sebagai **Dinas Kantor** (`via_apel=true`), tanpa check-out di titik apel
- Absensi masuk/pulang: 8 status kehadiran, validasi radius sisi server, selfie wajib dengan
  deteksi wajah di perangkat untuk status presensi, antrean offline, verifikasi atasan untuk
  data offline/mock; laporan per rentang tanggal
- **Strong Point v2**: titik dapat dimiliki Polda/Polres/satker (satker tanpa titik sendiri memakai
  titik induk), **penempatan boleh beberapa titik per anggota**, jadwal disusun **per bulan**
  (sesi pagi/sore), **salin/fallback jadwal bulan sebelumnya**, check-in/out wajib lokasi, telat
  & pulang cepat, rekap + PDF per rentang tanggal
- **Pengingat jadwal tanpa FCM** (notifikasi lokal WorkManager di Android)
- **Modul Operasi**: CRUD operasi (nama + rentang tanggal), titik operasi beradius, rekap harian
  dan rekap rentang tanggal personel berstatus Operasi dibandingkan titik terdekat (+ PDF)
- Dashboard kehadiran harian (filter tanggal + satker) dan rekap absensi/strong point
- Audit log mutasi + pembatasan laju permintaan
- Dokumentasi API (`/docs`, `/api-docs/openapi.json`)

**Dorman (kode & data dipertahankan, menu dinonaktifkan):**
- Rencana kerja, hasil kerja, output, persetujuan/verifikasi kinerja
- Periode bulanan, bobot indikator, perhitungan nilai, kesiapan satker, laporan penilaian

**Belum termasuk:**
- Integrasi SSO/AD Polri, absensi via mesin sidik jari
- Push daring (FCM) — pengingat lokal sudah tersedia; pusat notifikasi web belum ada UI
- Ekspor CSV rekap strong point
- Multi-instansi/Redis untuk scaling horizontal
- Tanda tangan digital pada laporan

## 5. Kebutuhan fungsional

### FR-01 Autentikasi
- Login admin memakai **username**; login personel memakai **NRP**. Pesan gagal seragam.
- Parameter `client` (`web`/`android`/`personel_web`/`ios`) menentukan kanal. Akun admin hanya
  boleh `web`; `client=android`, `client=ios`, dan `client=personel_web` hanya menerima akun
  personel (pimpinan/atasan termasuk).
- **Allowlist akses web personel:** bila `APP__WEB_PERSONEL_ALLOWLIST_ENABLED=true`, login,
  refresh, dan request kanal `personel_web` hanya diizinkan untuk personel aktif yang tercatat
  di tabel `akses_web_personel` (`aktif=true` dan `berlaku_sampai` kosong atau belum lewat).
  Personel yang tidak terdaftar ditolak 403 dengan pesan seragam; Android (`client=android`),
  iOS (`client=ios`), dan dashboard (`client=web`) tidak terpengaruh. Allowlist dikelola
  **hanya oleh superuser (`admin_sistem`)** lewat endpoint `/pengaturan/akses-web-personel*`
  dan halaman dashboard **Pengaturan → Akses Web Personel** (`/akses-web-personel`) — dapat
  tambah per personel, impor massal NRP, ubah keterangan/masa berlaku/aktif, dan hapus.
  Menonaktifkan atau menghapus entri langsung mencabut refresh token kanal `personel_web`.
  Bila saklar `false` (default), perilaku lama berlaku (semua personel aktif boleh login web).
- Dashboard web hanya menerima akun yang memiliki **role admin atau pimpinan**. Akun dengan
  role atasan/personel saja ditolak (403) dan diarahkan memakai aplikasi Android atau iOS. Bila satu akun
  memiliki beberapa role, akses dashboard terbuka karena adanya role pimpinan/admin; kemampuan
  di dalam dashboard mengikuti gabungan role tersebut (mis. pimpinan yang juga atasan langsung
  tetap dapat memutuskan rencana bawahannya).
- Access token 15 menit; refresh token 30 hari dengan rotasi; logout mencabut token.
- Password minimal 8 karakter, kombinasi huruf & angka; `must_change_password` diset saat akun dibuat.
- Pembatasan 5 percobaan login/menit/IP → HTTP 429 + `Retry-After`. Dapat dinonaktifkan
  sementara lewat `APP__RATE_LIMIT_ENABLED=false`; **default konfigurasi saat ini nonaktif**,
  aktifkan kembali dengan `APP__RATE_LIMIT_ENABLED=true`.
- Avatar/foto profil personel memakai **foto wajah (face match) pertama yang diunggah**; bila
  belum ada, fallback ke foto profil lama. Unggah foto profil manual tidak lagi disediakan di UI
  dashboard, web personel, Android, maupun iOS. Profil personel dapat diubah sendiri untuk nama,
  **pangkat** (combobox 22 tingkat Polri termasuk Brigpol, 17 pangkat ASN/PNS dari
  Juru Muda I/a sampai Pembina Utama IV/e, atau 4 golongan PPPK: III, V, VII, IX), **jabatan**,
  telepon, serta email. Satker, NRP, jenis akun, dan peran tetap hanya dapat diubah admin.
- Halaman **Profil & Pengaturan** Android menyediakan avatar (foto wajah pertama), kelola foto
  wajah, edit profil, dan ganti password. Kolom password memiliki ikon mata untuk
  menampilkan/menyembunyikan isian. Ganti password mencabut seluruh sesi sehingga pengguna harus
  login kembali.
- Halaman **Profil Saya** di dashboard (`/profil`, untuk admin & pimpinan) menyediakan ganti
  password dengan tombol mata pada tiap kolom. Avatar tampil di sidebar dan header mengikuti foto
  wajah pertama; setelah ganti password seluruh sesi dicabut dan pengguna diarahkan ke halaman
  login.
- Foto profil/avatar yang tersedia ditampilkan di Beranda; bila belum ada, Beranda tidak
  menampilkan avatar maupun placeholder.

### FR-02 Absensi harian
- Status: dinas kantor, dinas luar, PH (Perintah Hadir), piket/shift (8/12/24 jam, bebas),
  pendidikan, lepas dinas, libur nasional, cuti, izin, sakit, tanpa keterangan.
- Aplikasi Android menampilkan alur bertahap: tombol **Absensi** → validasi lokasi (peta OSM,
  titik dinas terdekat, radius, jarak, akurasi) → pilihan status → selfie wajib → kirim atau
  simpan offline.
- Tombol absen mengikuti status server hari ini: hanya Masuk bila belum masuk, hanya Pulang bila
  sudah masuk; bila status server tidak dapat diambil, kedua tombol ditampilkan dan mode offline aktif.
- Status **PH** pada absensi harian berbeda dari modul PH/Strong Point yang memiliki jadwal,
  strong point, dan absensi sendiri.
- Status yang dihitung hadir wajib menyertakan koordinat GPS; server menghitung jarak ke titik
  dinas terdekat (Haversine) dengan toleransi akurasi GPS.
- Di luar radius → HTTP 422 dengan pesan jarak aktual dan radius.
- Data ditandai `perlu_verifikasi` bila: offline, mock location, akurasi > 100 m, atau status
  tanpa keterangan.
- Server menerapkan kebijakan lokasi tiruan `APP__MOCK_LOCATION_POLICY`: `flag` menyimpan data
  dengan `perlu_verifikasi=true`, `reject` menolak dengan HTTP 422. Default development `flag`,
  produksi disarankan `reject`.
- `client_uuid` menjamin idempotensi pengiriman ulang antrean offline.
- **Dinas Luar wajib check-in dan check-out.** Scan kedua pada hari yang sama menjadi
  check-out; setelah check-out, status hari tersebut selesai.
- **Piket/Operasi lintas hari:** check-out pada hari berikutnya (mis. shift 25 Nov 20:00 s.d.
  26 Nov 08:00) menandai tanggal check-out sebagai **lepas dinas**. Hari itu dihitung hadir;
  bila check-out tidak dilakukan, hari berikutnya dihitung tidak absen (TA).
- **Pendidikan:** hanya dapat dipilih personel yang ditandai admin sedang pendidikan (checkbox
  **Sedang pendidikan** di Data Personel; `PATCH /personel/{id}` dengan `sedang_pendidikan`).
  Cukup check-in + selfie, tanpa GPS/radius, sekali sehari, dihitung hadir dan bukan TA.
- **Piket berdurasi (8/12/24 jam):** personel memilih Piket/Shift lalu memilih durasi lewat
  wizard piket; server menyimpan `piket_jenis`. Check-in wajib radius seperti piket biasa.
  Check-out diterima sampai durasi + 1 jam (9/13/25 jam); lewat batas itu catatan ditutup
  sehingga scan berikutnya menjadi check-in baru. Check-out lebih cepat tetap diterima dan
  dicatat sebagai pulang cepat. Check-out lintas hari menandai tanggal check-out sebagai
  lepas dinas dan personel tetap boleh check-in status lain di hari tersebut.
- **Piket Bebas:** cukup check-in (tanpa kewajiban radius dan tanpa check-out), maksimal sekali
  per hari. Personel yang sudah piket bebas pagi hari tetap boleh check-in status lain atau
  piket berdurasi pada malam harinya.
- **Lepas Dinas:** dapat dipilih personel lewat wizard piket (mis. jatah libur setelah piket
  berhari-hari); cukup check-in + selfie, tanpa GPS/radius, sekali sehari, dihitung hadir
  sehingga laporan tidak menandainya tidak absen (TA).
- **Check-out Dinas Kantor di luar kantor (tugas luar):** saat masih ada check-in Dinas Kantor
  terbuka, personel yang mendapat tugas keluar kantor dan tidak bisa kembali dapat memilih
  **Check-out di Luar Kantor?** di layar lokasi/scan (cukup oleh personel, tanpa persetujuan
  atasan). Server mencatat satu check-out Dinas Kantor di luar kantor: status tetap
  **Dinas Kantor**, `tugas_luar=true`, jam pulang terisi, tanpa radius/QR tetapi tetap
  wajib GPS + selfie dan harus sebelum tengah malam; tidak membuat sesi Dinas Luar baru atau
  check-out kedua. Laporan matriks/PDF menampilkan jam pulang dan badge **TL** (tugas luar),
  dashboard menampilkan badge **Tugas Luar**. Data lama yang beralih Dinas Kantor → Dinas Luar
  (**DK → DL**, `alih_dari`) tetap ditampilkan di laporan.
- **Jam buka absensi dapat diatur superuser:** Dinas Kantor dibuka `menit_buka_absensi`
  sebelum jam masuk satker (default 30 menit). Nilai diubah terpisah dari jam buka strong point
  lewat dashboard **Pengaturan → Jam Buka Absensi** (`/jam-buka`, `GET/PUT
  /pengaturan/jam-buka`, khusus role `admin_sistem`).
- **Kartu QR titik dinas & titik apel (Dinas Kantor):** halaman **Titik Dinas** dan **Titik Apel**
  dapat mencetak kartu QR per titik atau massal. QR dinas berisi `SIAPBALI:TITIK:<kode>`;
  QR apel berisi `SIAPBALI:APEL:<kode>` (kode 12 karakter stabil dari UUID), dicetak 4 kartu
  per A4. Aplikasi Android memakai urutan **scan QR → ambil lokasi GPS → selfie → kirim**,
  sedangkan aplikasi web personel memakai **pilih status → scan QR → validasi lokasi GPS →
  selfie → kirim**; keduanya untuk absensi **Dinas Kantor** (check-in dan check-out). QR titik dinas harus cocok
  dengan titik dinas terdekat; QR titik apel hanya diterima untuk **check-in** dan memakai radius
  titik apel. Check-out wajib di titik dinas (QR apel ditolak 422). Absensi apel tetap berstatus
  Dinas Kantor dengan penanda `via_apel`, dan rekap menampilkan **DK-Apel**. Status lain dan strong
  point tidak memakai QR. Server memvalidasi kode bila dikirim; absensi offline dan klien lama
  tanpa kode tetap diterima. Validasi lokasi GPS tetap menjadi penentu. Web personel memakai
  `BarcodeDetector` bila tersedia (Chrome/Edge) dengan fallback `jsqr`, plus input kode manual
  12 karakter.
- Satu absen masuk dan satu absen pulang per personel per hari.
- **Selfie wajib untuk status presensi** (dinas kantor, dinas luar, piket/shift, operasi/pam, PH,
  pendidikan, lepas dinas). Sebelum tombol selfie aktif, pengguna menyelesaikan **active
  liveness tahap 1** dengan tantangan seragam `kedip_tengok`: kedipkan mata (tutup lalu buka),
  tengok kepala ke satu sisi, lalu tengok ke sisi sebaliknya. Android memakai MediaPipe Face
  Landmarker (`face_landmarker.task`) di perangkat lalu Face Detector untuk memotong area
  wajah dan memperkecil foto (maks. 640 px, JPEG) sebelum mengirim base64. iOS memakai Vision
  face landmarks; web personel memakai kamera browser (`capture="user"`, fallback unggah
  file) dengan MediaPipe Tasks Vision (WASM + model di `static/mediapipe/`) dan memperkecil
  foto maks. 1280 px sebelum base64. Klien mengirim `liveness_passed`, `liveness_challenge`,
  dan `liveness_skor`; `liveness_passed=false` (termasuk fallback unggah foto) membuat server
  menandai absensi `perlu_verifikasi=true`, sedangkan klien lama tanpa metadata tetap
  diterima. Server menolak HTTP 422 bila foto tidak dilampirkan atau skor liveness di luar
  0..1. Cuti/izin/sakit tidak memerlukan selfie.
- Deteksi wajah dan liveness gerak tahap 1 hanya membuktikan ada wajah yang bergerak sesuai
  tantangan pada frame kamera, bukan bahwa wajah itu milik pemilik akun atau bebas dari
  replay. **Face match** selfie terhadap foto referensi personel diputuskan di server lewat
  sidecar InsightFace (SCRFD-500M + ArcFace MobileFaceNet, embedding 512-d) dengan kebijakan
  `APP__FACE_MATCH_POLICY=off|flag|reject`; skor cosine, status lulus, model, dan foto
  referensi disimpan di `absensi`/`absensi_ph` (`face_match_*`) dan dikembalikan di DTO.
  Mode `flag` menandai `perlu_verifikasi` bila wajah tidak cocok/ragu, mode `reject` menolak
  HTTP 422. Rincian pemasangan, backfill foto lama, dan kalibrasi: `docs/face-match.md`.
  Dashboard menampilkan hasil face match (skor cosine dan badge lulus/gagal) di Rekap
  Kehadiran (matriks & ringkasan), Rekap Harian, Verifikasi Offline, Detail per Orang,
  Riwayat Absensi, Rekap Harian Strong Point, Rekap Strong Point, dan detail per personel
  Strong Point. Halaman **Master Data → Foto Wajah Ditolak** (`/foto-wajah-ditolak`)
  menampilkan foto referensi yang ditolak beserta alasan penolakan, identitas personel
  (NRP, nama, pangkat, jabatan/unit), satker, foto, waktu unggah/ditolak, model, jumlah
  wajah terdeteksi, skor deteksi, dimensi foto/wajah, pengunggah, pencarian, filter satker
  hierarkis, pagination, dan aksi hapus foto. Anti-spoofing lapisan kedua belum diterapkan;
  lihat `docs/selfie.md`.
- Dashboard **Rekap Kehadiran** menampilkan status liveness (lulus/gagal) pada matriks harian
  dan modal verifikasi. Strong Point (web personel, Android, iOS) memakai selfie wajib dengan
  active liveness `kedip_tengok` untuk check-in dan check-out; metadata disimpan di
  `absensi_ph` (migrasi `0038`) dan `liveness_passed=false` (termasuk fallback unggah foto
  web) menandai absensi PH `perlu_verifikasi`. Klien lama tanpa metadata tetap diterima.
  Mode ketat opsional (default `false`): `APP__ABSENSI_REQUIRE_LIVENESS=true` mewajibkan
  metadata liveness lulus untuk status absensi yang wajib selfie, sedangkan
  `APP__STRONG_POINT_REQUIRE_LIVENESS=true` mewajibkan selfie + metadata liveness lulus untuk
  check-in/check-out Strong Point; pelanggaran ditolak HTTP 422.
- Admin dalam cakupan personel dapat mengunggah **banyak foto wajah acuan** per personel melalui
  **Data Personel → Foto** (JPG/PNG, maks. 5 MB/foto, 10 berkas/unggahan, total 20/personel).
  Tabel personel menampilkan **satu foto perwakilan** (foto pertama yang diunggah) pada kolom
  Foto Wajah beserta status kesiapan face match (`Siap face verifikasi`, `Foto ditolak` +
  alasan, `Belum siap`, atau `Belum ada foto`). Foto pertama yang diunggah juga dipakai sebagai foto
  profil/avatar personel di dashboard, web personel, Android, dan iOS; unggah foto profil manual
  dihapus dari UI. Foto disimpan di tabel `personel_foto_wajah` dan endpoint `GET/POST
  /personel/{id}/foto-wajah` serta `DELETE /personel/{id}/foto-wajah/{foto_id}`.
- Personel juga dapat mengelola **foto wajahnya sendiri** untuk kebutuhan face match melalui
  **Profil → Foto Wajah** di web personel, Android, dan iOS, memakai endpoint self-service
  `GET/POST /foto-wajah` dan `DELETE /foto-wajah/{foto_id}` dengan batas yang sama (JPG/PNG,
  maks. 5 MB/foto, 10 berkas/unggahan, total 20/personel). UI menyediakan dua pilihan:
  **Kamera** (pratinjau kamera depan dengan deteksi wajah langsung; tombol foto aktif setelah
  wajah terdeteksi) dan **Galeri** (pilih satu atau beberapa foto). Keduanya mendeteksi wajah
  di perangkat (MediaPipe Face Landmarker/Face Detector di web personel & Android, Vision di
  iOS), menolak foto tanpa wajah, lalu memotong persegi di sekitar wajah (1,6x sisi wajah
  terbesar, hasil JPEG maks. 640 px) sebelum diunggah. Berkas `foto_url` disajikan lewat
  `/api/v1/files/{key}` dengan cek pemilik atau pengelola dalam cakupan satker. Saat kebijakan
  face match aktif (`flag`/`reject`), unggahan divalidasi sidecar (tepat satu wajah,
  `det_score` dan ukuran wajah minimal) dan embedding-nya disimpan di
  `personel_wajah_embedding` (migrasi `0040`); foto lama dihitung lewat CLI `backfill_wajah`.
- Foto bukti absensi yang diunggah dari Android dapat dilihat di dashboard: galeri pada rekap
  absensi dan tombol Masuk/Pulang pada detail per orang. Berkas hanya dapat diakses pemilik atau
  pengelola dalam cakupan satker.

### FR-03 Rencana kerja

> **Dorman:** halaman, API, dan tabel tetap ada, tetapi menu Kinerja dihapus dari navigasi
dashboard/Android/web personel. Jangan menambah fitur baru tanpa keputusan produk.

- Wajib: program, kegiatan, uraian, tanggal mulai/selesai, periode.
- Opsional: tujuan, indikator, dasar tugas (jenis/nomor/tanggal/perihal), target, tahapan, lampiran.
- Android menyediakan wizard 4 langkah: jenis rencana → dasar tugas → rincian kegiatan → lampiran.
  Rincian kegiatan dapat ditambah lebih dari satu; tiap entri memuat program, kegiatan, uraian,
  tujuan, indikator, target kuantitas/kualitas, dan tanggal mulai/selesai (tabel
  `rencana_tahapan`). Satu wizard menghasilkan satu rencana sehingga satu alur persetujuan.
- Wizard dapat menyimpan **draf** (masih dapat diubah) atau langsung **mengajukan ke atasan**;
  lampiran multi-berkas diunggah setelah rencana tersimpan.
- Rencana berstatus `draft`/`perlu_revisi` dapat dibuka kembali di Android (**Ubah/Perbaiki Rencana**).
  Wizard terisi data lama beserta catatan atasan; perubahan dikirim lewat `PATCH /rencana-kerja/{id}`
  yang juga mengganti daftar rincian kegiatan, lalu dapat langsung diajukan ulang.
- Dashboard **Rencana Kerja** menyediakan filter periode, status, **satker**, dan **personel**,
  halaman **detail** lengkap (uraian, dasar tugas, rincian tahapan, lampiran), serta tombol
  **Export PDF** sesuai filter (kop Polda Bali, A4 landscape) memakai Chrome/Edge headless di server.
  Untuk role pimpinan, tombol **Buat Rencana** dan aksi **Ajukan** disembunyikan (pimpinan hanya
  memantau/memutuskan, bukan menyusun rencana).
- Semua tanggal (dasar tugas, mulai/selesai kegiatan) dipilih lewat **date picker**, bukan input teks.
- Lampiran yang sudah tersimpan dapat dilihat langsung di Android: PDF dirender per halaman dan
  gambar ditampilkan penuh dengan pinch-zoom; tidak memerlukan aplikasi eksternal.
- Hanya pemilik dapat mengubah, dan hanya saat status `draft`/`perlu_revisi`.
- Atasan langsung (atau admin) memutuskan; permintaan revisi wajib menyertakan catatan.
- Persetujuan dapat dilakukan lewat dashboard web maupun tombol **Persetujuan Rencana** di
  Android (kartu di Beranda dan tombol di tab Rencana). Yang berhak adalah pemilik `atasan_id`
  pada rencana tersebut; pimpinan yang ditunjuk sebagai atasan langsung juga dapat memutuskan.
- Akun dual-role (atasan sekaligus bawahan) tetap dapat mengajukan rencana sendiri ke atasannya
  dan memutuskan rencana bawahannya; daftar rencana pribadi dipisahkan dari daftar persetujuan.
- Notifikasi dikirim ke atasan saat diajukan dan ke personel saat diputuskan.

### FR-04 Hasil kerja

> **Dorman** (lihat catatan FR-03).

- Hanya dari rencana berstatus `disetujui`; progres 0–100 memakai slider (default 100%).
- Wizard Android 3 langkah: pilih rencana → realisasi (uraian, progres, realisasi, kendala,
  tanggal) → bukti pendukung. Tersedia **Simpan Draf** dan **Kirim ke Atasan**.
- Draf dan `perlu_revisi` dapat diubah lalu dikirim ulang; detail tersedia untuk semua status.
- Verifikasi menghitung skor kuantitas (realisasi/target), kualitas (input verifikator), dan waktu
  (keterlambatan) — lihat `docs/penilaian.md`.
- Verifikator dapat meminta revisi dengan catatan wajib. Skor kualitas dipilih memakai slider 0–100
  pada layar verifikasi Android. Layar verifikasi dibuka dari kartu di Beranda atau tab Hasil Kerja.
- Dashboard **Hasil Kerja** menyediakan filter periode, status, satker, dan personel, halaman detail
  beserta lampiran bukti, serta **Export PDF** sesuai filter (Chrome/Edge headless). Tombol
  **Tambah Hasil** disembunyikan untuk role pimpinan.

### FR-05 Output

> **Dorman** (lihat catatan FR-03).

- Hanya dari hasil kerja `terverifikasi`.
- Jenis: laporan, dokumen pendukung, foto, video, data/diagram, berita acara, surat/nota dinas,
  link/sistem.
- Jenis selain `link_sistem` wajib berkas; `link_sistem` wajib URL `http(s)://`.
- Wizard Android 3 langkah: pilih hasil kerja → data output (jenis, judul, uraian, tanggal, URL) →
  berkas bukti. Tersedia **Simpan Draf** dan **Kirim ke Atasan**; draf/revisi dapat diubah.
- Status: `draft` → dalam verifikasi → `disetujui` / `perlu_revisi`.
- Kelengkapan dinilai dari keberadaan berkas/tautan saat verifikasi; kesesuaian dan keabsahan
  diisi atasan memakai slider 0–100 (bobot 40/30/30). Permintaan revisi wajib menyertakan catatan.
- Layar verifikasi atasan menampilkan output bawahan langsung yang berstatus dalam verifikasi,
  lengkap dengan detail lampiran.
- Dashboard **Output** menyediakan filter periode, status, satker, dan personel, halaman detail
  (uraian, tautan, komponen nilai, catatan, lampiran), serta **Export PDF** sesuai filter
  (Chrome/Edge headless). Tombol **Tambah Output** disembunyikan untuk role pimpinan.

### FR-06 Periode & penilaian

> **Dorman:** periode bulanan, bobot, dan perhitungan nilai tidak lagi ditampilkan di UI.
> Rekap absensi/strong point memakai rentang tanggal. API & tabel dipertahankan.

- Periode bulanan dengan tanggal mulai/selesai; bobot default 20/20/30/30; total bobot harus 100.
- Perhitungan dapat diulang (idempoten per personel+periode) dan menyimpan komponen mentah.
- Periode tertutup menolak perubahan data baru.

### FR-07 Dashboard & laporan
- Sidebar dashboard memakai menu bergrup: **Dashboard**; **Master Data** (Satker & Jam Kerja,
  Titik Dinas, Titik Apel, Hari Libur, Data Personel); **Absensi** (Rekap Kehadiran, Rekap Harian,
  Detail Rekap, Verifikasi Offline); **Strong Point** (Jadwal, Rekap, Penempatan Anggota, Titik);
  **Operasi** (Daftar Operasi, Titik Operasi, Rekap Harian Operasi, Rekap Operasi);
  **Pengaturan** (Akun Admin, **Jam Buka Absensi**, **Akses Web Personel**, dan **Versi
  Aplikasi** khusus superuser, Audit Log). Menu Penilaian, Print Laporan, Kesiapan Periode,
  dan Periode dihapus; route lama dialihkan ke `/dashboard`. Grup menu yang tidak aktif
  terlipat secara default dan terbuka otomatis saat salah satu halamannya dibuka.
- Halaman **Jam Buka Absensi** (`/jam-buka`, hanya `admin_sistem`) memiliki dua pengaturan
  terpisah: **Jam Buka Absensi** (`menit_buka_absensi`, menit sebelum jam masuk satker) dan
  **Jam Buka Strong Point** (`menit_buka_strong_point`, menit sebelum sesi dimulai); rentang
  0–240 menit, default 30 menit.
- Halaman **Akses Web Personel** (`/akses-web-personel`, hanya `admin_sistem`) mengelola
  allowlist login web personel: daftar + pencarian, tambah personel (cari personel aktif dari
  Data Personel), impor massal NRP, ubah keterangan/tanggal berlaku/status aktif, dan hapus
  dengan konfirmasi. Badge membedakan entri aktif, nonaktif, dan kedaluwarsa. Catatan saklar
  `APP__WEB_PERSONEL_ALLOWLIST_ENABLED` ditampilkan di halaman.
- Halaman **Versi Aplikasi** (`/versi-aplikasi`, hanya `admin_sistem`) menampilkan tiga kartu
  kanal: **Android — Play Store**, **Android — APK (Sideload)**, dan **iOS — App Store**.
  Superuser mengubah versi minimum/terbaru (code & nama), URL toko/APK, SHA-256/ukuran APK,
  catatan rilis, dan status aktif per kanal, dengan validasi sama seperti backend serta
  konfirmasi sebelum menaikkan versi minimum. Catatan saklar server
  `APP__VERSION_GATE_ENABLED` (default `false`) ditampilkan di halaman.
- Dashboard baru: filter **tanggal** + satker, kartu total personel, hadir, belum absensi,
  telat, sesi strong point, **operasi** (jumlah operasi aktif pada tanggal terpilih + jumlah
  personel absensi operasi dalam cakupan), serta cuti/izin/sakit; tabel strong point hari
  itu dan absensi masuk/pulang.
- Dashboard menampilkan **dua tab peta** (Leaflet/OpenStreetMap): **Peta Absensi** dan
  **Peta Strong Point**. Marker memakai **ikon satker** yang diunggah pada master Satker; bila
  belum ada ikon, dipakai marker bawaan berwarna status. Peta absensi memuat marker absensi dan
  titik dinas; peta strong point memuat check-in strong point, titik strong point, dan titik
  dinas. Lapisan dapat dinyalakan/dimatikan, basemap dapat diganti **Jalan/Satelit**, dan klik
  marker membuka detail. Tombol **Layar Penuh** (Fullscreen API) memperbesar peta memenuhi
  layar browser; tekan **Esc** atau tombol **Keluar** untuk kembali. Marker absensi dilewati
  bila personel sudah check-in strong point agar tidak dobel. **Info window (popup) Leaflet**
  untuk marker personel pada dashboard, rekap harian absensi, rekap harian strong point,
  tracking, dan modal lokasi menampilkan **satker** personel beserta unit (bila ada).
- **Pembatasan akses dashboard.** `admin_satker_polda`, `admin_polres`, dan
  `admin_satker_polres` dapat mengelola master data, jadwal, penempatan, dan titik strong point
  **dalam cakupan satkernya**, tetapi tidak dapat membuka dashboard, tracking, atau tampilan peta
  rekap (sub-tab peta dan kolom lokasi disembunyikan). Role **pimpinan** (tanpa cakupan) hanya
  mendapat **kartu ringkasan + peta** di
  Dashboard dan peta Tracking; tabel detail, rekap rinci, dan master data tidak ditampilkan.
  Radius titik dinas hanya dapat diubah oleh **Admin Sistem atau Admin Polda**.
- Halaman **Rekap Absensi** (`/absensi/rekap`) memiliki tiga tab dengan filter **rentang tanggal**:
  - **Rekap Kehadiran**: `dari`–`sampai` + satker; kolom hadir, telat (hari), menit telat,
    dinas luar, piket, cuti, izin, sakit, PH, tanpa keterangan, dan menunggu verifikasi. Kartu
    ringkasan total periode tampil di atas mode **Matriks** maupun **Ringkasan**; klik kartu
    membuka rincian per personel.
  - **Verifikasi**: `dari`–`sampai` + satker + personel; absen masuk dan pulang pada tanggal yang
    sama digabung menjadi satu baris, menampilkan kedua jam dan menit telat.
  - **Detail per Orang**: `dari`–`sampai` + satker + personel; riwayat harian dengan pasangan
    jam masuk/pulang, status, menit telat, status radius, kondisi, dan catatan verifikator.
    Tombol **Lokasi** membuka peta posisi masuk/pulang (OpenStreetMap) beserta status radius.
  Setiap tab menyediakan **Export PDF** sesuai filter aktif (kop Polda Bali, A4 landscape)
  memakai Chrome/Edge headless di server.
- Semua tabel daftar berpaginasi; modul besar memakai pagination server-side
  (`page`/`per_page` pada respons daftar).
- Daftar dan matriks rekap absensi/strong point diurutkan **pangkat tertinggi → terendah**
  (lalu nama A–Z) dan diberi **nomor urut**. Peta rekap harian menampilkan marker bernomor serta
  panel **Personel di Peta** di sisi kiri yang memuat nomor, nama, pangkat, dan status; klik baris
  memfokuskan marker terkait.

### FR-08 Audit & operasional
- Setiap POST/PUT/PATCH/DELETE dicatat (aktor, aksi, entitas, entitas_id, IP, user agent, status).
- Admin global dan admin Polda dapat menelusuri audit log di halaman **Pengaturan → Audit Log**,
  dengan filter entitas, pelaku, dan rentang tanggal, serta detail before/after, IP, dan user agent.
- Backup harian database + berkas unggahan dengan retensi 30 hari (`deploy/backup.sh`).

### FR-09 PH / Strong Point
- **Titik strong point** dapat dikelola pada level **Polda, Polres, atau Satker** (admin sesuai
  cakupan); satker yang belum punya titik sendiri otomatis memakai titik induk, sedangkan satker
  yang sudah punya titik sendiri memakai titik itu bersama titik induk. Setiap titik memiliki
  nama, alamat, koordinat, radius (default 20 m), dan status aktif.
- **Pola mingguan tidak dipakai lagi.** Jadwal disusun langsung per bulan di tab **Jadwal**
  (tanggal/rentang, sesi, jam, regu, anggota). Titik strong point diambil dari penempatan
  anggota; bila anggota memiliki beberapa titik, form jadwal menampilkan pilihan titik per
  anggota dan mengirim `strong_point_id`. Server membuat satu jadwal per titik. Filter jadwal
  memakai **bulan berjalan** dengan rentang tanggal 1–akhir bulan; admin dapat memilih bulan lain
  untuk menyusun lebih awal. Kandidat anggota pada form jadwal memakai daftar penempatan satker
  yang sama: **personel aktif tepat satker itu** (tanpa satker turunan dan tanpa batas 200), agar
  konsisten dengan validasi server.
- **Penempatan anggota boleh beberapa titik**: `penempatan_ph(personel_id, strong_point_id)`
  unik pada pasangan tersebut. Admin memilih **satker → titik → checkbox anggota** (tanpa pilihan
  level, termasuk unit Polda/Polres); perubahan penempatan seorang anggota memakai
  `PUT /ph/penempatan/{personel_id}` yang mengganti seluruh titiknya, dan penambahan massal
  memakai `POST /ph/penempatan`. Hanya akun personel aktif yang dapat ditempatkan dan titik harus
  milik induk Polda/Polres satker. Penempatan dapat dilepas lewat
  **`DELETE /ph/penempatan/{personel_id}`** (semua titik) atau
  **`DELETE /ph/penempatan/{personel_id}/{strong_point_id}`** (satu titik).
- **Penyusunan jadwal per anggota**: tab **Penempatan Anggota** menyediakan tombol **Jadwal**
  per baris (tombol **nonaktif dengan tooltip** bila anggota belum ditempatkan). Dialog menampilkan
  grid tanggal satu bulan dengan checkbox **Pagi/Sore** dan jam default yang dapat diubah
  (Pagi `07:00–09:00`, Sore `16:00–18:00`); **titik strong point tidak dipilih** di dialog ini.
  Maksimal satu Pagi + satu Sore per anggota per tanggal. Anggota bergabung ke jadwal yang sudah
  ada pada tanggal + sesi + jam yang sama; bila belum ada, dibuat baris baru bertanda
  `sesuai_penempatan`. Jadwal yang sudah memiliki absensi **dikunci**; keanggotaan lain dapat
  dilepas/diubah. Baris jadwal tanpa anggota dan tanpa absensi dihapus. Jadwal hasil dialog ini
  juga tampil di tab **Jadwal** dan memakai label **“Sesuai penempatan”** sampai check-in.
  Endpoint: `GET/PUT /ph/jadwal/personel/{personel_id}`.
- **Check-in “sesuai penempatan”**: untuk jadwal bertanda `sesuai_penempatan`, check-in/check-out
  divalidasi terhadap **seluruh titik penempatan aktif anggota**, bukan titik yang tercatat pada
  jadwal. Server memilih **titik terdekat** yang berada dalam radius dan menyimpannya sebagai
  `absensi_ph.strong_point_id`; rekap dan riwayat menampilkan titik aktual tersebut. Bila anggota
  belum ditempatkan pada titik mana pun, penyimpanan jadwal dan check-in ditolak (422).
- **Salin & fallback bulanan**: `POST /ph/jadwal/salin` menyalin jadwal bulan sebelumnya ke bulan
  tujuan dengan memetakan hari + urutan minggu. Jika admin lupa menyusun jadwal bulan berjalan,
  sistem otomatis memakai jadwal bulan terakhir yang tersedia dan menandainya
  `disalin_dari_bulan`; bulan yang belum berjalan tidak di-fallback. `GET /ph/jadwal/status`
  memberi peringatan agar jadwal bulan depan disusun sebelum tanggal 1.
- **Satu jadwal = satu sesi.** Kolom `strong_point_id` pada jadwal tetap ada untuk jadwal manual,
  tetapi check-in tidak lagi terikat ke titik itu. Check-in dibuka `jam_mulai −
  menit_buka_strong_point` (default 30 menit; diatur superuser lewat dashboard, terpisah dari
  jam buka absensi kantor) dan ditolak setelah `jam_selesai`; check-out sesi dapat dilakukan
  sampai pukul **23:59** hari yang sama.
- **Absensi harian satu pintu**: status Dinas Kantor, Dinas Luar, PH/Strong Point, Piket/Shift,
  Operasi/Pam, Cuti, Izin, dan Sakit. Server menentukan check-in/check-out otomatis dari catatan
  terbuka (scan kedua = check-out tanpa memilih status). Piket/Operasi tanpa jadwal memakai
  toleransi check-out 24 jam + 1 jam; lewat itu siklus lama ditutup tanpa check-out dan scan baru
  menjadi check-in. Dinas Kantor dibuka `menit_buka_absensi` (default 30 menit) sebelum jam masuk
  dan ditolak setelah jam pulang;
  Piket wajib radius kantor, Operasi/Pam boleh di luar radius dengan lokasi tetap dicatat.
- **Strong point menggantikan absensi kantor**: bila hari itu ada jadwal strong point, Dinas Kantor
  tidak dapat dipilih. Kehadiran strong point dicerminkan ke absensi harian (`ph`) sehingga
  dihitung hadir, telat, dan pulang cepat pada rekap kehadiran. Jika sesi sore sudah dibuka saat
  sesi pagi belum check-out, check-in sore diprioritaskan dan sesi pagi ditandai tidak check-out.
- **Lanjutan setelah check-out Strong Point pagi:** setelah check-out strong point pagi,
  personel memilih **Selesai**, **Lanjut Dinas Kantor**, atau **Lanjut Dinas Luar**. Lanjut Dinas
  Kantor tidak memerlukan check-in kantor lagi (cukup check-out kantor di akhir hari untuk jam
  pulang); Lanjut Dinas Luar menjadikan check-out strong point sebagai awal Dinas Luar (cukup
  check-out di akhir tugas); Selesai menutup hari sebagai PH. Pilihan hanya ada pada check-out
  sesi pagi dan berlaku sampai sebelum sesi sore (check-in sesi sore menutup lanjutan otomatis).
  Laporan menampilkan **PH → DK** / **PH → DL** dan hari tetap dihitung satu kehadiran.
- **Selfie Strong Point dengan active liveness (web personel, Android, iOS):** check-in dan
  check-out strong point mewajibkan selfie kamera depan dengan tantangan `kedip_tengok`
  (kedip, tengok kiri, tengok kanan) sebelum tombol kirim aktif. Android memakai
  `KameraSelfieScreen` + `Selfie.proses`, iOS memakai `SelfieCameraView` + `HasilLiveness`,
  dan web personel memakai `KameraLiveness`. Fallback unggah foto dari perangkat (khusus web
  personel) ditandai `liveness_passed=false` (`liveness_challenge=unggah_file`,
  `liveness_skor=0`) sehingga server menandai absensi PH `perlu_verifikasi`. Server memvalidasi
  `liveness_challenge` ≤ 40 karakter dan `liveness_skor` 0..1 (422 bila di luar rentang),
  menyimpan metadata di `absensi_ph` (migrasi `0038`) dan cermin `absensi`, serta
  mempertahankan kompatibilitas klien lama/antrean offline tanpa metadata
  (`liveness_passed=null`). Mode ketat diatur `APP__STRONG_POINT_REQUIRE_LIVENESS=true` (wajib
  `foto_base64` + `liveness_passed=true` + `liveness_challenge`; default `false`).
- **Audit kanal absensi:** setiap absensi harian dan absensi strong point mencatat kanal klien
  dari sesi login (`web`, `android`, `personel_web`, `ios`) pada kolom `kanal` (disimpan di
  `refresh_token`, dibawa JWT, dan ditulis ke `absensi`/`absensi_ph`; migrasi `0036`). Kanal
  dipertahankan saat refresh token. Dashboard menampilkan badge kanal di Rekap Harian (modal
  detail), Detail per Orang, Riwayat Absensi, serta rekap/detail Strong Point; data lama tanpa
  kanal tidak menampilkan badge.
- **Android hanya memiliki tab Beranda dan Absensi** dengan urutan wizard status → GPS → foto →
  kirim. Tab Strong dihapus; sesi strong point ditampilkan di Beranda dan diproses lewat Absensi.
- **Pemantauan radius realtime saat strong point**: setelah check-in, Android menjalankan
  foreground service bertipe `location` (`PelacakStrongPointService`). Titik pantau memakai
  **titik penempatan terdekat dengan posisi check-in** (berlaku untuk semua jadwal). Lokasi
  diperiksa tiap
  ±30 detik; bila personel keluar radius (toleransi akurasi maks. 25 m), muncul notifikasi lokal
  **“Anda keluar dari area strong point”** yang diulang maksimal tiap 5 menit sampai kembali.
  Titik lokasi dikirim ke `POST /lokasi` tiap ±25 detik; server menerimanya lebih sering selama
  sesi terbuka (dedupe 20 detik, bukan 5 menit), mengembalikan jarak/status radius, dan halaman
  **Tracking** dashboard menampilkan filter **Hanya strong point aktif**, kolom strong point,
  jarak, serta status di dalam/luar radius (marker merah). Service berhenti saat check-out atau
  30 menit setelah jam selesai sesi.
- **Pesan Android setelah strong point**: check-in menampilkan **“Selamat bertugas”**; check-out
  menampilkan **“Terima kasih telah melaksanakan tugas hari ini.”**
- Personel hanya dapat check-in/check-out pada jadwal miliknya dan pada tanggal jadwal.
- Check-in **dan check-out wajib menyertakan koordinat**; server memvalidasi radius terhadap
  salah satu titik penempatan anggota (atau titik dinas untuk status kantor).
- Server mencatat `menit_telat` (check-in setelah jam mulai) dan `menit_pulang_cepat`
  (check-out sebelum jam selesai); rekap menjumlahkan keduanya per personel.
- Absensi PH memiliki `client_uuid` untuk idempotensi dan dapat diverifikasi atasan/admin.
- Rekap PH memakai **rentang tanggal** (default awal bulan berjalan s.d. hari ini, maks. 31 hari)
  dengan sub-tab **Ringkasan** dan **Matriks Harian**. Ringkasan menampilkan jumlah jadwal,
  check-in, hanya check-in, tidak hadir beserta tanggal, menunggu verifikasi, total telat, dan
  total pulang cepat. Matriks Harian menampilkan satu baris per personel dan satu kolom per tanggal
  (awal s.d. akhir filter); setiap sel berisi sesi/jam/titik, status melakukan, telat, pulang cepat,
  hanya check-in (**TC**), dan tidak strong point (**TA**). Klik nama personel pada Ringkasan maupun
  Matriks Harian untuk membuka **detail per personel** (ringkasan angka + rincian jadwal per sesi,
  check-in/out, telat, pulang cepat, TC/TA) yang juga dapat diekspor ke **PDF**. Hanya personel
  yang memiliki jadwal pada rentang filter yang ditampilkan (pada PDF, tiap bagian minggu hanya
  memuat personel yang berjadwal di minggu tersebut). Matriks dapat diekspor ke **PDF**
  (A4 landscape, dibagi per minggu). Perhitungan dibatasi sampai hari ini.
- **Rekap Harian Strong Point** memakai filter **satu tanggal** + satker, dengan sub-tab
  **Ringkasan** dan **Peta**. Ringkasan berisi kartu Personel, Sesi Jadwal, Strong Point, Sesi
  Hadir, Sesi Belum (TA), Sesi TC, total telat, dan total pulang cepat; klik kartu membuka
  daftar personel. Di bawah kartu ditampilkan daftar **Personel Strong Point Hari Ini** (satu
  baris per personel per sesi) berisi sesi/jam, titik/regu, check-in/out, telat, pulang cepat,
  dan badge status **Lengkap/TC/TA**; klik nama personel membuka detail rekap per personel.
  Nilai telat dan pulang cepat di atas 60 menit ditampilkan sebagai jam:menit (mis. 90 →
  **1:30**) pada kartu, daftar personel, tabel detail, dan modal.
  Peta menampilkan titik strong point + radius dan marker check-in (hijau lengkap, kuning TC),
  dengan basemap Jalan/Satelit dan legenda.
- Jadwal dan rekap dapat diekspor **PDF** (A4 landscape); PDF jadwal berupa tabel
  Tanggal/Sesi/Jam/Titik/Regu/Anggota.
- **Hari libur nasional tidak mengubah jadwal strong point**; jadwal mengikuti tanggal yang
  ditetapkan admin satker.
- Strong point dan absensi kantor tetap terpisah namun terkait penilaian: hari ber-jadwal strong
  point tetap wajib absensi kantor; telat kantor diabaikan bila check-in strong point, pulang
  cepat tetap dihitung.
- Di aplikasi Android & web personel, halaman **Strong** menampilkan sesi hari ini dengan status
  per sesi dan tombol check-in/check-out kondisional; antrean offline tersedia. Dokumentasi foto
  diminta saat check-in (dapat dilewati bila kamera tidak tersedia).
- Absensi PH memakai kebijakan lokasi tiruan yang sama dengan absensi harian: `flag` menandai
  `perlu_verifikasi`, `reject` menolak HTTP 422.

### FR-10 Pengingat jadwal (tanpa FCM)
- Aplikasi Android menjadwalkan notifikasi lokal melalui WorkManager: H-1 pukul 19:00 dan
  60 menit sebelum jam mulai jadwal.
- Notifikasi dijadwalkan ulang setiap kali daftar jadwal PH dimuat dari server.
- Izin `POST_NOTIFICATIONS` diminta pada Android 13+; tanpa izin, jadwal tetap tampil di aplikasi.
- Tidak diperlukan layanan push eksternal maupun koneksi permanen.

### FR-11 Pengelolaan akun admin
- Akun admin memakai username unik (3–32 karakter) dan tidak memiliki NRP.
- Halaman **Akun Admin** terpisah dari **Data Personel**.
- Admin global dapat mengelola seluruh akun admin.
- Admin Polda hanya dapat membuat/mengelola `admin_satker_polda` dalam cakupannya.
- Admin Polres dapat membuka halaman **Akun Admin** dan hanya dapat membuat/mengelola
  `admin_satker_polres` untuk satker di bawah polresnya; pilihan peran dan cakupan di UI
  dibatasi otomatis.
- Admin Polres hanya dapat membuat/mengelola `admin_satker_polres` dalam cakupannya.
- Admin Satker tidak memiliki akses ke halaman Akun Admin.
- Admin global terakhir tidak dapat dinonaktifkan atau diturunkan perannya.

### FR-13 Periode otomatis
- Saat dashboard/penilaian/laporan dibuka dan belum ada periode yang memuat tanggal hari ini,
  sistem otomatis membuat periode bulan berjalan dengan bobot default 20/20/30/30.
- Admin dapat membuat periode tambahan (mis. bulan depan) dan mengubah bobot selama periode
  belum ditutup.
- Penutupan periode tetap **manual** oleh admin global setelah data bulan tersebut lengkap.
- Admin global dapat **membuka kembali** periode yang sudah ditutup bila ada data yang belum
  dinilai; alasan pembukaan disimpan untuk audit.
- Periode yang sudah ditutup tetap tersimpan sebagai histori dan dipakai untuk tren.

### FR-14 Kesiapan satker sebelum penutupan
- Setiap satker (level `satker`) dapat ditandai **siap ditutup** pada periode berjalan.
- Admin satker hanya dapat menandai satkernya; admin Polda/Polres dapat menandai satker
  dalam cakupannya; admin global melihat seluruh satker.
- Halaman **Kesiapan Periode** menampilkan jumlah personel, jumlah yang sudah dinilai,
  jumlah yang belum dinilai, status siap, penanda, waktu, dan catatan.
- Tanda siap hanya dapat diubah saat periode `open`; saat periode ditutup tombol dikunci.
- Saat periode dibuka kembali, seluruh tanda siap direset karena data dapat berubah.
- Admin global tetap dapat menutup periode walau masih ada satker belum siap, tetapi
  dashboard memberi peringatan jumlah satker yang belum siap.

### FR-15 Kalender hari libur
- Admin global mengelola libur nasional dan cuti bersama yang berlaku untuk semua satker.
- Admin dengan cakupan satker dapat mengelola libur khusus satkernya.
- Setiap entri memiliki tanggal, nama, jenis, cakupan, dan status aktif.
- Tanggal libur aktif otomatis dikeluarkan dari penyebut skor absensi harian, tanpa perlu
  setiap personel membuat absensi berstatus `libur_nasional`.
- Absensi pada hari libur tetap boleh dicatat (mis. piket), tetapi tidak menambah/mengurangi
  skor indikator absensi.
- Kalender dapat dilihat semua pengguna; perubahan hanya oleh admin sesuai cakupan.

### FR-12 Jam kerja, zona waktu, dan Sabtu setengah hari
- Zona waktu satker dipilih dari `Asia/Jakarta`, `Asia/Makassar`, atau `Asia/Jayapura`.
- Jam masuk dan jam pulang berlaku untuk hari kerja biasa.
- Bila Sabtu termasuk hari kerja, admin dapat mengisi `jam_pulang_sabtu` (mis. 10:00 atau 12:00)
  untuk Sabtu setengah hari. Bila kosong, Sabtu memakai jam pulang biasa.
- Nilai jam pulang Sabtu harus setelah jam masuk dan sebelum jam pulang biasa.

### FR-16 Data personel
- Admin mengisi NRP, nama, pangkat, jabatan, satker, atasan langsung, telepon, dan kata sandi awal.
- Pangkat, satker, dan atasan langsung dipilih lewat **combobox ber-pencarian** (ketik untuk
  menyaring tanpa scroll); pangkat memuat 22 tingkat Polri, 17 pangkat ASN/PNS, atau 4 golongan
  PPPK (III, V, VII, IX).
- Unit dan email tidak lagi diminta pada form personel; data lama tetap ditampilkan bila ada.
- Atasan langsung wajib berada pada satker yang sama, berstatus aktif, dan memiliki peran
  **Atasan** atau **Pimpinan** agar dapat menyetujui rencana serta memverifikasi hasil/output.
  Pilihan pada form memuat **seluruh personel tepat satker itu** (tanpa batas 200) lalu disaring
  berdasarkan peran. Validasi peran berlaku saat atasan ditetapkan atau diubah; data lama yang
  atasan-nya belum berperan tetap dapat disunting tanpa mengganti atasan.
- Admin dapat menghapus personel dari daftar dengan dialog konfirmasi. Penghapusan bersifat
  **soft delete**: personel tidak dapat login lagi dan hilang dari daftar, tetapi riwayat absensi
  tetap tersimpan; sesi refresh dicabut dan bawahannya dilepas dari atasan tersebut. NRP/username
  dapat dipakai ulang setelah data dihapus.
- Pilihan satker mengikuti cakupan admin: satker sendiri, satker anak langsung, atau node
  polres/polda dalam cakupannya bila tidak ada satker anak (mis. Polres Dodik → node Polres
  Dodik). Backend menolak satker di luar cakupan admin.
- Filter satker pada daftar personel bersifat hierarkis: memilih satker induk (mis. Polres)
  ikut menampilkan personel di seluruh satker turunannya, dibatasi cakupan admin.
- Semua filter `satker_id` pada API daftar/rekap/ekspor (absensi, dashboard, strong point,
  rencana/hasil/output, penilaian, laporan, titik dinas, tracking, personel) juga hierarkis
  dan tetap dibatasi cakupan akses aktor: memilih **Polres** mencakup Polres beserta satker di
  bawahnya, sedangkan memilih **Polda** hanya mencakup Polda itu sendiri dan satker yang
  berinduk langsung padanya (Polres dan satker di bawah Polres tidak ikut). Pengecualian:
  `GET /personel?...&tepat_satker=true` tetap tepat satu satker untuk form atasan.
- Dashboard menampilkan satu filter wilayah **Polda / Polres** sebelum filter satker, khusus
  role `admin_sistem` dan `admin_polda`; opsinya memuat semua Polda dan semua Polres dalam
  cakupan yang dikelompokkan per level. Memilih **Polda** membatasi opsi filter satker hanya
  ke satker yang berinduk langsung pada Polda tersebut (tanpa Polres dan satker di bawah
  Polres); memilih **Polres** membatasi opsi filter satker ke satker di bawah Polres
  tersebut. Tabel, peta, serta data rekap/dashboard ikut tersaring sesuai cakupan wilayah
  terpilih; `Semua Satker` pada filter satker mengikuti wilayah terpilih.
- Peran admin tidak dapat diberikan lewat halaman Data Personel; gunakan halaman Akun Admin.
- Daftar personel memiliki filter **pangkat** dan pilihan urutan **pangkat tertinggi–terendah**
  (default) atau **nama A–Z**. Tersedia juga urutan **foto** yang menaruh personel sudah
  mengunggah foto wajah lebih dulu, lalu yang belum, serta urutan **Siap face verifikasi
  lebih dulu** (`urut=siap_verifikasi`) yang menaruh personel dengan embedding wajah `siap`
  untuk model aktif di atas. Kolom Foto Wajah menampilkan status `face_status` per personel
  beserta alasannya bila ditolak. Filter dan urutan diproses server agar pagination konsisten;
  parameter API: `pangkat` dan `urut=pangkat_desc|nama|foto|siap_verifikasi`.

### FR-17 Titik dinas berbasis peta
- Admin dan atasan mengelola titik dinas per satker (nama, jenis kantor/luar, koordinat, radius).
- Form tambah/edit menampilkan peta yang **lebih tinggi** dengan dua mode: **Peta** (OpenStreetMap)
  dan **Satelit** (ArcGIS World Imagery).
- Pencarian alamat memakai **Nominatim** tanpa tombol Cari: debounce 700 ms, minimal 3 karakter,
  cache hasil, dan maksimal 1 permintaan/detik; memilih hasil menggeser peta dan mengisi koordinat.
- Koordinat dapat diketik manual atau dipilih dengan klik peta dan digeser melalui penanda.
- Lingkaran radius tampil di peta dan ikut berubah saat radius diubah; nilai valid 10–5000 meter.
- Modal titik dinas diperlebar agar peta dan hasil pencarian nyaman dipakai.
- Saat edit, satker tidak dipindah; nama, jenis, koordinat, radius, dan status aktif dapat diubah.

### FR-17A Ikon satker pada peta
- Admin dapat mengunggah **ikon satker** (JPG/PNG, maks. 5 MB) pada halaman **Satker & Jam Kerja**
  dan menghapusnya kembali. Ikon disimpan di penyimpanan unggahan dan disajikan melalui
  `GET /satker/{id}/foto` dengan cek cakupan satker.
- Unggah/hapus ikon hanya untuk admin yang berhak mengelola satker tersebut; perubahan tercatat
  di audit log.
- Ikon dipakai sebagai marker pada seluruh peta dashboard (absensi, strong point, rekap harian
  absensi, dan rekap harian strong point), dengan cincin warna status/TC. Satker tanpa ikon
  memakai marker bawaan.
- Setelah ikon diganti, URL ikon memakai versi baru agar cache browser tidak menampilkan ikon lama.

### FR-18 Jam server palsu (development)
- Backend dapat memakai jam palsu untuk pengujian (mis. `cargo run --bin fake -- 20-11-2026 07:45`).
- Jam palsu memengaruhi tanggal/jam absensi, endpoint `/absensi/hari-ini`, dan validasi tanggal.
- Fitur hanya aktif bila `APP__ALLOW_FAKE_TIME=true`; produksi wajib memakai jam sistem.
- Perintah `fake status` dan `fake reset` tersedia; tidak ada perubahan permanen pada data selain absensi uji.

### FR-19 Wizard izin Android
- Wizard tampil sekali sebelum login setelah aplikasi dipasang/di-reset.
- Menjelaskan izin lokasi (validasi radius), izin lokasi latar belakang untuk tracking
  maksimal sekali per jam, kamera (selfie wajib untuk status presensi dengan tantangan
  liveness kedip + tengok, diperiksa di perangkat), notifikasi (pengingat PH), serta
  WorkManager/penyimpanan (antrean offline, cache privat).
- Setiap izin dapat diberikan, ditolak, atau dilewati; status dapat diubah lewat Pengaturan Android.

### FR-20 Aplikasi web personel & atasan
- Aplikasi terpisah di folder `personel/` memakai Svelte 5, SvelteKit 3 SPA, Tailwind 4, dan Bun.
  Login memakai NRP + password dengan tombol tampil/sembunyikan password.
- Kanal login server `personel_web` hanya menerima akun personel (termasuk atasan/pimpinan);
  akun admin ditolak. Access token berada di memori dan refresh memakai cookie httpOnly.
- Bila `APP__WEB_PERSONEL_ALLOWLIST_ENABLED=true`, hanya personel aktif yang terdaftar di
  allowlist superuser (`akses_web_personel`) yang dapat login/refresh di web personel; penolakan
  berupa HTTP 403 dengan pesan yang ditampilkan di halaman login. Android dan iOS tetap dapat
  dipakai semua personel aktif.
- Navigasi bawah **3 tab**: Beranda, Absensi, Strong. Desain mobile-first dan responsif,
  berbeda dari dashboard (tanpa sidebar desktop). Halaman Rencana/Hasil/Output/Persetujuan masih
  ada di disk tetapi tidak dijangkau navigasi.
- Wizard izin browser menjelaskan lokasi, kamera, notifikasi, dan antrean offline sekali
  setelah login pertama.
- Absensi memakai GPS perangkat, peta OpenStreetMap, validasi radius ke titik dinas terdekat,
  8 status kehadiran, selfie wajib untuk status presensi dengan active liveness kedip + tengok
  (MediaPipe Tasks Vision di browser, fallback unggah foto ditandai perlu verifikasi), serta
  antrean offline di penyimpanan browser.
- Strong Point menampilkan daftar sesi hari ini (pagi/sore) dan tombol per jadwal, riwayat 30 hari
  dengan telat/pulang cepat, peta lokasi tanpa titik dinas, koordinat, akurasi, reverse-geocode
  `geocode.vinrul.my.id`, dokumentasi hanya saat check-in, dan antrean offline.
- Profil menyediakan foto wajah (foto pertama dipakai sebagai avatar/foto profil), edit
  nama/pangkat/jabatan/telepon/email, ganti password dengan tombol mata, dan logout. Kartu nilai
  kinerja di Beranda dihapus.
- Atasan masih dapat memakai halaman persetujuan/verifikasi yang lama bila dibuka langsung, tetapi
  fitur tersebut tidak lagi menjadi fokus aplikasi.
- Keterbatasan dibanding Android: tidak ada pengingat notifikasi latar (WorkManager) dan alamat
  server mengikuti origin aplikasi, bukan dapat diubah pengguna.

### FR-21 Rekap kehadiran matriks per tanggal
- Tab **Rekap Kehadiran** menampilkan matriks: satu baris per personel dan satu kolom per tanggal.
- Rentang tanggal maksimal **31 hari**; rentang lebih panjang ditolak di klien dan server.
- Setiap sel memuat status, jam check-in/check-out, menit telat, dan menit pulang cepat.
- Filter **satker** dan **personel** memakai **combobox ber-pencarian** (ketik nama/NRP tanpa
  scroll), baik di Rekap Kehadiran, Rekap Harian, Verifikasi, maupun Detail per Orang.
- Daftar personel pada filter **tidak dimuat sekaligus** ke browser: pilihan diambil dari
  `GET /api/v1/personel?q=&satker_id=&page=&per_page=` (pencarian nama/NRP di server, cakupan
  mengikuti `scope_filter` yang sama dengan matriks) saat panel dibuka atau kata kunci berubah,
  sehingga seluruh personel pada cakupan ribuan orang tetap dapat dipilih — bukan hanya 200
  personel pertama yang dulu dimuat lewat `/personel?per_page=200`. Saat **belum ada filter
  satker/polda/polres**, daftar dimuat bertahap 100 per halaman dan halaman berikutnya
  (`page=2, 3, …`) diambil otomatis ketika daftar digulir sampai bawah lalu ditambahkan ke
  combobox. Saat filter satker/polda/polres sudah dipilih, daftar dimuat sekali (maks. 200)
  tanpa muat bertahap; pencarian nama/NRP tetap diteruskan ke server.
- Rekap Kehadiran menambahkan filter **pangkat** (berlaku untuk mode Matriks Harian dan
  Ringkasan) serta pagination yang mengikuti hasil filter.
- Matriks Harian diambil **per halaman personel dari server** (`page`, `per_page` maks. 100,
  default dashboard 25) dan filter `pangkat` diterapkan di server; respons memuat `meta`
  (`page`, `per_page`, `total`, `total_pages`). Tanpa parameter paginasi endpoint tetap
  mengembalikan seluruh personel untuk kompatibilitas ekspor/klien lama. Hanya personel pada
  halaman aktif yang dirender di DOM sehingga rentang 31 hari untuk ribuan personel tetap
  ringan dan tidak menghabiskan memori browser.
- Badge status dan penanda ketidaklengkapan ditampilkan terpisah, misalnya **DK TC** atau
  **PH TC**. **TC** hanya muncul setelah tanggal berganti (check-out masih dapat dilakukan
  sampai 23.59); shift Piket/Operasi memakai toleransi 25 jam. Pada hari berjalan, check-in
  tanpa check-out cukup menampilkan status dan jam check-in.
- Sel hari kerja efektif tanpa catatan absensi ditandai **TA** (tidak absen), termasuk hari
  ini sebelum check-in. Hari libur, akhir pekan di luar hari kerja, dan tanggal mendatang
  tidak ditandai TA.
- Sesi strong point **pagi dan sore** ditampilkan terpisah beserta jam jadwal dan realisasi
  check-in/check-out. Bila ada jadwal strong point tetapi tidak ada check-in/check-out,
  sel menampilkan badge **PH** + **TA**. Bila status absensi Izin/Sakit/Dinas Luar/Cuti,
  badge status tetap tampil bersama penanda **Jadwal PH**.
- Sel yang memiliki absensi dapat diklik untuk membuka modal detail berisi status, jam,
  telat/pulang cepat, foto (jika ada), alamat hasil reverse geocode, dan peta lokasi.
- Hari strong point memakai jam dan koordinat PH.
- Tersedia **Export PDF Ringkasan** (agregat per personel) dan **Export PDF Matriks Harian**
  (maks. 31 hari, dibagi per minggu agar terbaca).

### FR-22 Jam server realtime
- Endpoint publik `GET /api/v1/waktu` mengembalikan `epoch_ms`, tanggal/jam WITA, zona, dan status
  jam palsu; endpoint ini tidak mengakses database.
- Dashboard, web personel, dan Android menampilkan jam server WITA dengan detik dan berdetak lokal.
- Klien menghitung offset dari satu permintaan, lalu resync setiap 5 menit (15 detik saat jam palsu)
  serta saat tab/aplikasi kembali aktif. Tidak memakai WebSocket/SSE maupun polling per detik.

### FR-23 Rekap harian ringkas
- Tab **Rekap Harian** menampilkan ringkasan satu tanggal dengan filter **tanggal** (default hari
  ini, tombol **Hari Ini**) dan **satker** berbentuk **combobox ber-pencarian**.
- Kartu ringkasan: **Tidak Absen**, **Jadwal PH** (dengan rincian **Sudah PH** dan **Belum PH**),
  Dinas Kantor, Dinas Luar, Piket/Shift, Operasi/Pam, Cuti, Izin, dan Sakit.
- Jumlah pada kartu dihitung dari data matriks satu hari; kartu Jadwal PH menampilkan total
  personel yang punya jadwal sekaligus berapa yang sudah dan belum check-in PH.
- Klik kartu membuka modal berisi daftar personel pada kategori tersebut, lengkap dengan status,
  jam, sesi strong point, penanda TA/TC, dan tombol **Detail** ke modal absensi penuh.
- Di bawah kartu ditampilkan tabel **Daftar Personel** untuk tanggal terpilih: nama/pangkat/NRP,
  satker/unit, status, jam masuk/pulang, menit telat, serta penanda PH/TC/LD/Luar/Mock/Offline.
- Rekap Harian memiliki sub-tab **Ringkasan** dan **Peta**. Peta menampilkan marker lokasi
  **check-in** setiap personel dengan warna sesuai status, titik dinas beserta radius, dan strong
  point beserta radius. Basemap dapat diganti **Jalan/Satelit**, dengan legenda warna dan popup
  detail (nama, NRP, satker, status, jam check-in, sesi strong point). Titik yang ditampilkan
  hanya yang aktif dan sesuai filter satker.

### FR-24 Tracking lokasi berkala
- Aplikasi Android mengirim titik lokasi terakhir **maksimal sekali per jam** setelah personel
  **check-in**, dan **berhenti pukul 17.00 WITA** atau setelah check-out (WorkManager + izin
  lokasi latar belakang).
- Setiap titik menyimpan koordinat, akurasi, waktu ambil lokasi, dan penanda lokasi tiruan.
- Server menyimpan riwayat di `lokasi_personel` dan menyajikan **lokasi terakhir** per personel;
  permintaan kedua dalam 5 menit terakhir diabaikan. Server menolak (422) bila belum check-in
  atau sudah pukul 17.00 WITA, sehingga aturan tidak hanya bergantung pada klien.
- Dashboard memiliki halaman **Tracking Personel** berisi peta OpenStreetMap, penanda lokasi
  terakhir, waktu, akurasi, status keterbaruan, filter satker, dan auto-refresh 60 detik.
- Akses data tracking mengikuti cakupan satker: atasan/pimpinan/admin. Akun personel hanya
  dapat mengirim, tidak dapat melihat anggota lain.
- Detail teknis, batasan, dan kewajiban Play Store: `docs/tracking.md`.

### FR-25 Operasi
- Sidebar dashboard memiliki grup **Operasi** dengan submenu **Daftar Operasi**, **Titik Operasi**,
  **Rekap Harian Operasi**, dan **Rekap Operasi**.
- **Daftar Operasi** (`/operasi/daftar`) mengelola operasi dengan isian **nama operasi**,
  **tanggal mulai**, dan **tanggal selesai**; tanggal selesai tidak boleh sebelum tanggal mulai.
  Baris menampilkan rentang tanggal, jumlah titik, status (Berlangsung/Akan datang/Selesai),
  tombol **Titik** menuju titik operasi terpilih, **Edit**, dan **Hapus**. Menghapus operasi
  melakukan soft delete beserta seluruh titiknya.
- **Titik Operasi** (`/operasi/titik`) mengelola titik milik satu operasi: pilih operasi lewat
  combobox, lalu CRUD titik dengan nama, alamat (opsional), koordinat (peta atau isian manual),
  radius 10–5000 m (default 20 m), dan status aktif. Kode titik ditampilkan berformat
  `SB-OP-xxxx-xxxx-xxxx`.
- Pengelolaan operasi dan titik operasi hanya untuk **superuser, admin Polda, dan admin Polres**.
- **Rekap Harian Operasi** (`/operasi/rekap-harian`) memilih operasi dan satu tanggal (default
  hari ini WITA, diklem ke rentang operasi). **Rekap Operasi** (`/operasi/rekap`) memakai rentang
  `dari`–`sampai` (default rentang operasi; data diiris dengan rentang operasi). Keduanya dapat
  diakses atasan, pimpinan, dan admin.
- Rekap memuat absensi **masuk** berstatus **Operasi** beserta pasangan **pulang** pada grup
  absensi yang sama: personel, satker/unit, tanggal, jam check-in, jam check-out (penanda `+1
  hari` bila lintas hari), durasi, **titik operasi aktif terdekat**, koordinat absen, jarak ke
  titik, radius titik, serta status **Dalam Radius** / **Di Luar Radius** (`jarak <= radius`).
  Ringkasan menampilkan jumlah sesi, personel, dalam radius, di luar radius, tanpa titik, dan
  belum check-out. Tanggal di luar rentang operasi ditolak sebagai data kosong dengan penanda
  `di_luar_rentang`.
- Kedua rekap menyediakan **Export PDF** (A4 landscape, kop Polda Bali) berisi kolom nomor,
  tanggal, personel, satker/unit, check-in, check-out, durasi, titik operasi terdekat, jarak, dan
  status radius.

- Kedua rekap menyediakan **Export PDF** (A4 landscape, kop Polda Bali) berisi kolom nomor,
  tanggal, personel, satker/unit, check-in, check-out, durasi, titik operasi terdekat, jarak, dan
  status radius.

### FR-26 Pengingat push (Firebase Cloud Messaging)
- Android, iOS, dan web personel mendaftarkan token perangkat lewat `POST /api/v1/push/token`
  (`platform`: `android`/`ios`/`web`, `device_id` opsional) setelah login; token dinonaktifkan
  lewat `DELETE /api/v1/push/token` saat logout atau ganti password. Token yang ditolak FCM
  (`UNREGISTERED`/tidak valid) otomatis ditandai nonaktif tanpa menghapus baris.
- Backend memakai **FCM HTTP v1** dengan service account (tanpa Cloud Functions/Blaze).
  Penjadwal latar belakang (`APP__PUSH_INTERVAL_DETIK`, default 300 detik) mengirim pengingat:
  1. **Jadwal strong point**: H-1 pukul 19:00 WITA, pukul 07:00 untuk jadwal sepanjang hari,
     dan 60 menit sebelum jam mulai.
  2. **Belum check-in**: pada `jam_masuk` satker untuk hari kerja aktif, melewati hari libur
     (nasional/khusus satker) serta personel yang sudah memiliki absensi atau absensi strong
     point hari itu.
  3. **Belum check-out**: pukul 17:00 WITA atau 1 jam setelah `jam_pulang` satker (Sabtu
     memakai `jam_pulang_sabtu` bila ada), hanya untuk check-in terbuka berstatus Dinas
     Kantor/Dinas Luar/Operasi.
  4. **Piket 8/12/24 jam**: saat durasi piket selesai dihitung dari waktu check-in (batas
     check-out tetap 1 jam setelahnya). Piket bebas tidak diingatkan check-out.
- Pengingat idempoten: setiap pengiriman dikunci unik di `push_terkirim`
  (`personel_id`, `jenis`, `acuan`) sehingga penjadwal dapat berjalan berulang atau beberapa
  instance tanpa notifikasi ganda. Pesan juga dicatat ke tabel `notifikasi` aplikasi.
- Konfigurasi lingkungan: `APP__PUSH_ENABLED`, `APP__PUSH_DRY_RUN`,
  `APP__PUSH_INTERVAL_DETIK`, `APP__FCM_PROJECT_ID`, `APP__FCM_SERVICE_ACCOUNT_PATH`.
  Project Firebase produksi (`siap-bali-release`) dan staging (`siap-bali-staging`) terpisah
  sepenuhnya, termasuk token klien, service account, APNs key, dan VAPID key web.
- Pengingat lokal WorkManager jadwal strong point di Android dihapus agar tidak dobel dengan
  push; kanal notifikasi Android `pengingat`. Web personel memakai service worker
  `firebase-messaging-sw.js` dengan konfigurasi Firebase dipilih menurut hostname/lingkungan.
- Detail operasional dan pengujian: [`deploy-vps.md`](deploy-vps.md) dan [`HANDOFF.md`](HANDOFF.md).

### FR-27 Mutasi personel
- Menu **Master Data → Mutasi Personel** hanya untuk **superuser (`admin_sistem`)** dan **admin Polda**
  (`admin_polda`). Tidak ada alur pengajuan/persetujuan dan tidak ada lampiran SK; `nomor_sk` serta
  `tanggal_sk` opsional.
- Dua jenis mutasi: **Dalam Polda** (pindah `satker` tujuan, boleh Polres atau Satker) dan
  **Keluar Polda** (personel dinonaktifkan dan tidak dihitung lagi di Data Personel maupun seluruh
  dashboard/rekap).
- Satu batch/SK dapat berisi banyak personel (**multi-select**) dan **tujuan disimpan per baris**
  sehingga satu SK boleh berisi tujuan berbeda. Form menyediakan tombol **Set Jenis & Tujuan untuk
  Semua** (lalu tiap baris tetap dapat diubah) untuk menangani personel yang mutasinya berbeda
  satker/instansi.
- **Tanggal mutasi = tanggal diterapkan**. Tanggal hari ini (default) langsung diterapkan dalam
  satu transaksi; tanggal mendatang disimpan berstatus **terjadwal** lalu diterapkan otomatis oleh
  penjadwal latar belakang saat tanggal tiba. Tanggal sebelum hari ini ditolak. Mutasi berstatus
  terjadwal dapat dibatalkan.
- Efek **dalam Polda**: `satker_id`, unit, jabatan, dan atasan tujuan diperbarui; atasan lama di
  satker asal dilepas; bawahan di satker asal yang mengarah ke personel dilepas; penempatan PH,
  jadwal PH mulai tanggal mutasi, dan peran ber-scope satker asal dihapus; notifikasi dikirim.
- Efek **keluar Polda**: `is_active=false` (bukan hapus data), atasan/bawahan dilepas, seluruh
  refresh token dicabut, penempatan PH, jadwal PH mulai tanggal mutasi, dan semua peran dihapus;
  baris mutasi tampil di tab **Mutasi Keluar** di Master Data. Riwayat absensi, absensi PH, rencana,
  hasil, output, dan penilaian tidak diubah.
- Validasi saat penerapan mencakup personel aktif, belum punya mutasi terjadwal lain, satker tujuan
  aktif dan bukan satker asal, atasan tujuan berada di satker tujuan serta berperan atasan/pimpinan,
  dan `instansi_tujuan` wajib untuk mutasi keluar. Bila gagal saat penerapan terjadwal, seluruh
  batch di-rollback dan ditandai **gagal** beserta alasannya.
- Perpindahan satker tidak dapat dilakukan lewat `PATCH /personel/{id}`; perubahan satker wajib
  melalui menu Mutasi Personel.
- Endpoint: `GET|POST /api/v1/mutasi`, `GET /api/v1/mutasi/{id}`,
  `POST /api/v1/mutasi/{id}/batalkan`, `GET /api/v1/mutasi/keluar`, dan
  `GET /api/v1/mutasi/personel/{personel_id}`.

### FR-28 Pembaruan wajib aplikasi & pengelolaan versi minimum
- Kebijakan versi disimpan per **platform + kanal** di tabel `versi_aplikasi` (migrasi
  `0044`): `android/play`, `android/apk`, dan `ios/appstore`. Setiap baris menyimpan
  `min_version_code`/`min_version_name`, `latest_version_code`/`latest_version_name`,
  `store_url`, `apk_url`, `apk_sha256`, `apk_size_bytes`, `catatan_rilis`, `aktif`, serta
  `diubah_oleh`/`diubah_at`. Validasi: `min <= latest`, nama versi wajib, URL wajib `https://`,
  SHA-256 64 hex, kanal `apk` wajib `apk_url`.
- **Perbandingan memakai versionCode/build number** (integer). Android mengirim
  `X-App-Platform: android`, `X-App-Channel: play|apk`, `X-App-Version-Code`,
  `X-App-Version-Name`; iOS mengirim `X-App-Platform: ios`, `X-App-Channel: appstore`,
  `X-App-Version-Code` (`CFBundleVersion`), `X-App-Version-Name` (`CFBundleShortVersionString`).
  Login juga menerima field opsional `app_version_code`, `app_version_name`, `app_channel`.
  Identitas versi disimpan di klaim JWT (`app_platform/app_channel/app_version_code`) dan
  kolom `refresh_token.app_*` agar pengecekan tetap berjalan saat refresh token.
- **Saklar global** `APP__VERSION_GATE_ENABLED` (default `false`). Saat `false`, server tidak
  menolak versi lama dan endpoint publik melaporkan `penegakan_aktif=false`. Saat `true`,
  penolakan hanya berlaku untuk kanal yang barisnya `aktif=true`: login, refresh, absensi,
  absensi strong point, tracking, dan endpoint terautentikasi lain membalas HTTP **426**
  `error.code = app_update_required` berisi pesan, `platform`, `channel`, `min_version_code`,
  `min_version_name`, `store_url`, `apk_url`, `apk_sha256`. Header versi yang hilang pada sesi
  Android/iOS dianggap versi 0. Dashboard web dan web personel tidak terkena gerbang versi.
- **Endpoint publik** `GET /api/v1/aplikasi/versi?platform=&channel=` (tanpa login, tidak
  terkena gerbang) mengembalikan kebijakan + `penegakan_aktif` + `wajib_update` (false bila
  tanpa header versi atau penegakan nonaktif). Endpoint pengelolaan
  `GET /api/v1/pengaturan/versi-aplikasi`, `PUT /api/v1/pengaturan/versi-aplikasi/{platform}/{channel}`,
  dan `POST /api/v1/pengaturan/versi-aplikasi/upload-apk` khusus `admin_sistem`.
- **Unggah APK langsung dari dashboard** (kanal `android/apk`): endpoint multipart
  `POST /api/v1/pengaturan/versi-aplikasi/upload-apk` (field `file`/`apk`, maks. 128 MB)
  memeriksa format ZIP/APK, menyimpan berkas ke `<APP__UPLOAD_DIR>/apk/`, menghitung SHA-256
  dan ukuran, lalu mengembalikan `apk_url` publik `/api/v1/aplikasi/apk/{nama}`. Route
  `GET /api/v1/aplikasi/apk/{nama}` menyajikan berkas tanpa login (di-allowlist gerbang versi,
  `Content-Type: application/vnd.android.package-archive`). Dashboard mengisi `apk_url`,
  `apk_sha256`, dan `apk_size_bytes` otomatis saat unggah; `apk_url` manual tetap boleh berupa
  URL `https://`. Android me-resolve `apk_url` relatif terhadap origin server. Batas body:
  route unggah 129 MB, route API lain 64 MB, nginx VPS `client_max_body_size 130m`.
- **Android** mendeteksi kanal dari `installSourceInfo`/`installerPackageName`
  (`com.android.vending` → `play`, selain itu `apk`), menampilkan layar blocking 426 tanpa
  tombol lanjut, memakai Play In-App Updates/tautan Play Store untuk kanal `play`, dan untuk
  kanal `apk` mengunduh APK (opsional memverifikasi SHA-256) lalu membuka pemasang sistem via
  FileProvider (`REQUEST_INSTALL_PACKAGES`) dengan konfirmasi pengguna. Antrean offline
  dihentikan sementara (bukan dibuang) saat menerima 426 dan dikirim ulang setelah aplikasi
  diperbarui. **iOS** menampilkan layar blocking dengan tombol **Buka App Store**; pembaruan
  dipasang lewat App Store. Android memastikan `PembaruanAplikasi` hanya berjalan di kanal
  `play`.

### FR-09 Robot Absensi (aplikasi terpisah `robot/`)

- **Akses:** aplikasi web terpisah dengan login kanal `robot`; hanya akun ber-role
  `admin_sistem` (superuser, memakai akun yang sudah ada) yang boleh login dan memanggil
  `/api/v1/robot/*`.
- **Anggota robot:** superuser memilih personel dari tabel `personel` (tambah/hapus dari
  daftar; bukan menghapus data master). Setiap anggota memiliki pengaturan rentang jam masuk
  kantor, jam pulang kantor, **kanal absensi** (`android`/`ios`, default `android`), serta foto
  wajah referensi (multi-unggah, dipotong pas wajah di browser lalu dinormalkan server).
- **Dinas Kantor otomatis:** pada hari kerja satker yang bukan hari libur, robot membuat
  absensi masuk/pulang pada jam acak dalam rentang, memilih ulang bila menitnya sama dengan
  absensi sebelumnya, memilih lokasi acak di dalam radius titik dinas kantor satker (ulang
  bila sama dengan sebelumnya), memilih foto referensi acak (menghindari foto kemarin; bila
  hanya satu foto, server membuat variasi crop/kecerahan/kontras/warna) dan mengisi metadata
  liveness/face match acak yang lulus. Absensi dicatat dengan `kanal` sesuai pengaturan anggota
  (`android`/`ios`) sehingga laporan dashboard menampilkan kanal perangkat biasa tanpa badge
  robot.
- **Jadwal prioritas:** superuser dapat menyusun jadwal per tanggal untuk status **PH**
  (check-in 10–15 menit sebelum jam PH, check-out 10–15 menit sesudah jam selesai, lokasi
  acak dalam radius titik strong point penempatan anggota; tercatat di `absensi_ph` +
  cermin `absensi`), **Operasi / Pam** (jam check-in/out dan lokasi diisi saat menjadwalkan;
  lokasi dapat dipilih lewat peta interaktif Leaflet dan pencarian alamat Nominatim),
  **Dinas Luar** (jam check-in/out dan koordinat lokasi tugas luar diisi saat menjadwalkan
  lewat peta/geocode; dicatat dua baris `absensi` status `dinas_luar` dalam satu grup, tidak
  dibatasi radius titik dinas), dan **Izin/Cuti/Sakit** (satu baris absensi masuk). Bila ada
  jadwal pada tanggal tersebut, Dinas Kantor tidak dijalankan.
- **Kelola absensi:** halaman daftar kelompok absensi anggota robot (rentang tanggal,
  personel, status) dengan tambah, edit (tanggal/status/jam/lokasi/ganti foto/catatan), dan
  hapus; hanya untuk personel yang sudah masuk daftar anggota robot. Mendukung status
  **PH / Strong Point** dengan titik dari penempatan strong point anggota (sinkron
  `jadwal_ph` + `absensi_ph`, nama titik tampil di daftar), dropdown **Titik Dinas Personel**
  (status Dinas Kantor) dan **Titik Strong Point** (status PH) untuk mengisi koordinat
  otomatis, serta peta Leaflet interaktif (klik/geser marker) + geocode/reverse geocode
  Nominatim untuk lat/lng masuk dan pulang. Daftar absensi PH memuat `strong_point_id` dan
  `strong_point_nama`.
- **Anti-double absensi:** sebelum membuat rencana dan sebelum mengeksekusi rencana,
  penjadwal memeriksa apakah sudah ada absensi manual atau absensi dari halaman Kelola
  Absensi Robot pada tanggal tersebut untuk personel tersebut; bila ada, robot tidak
  membuat rencana/mencatat absensi lagi (rencana ditandai `dilewati` dengan pesan jelas).
  Check-in Dinas Kantor manual juga membuat robot melewati check-out.
- **Penjadwal backend:** service `service/robot.rs` berjalan berkala (`APP__ROBOT_ENABLED`,
  `APP__ROBOT_INTERVAL_DETIK`), berjalan otomatis saat backend start/restart (tanpa perlu
  memanggil `/robot/jalankan`), menyimpan rencana di `robot_aksi` agar stabil antar-tick, dan
  mencatat hasil (berhasil/dilewati/gagal + pesan) yang tampil di halaman Aktivitas. Absensi
  memakai `kanal` pengaturan anggota (`android`/`ios`); penanda internal `device_id` tidak
  diekspos di laporan dashboard.
- **Catatan:** lihat [`docs/robot-absensi.md`](robot-absensi.md).

## 6. Kebutuhan non-fungsional

| Aspek | Target |
|---|---|
| Waktu respons API | < 300 ms (p95) untuk endpoint daftar pada 145 personel/rentang tanggal |
| Perhitungan laporan | < 60 detik untuk 200 personel per rentang tanggal |
| Keamanan | Argon2id, JWT HS256, RBAC per satker, audit log, rate limit, HTTPS di produksi |
| Privasi | Tidak ada token di localStorage browser; berkas diunduh dengan bearer token; lokasi tracking hanya untuk atasan/pimpinan/admin dalam cakupan satker |
| Perangkat | Android 8.0+ (minSdk 26); web personel pada Chrome/Edge/Firefox/Safari mobile dan desktop; dashboard Chrome/Edge/Firefox terbaru |
| Offline | Absensi tersimpan lokal dan tersinkron otomatis (WorkManager, 30 menit / manual) |
| Tracking | WorkManager 1 jam; dapat tertunda saat Doze; maksimal 1 titik per 5 menit di server |
| Kapasitas awal | 1 Polda + 9 Polres, ±200 personel, jadwal strong point bulanan per satker |

## 7. Batasan & asumsi

- Satu server on-prem (LAN) tanpa autoscaling; pembatas laju berbasis memori satu instans.
- Radius titik dinas dan jam kerja ditetapkan per satker (default 20 m, 08:00–16:00 WITA).
- Jadwal strong point disusun per bulan; perubahan hanya memengaruhi jadwal yang dibuat setelahnya,
  bukan jadwal/absensi lama.
- Bobot indikator & periode bulanan tetap tersimpan, tetapi tidak dipakai UI sampai modul kinerja
  diaktifkan kembali.
- Foto absensi maksimal 5 MB (dikompres di perangkat), lampiran 10 MB, bukti output 50 MB.

## 8. Risiko produk

| Risiko | Mitigasi |
|---|---|
| GPS melenceng di dalam gedung | toleransi akurasi + eskalasi verifikasi atasan |
| Titik dinas belum diatur | API menolak dengan pesan jelas; admin wajib menyiapkan titik sebelum go-live |
| Personel tidak menjalankan strong point | rekap menandai tidak hadir/hanya check-in + total telat/pulang cepat |
| Periode/penilaian dihitung sebelum data lengkap | modul dinonaktifkan dari UI; API tetap idempoten bila diaktifkan kembali |

## 9. Roadmap lanjutan

1. Pusat notifikasi web + pengingat jadwal strong point di dashboard; FCM bila perlu lintas perangkat.
2. Ekspor CSV rekap strong point.
3. Uji lapangan penempatan tetap, salin jadwal bulanan, fallback, dan toleransi jendela sesi
   (−30/+60 menit).
4. Ekspor PDF server-side dengan kop resmi & QR verifikasi.
5. Redis untuk rate limit/session bila API di-scale.
6. Integrasi SI SDM Polri untuk sinkronisasi data personel.
7. Keputusan produk atas modul kinerja/periode yang kini dorman (aktifkan kembali atau bersihkan).
