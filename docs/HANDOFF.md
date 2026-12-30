# Catatan Serah Terima (untuk agent AI / pengembang berikutnya)

Dokumen ini merangkum kondisi proyek, keputusan teknis, konvensi, dan pekerjaan yang tersisa.
Baca ini dulu sebelum mengubah kode.

Terakhir diverifikasi: 29 Desember 2026 (Perbaikan penolakan App Store iOS **Guideline 5.1.1(iv)** untuk build `1.0.2 (3)`: tombol pras-izin `Izinkan Lokasi`/`Izinkan Kamera`/`Aktifkan Notifikasi` di `PermissionWizardView.swift` diganti tombol netral **Lanjut** yang memicu dialog izin iOS hanya bila status `notDetermined`, status ditolak menampilkan **Buka Pengaturan**, teks kartu Izin Aplikasi Profil dirapikan; `ios/SiapBali.xcodeproj` diregenerasi dengan `xcodegen generate` karena sebelumnya belum memuat `StatusPembaruan.swift`/`LayarPembaruanView.swift`; verifikasi: `xcodebuild -scheme SiapBali build` simulator lulus dan **102 unit test lulus** di simulator iPhone 15 Pro iOS 17.2; build `1.0.3 (4)` sempat diunggah 29 Des 2026 06.46 WITA (delivery `0a5ceab1-9a24-424b-8d8f-0152c0d55140`) tetapi tidak dipakai; resubmission memakai `1.0.2 (4)` (`ios/project.yml` dikembalikan ke `1.0.2`/4 agar cocok dengan halaman versi 1.0.2 yang ditolak) yang diunggah 29 Des 2026 07.04 WITA (delivery `ed398ef4-efba-4906-94a9-7f5f9fd4751e`, status `PROCESSING`), dipilih di versi 1.0.2 dan **disetujui Apple serta dirilis di App Store 30 Des 2026**; gerbang versi minimum ada di klien, penegakan server masih `APP__VERSION_GATE_ENABLED=false`).
Verifikasi sebelumnya: 28 Desember 2026 (Aplikasi Robot Absensi + Kelola Absensi PH/Strong Point, peta Leaflet/geocode, guard anti-double absensi, jadwal **Dinas Luar** dengan migrasi `0047_robot_jadwal_dinas_luar.sql`; perbaikan OOM Rekap Kehadiran dashboard lewat **paginasi server-side matriks** `GET /absensi/matriks?page&per_page` + filter `pangkat` + pagination UI, serta **pencarian personel server-side** pada filter Rekap Kehadiran/Verifikasi/Detail (`Combobox` mode `onquery` ke `GET /personel?q&satker_id&page&per_page` agar seluruh personel dapat dipilih, bukan hanya 200 pertama; **muat bertahap** 100/halaman saat tanpa filter wilayah dan sekali muat 200 saat filter satker/polda aktif; smoke UI Chrome headless **27 cek lulus**): `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` **101 lulus** (termasuk `halaman_matriks_divalidasi_dan_default`), `bun run check` + `bun run build` dashboard & robot (robot dengan `leaflet`), `openapi-check` **148 path / 27 schema**, uji API paginasi matriks **12 cek lulus** (mode penuh tetap + meta, halaman 25 personel 343 KB vs penuh 2.166 KB untuk 149 personel × 28 hari, urutan konsisten, halaman terakhir/lewat batas, `per_page>100` dan `page<1` ditolak 422, filter `pangkat`/`personel` di server, `/absensi/rekap` tetap penuh), smoke UI Chrome headless Rekap Kehadiran 1–28 Des **9 cek lulus** (filter bawaan 1–28 Des 2026, header 149 personel · 28 hari, DOM hanya 25 baris nomor 1–25, request `page=1&per_page=25` payload 343 KB, halaman 2 nomor 26–50, ubah per halaman 50 → 50 baris, semua payload < 1 MB, tanpa error JS), uji API integrasi jadwal Dinas Luar **17 cek lulus** (validasi 422 koordinat/jam, tambah/edit/daftar, konflik 409, scheduler membuat rencana masuk & pulang, check-in 09:30 & check-out 14:30 dalam grup sama, lokasi luar radius `dalam_radius=false`, kanal android, `robot_aksi` berhasil), smoke UI Chrome headless jadwal Dinas Luar **8 cek lulus** (opsi Dinas Luar, label jam, tanpa field titik operasi, peta + geocode, klik peta mengisi lat/lng, simpan lewat UI dan tampil di daftar, tanpa error JS), smoke test UI Chrome headless fitur baru **20 cek lulus** (login superuser, Kelola Absensi: peta Leaflet, dropdown titik dinas mengisi koordinat, status PH menampilkan titik strong point anggota + koordinat mengikuti, klik peta masuk/pulang, geocode Nominatim, simpan PH manual + nama strong point di daftar; Jadwal Operasi: peta + geocode + klik peta mengisi lat/lng, tanpa error JavaScript), uji API integrasi PH manual + guard anti-double absensi **23 cek lulus** (tambah PH koordinat kosong → acak radius strong point, daftar memuat strong point + masuk/pulang, kanal ios, laporan harian, duplikat PH 409, scheduler melewati tanggal dengan PH manual, edit PH ganti titik + jam, tambah DK manual dengan titik dinas → `dalam_radius=true`, guard manual sebelum/sesudah rencana), uji API jam palsu **60 cek lulus** untuk login robot superuser, anggota robot, foto wajah, rencana/eksekusi Dinas Kantor 2 hari, PH, operasi, CRUD absensi, dan jadwal; smoke test UI Chrome headless robot lulus (login superuser, dashboard, anggota, jadwal, absensi, aktivitas, logout); uji alur Dinas Kantor dengan jam nyata tanpa fake time **14 cek lulus**; pemulihan rencana robot (tanpa foto tidak membuat rencana; rencana gagal prasyarat diulang otomatis setelah foto diunggah) **13 cek lulus**; kanal absensi per anggota android/ios (migrasi `0046_robot_kanal_absensi.sql`) diuji **23 cek lulus** (DK ios berpasangan, PH android di `absensi_ph` + cermin, tambah manual ios, laporan harian menampilkan kanal android/ios, label kanal Robot dihapus dari dashboard); panduan deploy/uji staging robot ditambahkan di `docs/deploy-vps.md` dan `docs/robot-absensi.md`; build/uji Android dan iOS tidak dijalankan pada perubahan ini).
Verifikasi sebelumnya: 24 Desember 2026 (allowlist akses web personel + pembaruan wajib versi aplikasi: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` **91 lulus**, `bun run check` + `bun run build` dashboard, `openapi-check` **136 path / 27 schema**, `gradlew :app:compileProduksiDebugKotlin` lulus; iOS belum dapat dikompilasi di Windows).
Verifikasi sebelumnya: 23 Desember 2026 (modul Mutasi Personel + halaman Foto Wajah Ditolak & status face: 76 test lulus, openapi-check 128 path / 22 schema).
Verifikasi sebelumnya: 22 Desember 2026 (68 unit test backend + clippy; `bun run check`/`build`
dashboard & web personel; `gradlew :app:assembleDebug`, `assembleProduksiRelease`,
`assembleStagingRelease`, `bundleProduksiRelease`; `openapi-check` 122 path; FCM dry-run
dengan jam palsu: checkin, ph_h1, ph_60, checkout, piket_8, idempotensi; skenario
status pendidikan, piket 8/12/24 jam/bebas, lepas dinas, jam buka superuser, **check-out Dinas
Kantor di luar kantor (tugas luar)**, **lanjutan setelah strong point pagi (DK/DL/selesai dan
auto-close sesi sore)**, dan metadata liveness lulus lewat API dengan jam palsu — 6 cek
liveness; skenario check-out luar 10/10 dan lanjutan strong point 21/21 cek lewat skrip sementara).
**Perubahan iOS lanjutan strong point belum dapat dikompilasi di Windows** (iOS sebelumnya
sudah dikompilasi di macOS 21 Des 2026).
Verifikasi sebelumnya (9 Desember 2026): 45 unit test backend; `bun run check`/`build`
dashboard; foreground service pemantau radius strong point diuji di emulator Pixel 6a API 34:
notifikasi “keluar dari area” muncul, lokasi terkirim tiap ±30 detik, dan `/lokasi/terakhir`
mengembalikan `strong_point_nama`, `jarak_m`, serta `dalam_radius`; **fitur Titik Apel + scan QR
dulu** diuji lewat API: check-in apel tercatat `via_apel=true`, check-out QR apel ditolak 422,
check-out titik dinas berhasil, rekap harian/matriks memuat `via_apel` + `titik_apel_nama`, dan
PDF memakai label **DK-Apel**).

Checklist pekerjaan & sisa backlog: [`CHECKLIST.md`](CHECKLIST.md).
Rencana dan status aplikasi iOS (SwiftUI, unlisted App Store): [`ios/README.md`](ios/README.md).

---

## 1. Status

**Selesai & terverifikasi**

| Area | Bukti |
|---|---|
| Skema DB + seed demo (1 Polda, 9 Polres, 21 Satker, 145 personel + 5 admin) | `cargo run --bin seed -- --reset`; absensi development sampai hari ini; lampiran contoh PDF/PNG dan ikon satker contoh (Polda, Ditreskrimsus, Polres Badung) ikut ditulis ke `APP__UPLOAD_DIR` |
| Seed demo VPS khusus Ditreskrimsus + panduan deploy native | `cargo run --bin seed -- --reset --vps`: Polda + Ditreskrimsus, absensi/rekap PH 1–19 (tidak melewati hari ini), jadwal PH 1–akhir bulan (Regu 1 1–15, Regu 2 16–akhir), status rencana/hasil/output lengkap; systemd + nginx mTLS di `docs/deploy-vps.md` |
| Seed personel saja (tanpa absensi/jadwal) | `cargo run --bin seed -- --reset --personel-saja`: Polda + Ditreskrimsus, 40 personel + atasan/pimpinan/admin, tanpa titik dinas, jadwal strong point, absensi, atau data kinerja |
| Selfie absensi + deteksi wajah MediaPipe | `tasks-vision:0.10.35` + model `blaze_face_short_range`; **kamera depan in-app (CameraX 1.4.2)** langsung terbuka saat selfie, deteksi wajah live pada pratinjau, tombol foto aktif hanya saat wajah terdeteksi; wajib untuk status presensi, opsional Cuti/Izin/Sakit; foto dipotong 640 px JPEG ±40–90 KB; server 422 tanpa `foto_base64`; 45 unit test backend lulus; AAB release ±32 MB |
| Tracking lokasi 1 jam + halaman `/tracking` | WorkManager periodik 1 jam + kirim segera setelah login; `POST /lokasi` (personel) dan `GET /lokasi/terakhir` (pimpinan/atasan, admin global/Polda, scope satker); admin satker Polda/Polres dan admin satker Polres tidak dapat membuka peta tracking; peta Leaflet + tabel lokasi terakhir + auto-refresh 30 detik; izin lokasi latar belakang + kartu status di Profil; deklarasi izin `docs/play-store-permissions.md`; video demo `store/play/tracking-demo.mp4` (32 detik: wizard izin → pengaturan “Allow all the time” → dashboard Tracking) |
| **Pemantauan radius strong point realtime** | `sync/PelacakStrongPoint.kt`: foreground service tipe `location` mulai otomatis setelah check-in (atau saat aplikasi dibuka bila sesi masih terbuka), lokasi diperiksa tiap ±30 detik, notifikasi lokal “Anda keluar dari area strong point” (toleransi akurasi maks. 25 m, ulang tiap 5 menit) dan berhenti saat check-out/30 menit setelah jam selesai; titik dikirim ke `POST /lokasi` tiap ±25 detik. Server menerima titik strong point dengan dedupe 20 detik (bukan 5 menit), mengembalikan `strong_point` + `jarak_m` + `dalam_radius`, dan `/lokasi/terakhir` memuat `jadwal_ph_id`, `strong_point_*`, `sesi`, `jarak_m`, `dalam_radius`. Dashboard Tracking: filter **Hanya strong point aktif**, kartu Strong Point Aktif/Di Luar Radius, kolom strong point, marker merah di luar radius, auto-refresh 30 detik. Pesan Android: check-in **“Selamat bertugas”**, check-out **“Terima kasih telah melaksanakan tugas hari ini.”** |
| Struktur 3 level (polda → polres → satker) + 12 peran ber-scope | `service/akses.rs`, migrasi `0003`/`0005` |
| **Matriks akses dashboard baru** | `admin_sistem`/`admin_polda` penuh; `admin_satker_polda`, `admin_polres`, `admin_satker_polres` dapat mengelola master data, jadwal, penempatan, dan titik strong point **dalam cakupan satkernya**, tetapi tanpa dashboard/peta/tracking; role `pimpinan` hanya dashboard (kartu ringkasan + peta) dan tracking; pimpinan ber-scope/atasan memakai perilaku lama. Guard ada di `+layout.svelte` (termasuk navigasi client-side), halaman rekap menyembunyikan sub-tab peta, dan backend menolak `/dashboard/kehadiran` + `/lokasi/terakhir` untuk admin satker/Polres |
| Akun admin terpisah secara logis (`jenis_akun=admin`, username, tanpa NRP) | migrasi `0007`, halaman **Akun Admin** |
| Login berkanal: admin hanya web, Android/iOS hanya akun personel | `routes/auth.rs`, `KanalLogin` |
| CRUD satker + jam kerja + hari kerja (zona waktu & Sabtu setengah hari) | halaman **Satker & Jam Kerja** |
| Titik dinas dengan peta OpenStreetMap interaktif (tambah/edit, radius, koordinat) | `PetaPicker.svelte` (Leaflet), halaman **Titik Dinas**; **radius default 20 m (migrasi `0024`); hanya admin global atau admin Polda yang dapat mengubahnya**; role lain memakai radius bawaan 20 m |
| Periode bulan berjalan dibuat otomatis + dapat dibuka kembali | Kode & API tetap ada, tetapi **menu/navigasi dinonaktifkan**; laporan kini memakai rentang tanggal |
| Kesiapan satker per periode | Kode & API tetap ada, tetapi **menu dinonaktifkan** |
| Kalender hari libur nasional & khusus satker | tabel `hari_libur`, halaman **Hari Libur**, otomatis netral di penilaian |
| CRUD personel + atasan + peran/cakupan + reset password | halaman **Data Personel**; form tanpa unit/email, jabatan kosong secara default agar diisi manual, pangkat/satker/atasan memakai **Combobox ber-pencarian** (22 tingkat Polri + 17 pangkat ASN + 4 golongan PPPK: III, V, VII, IX); filter satker hierarkis (Polres → termasuk satker anaknya); tombol **Hapus** memakai dialog konfirmasi dan soft delete |
| **Filter satker/personel ber-pencarian** | `Combobox.svelte` dipakai di Rekap Kehadiran, Rekap Harian, Verifikasi, Detail per Orang, filter Strong Point, serta modal Jadwal/Penempatan; anggota dapat dicari lewat nama/NRP |
| **Filter satker hierarkis (Polda/Polres)** | Semua endpoint ber-filter `satker_id` memakai `akses::scope_filter`: memilih **Polres** mencakup subtree Polres (+ satker di bawahnya), sedangkan memilih **Polda** hanya mencakup Polda + satker yang berinduk langsung padanya (Polres dan satker di bawahnya tidak ikut), tetap dibatasi cakupan akses aktor. `/personel` memakai `scope_filter` yang sama (kecuali `tepat_satker=true`). `GET /satker` Admin Polda kini memuat Polres beserta turunannya (32 satker pada seed); otorisasi kelola `boleh_kelola_satker`/`boleh_kelola_personel` juga subtree-aware untuk Admin Polda/Polres. Dashboard memakai `FilterWilayah.svelte` + `#lib/satker.ts` untuk satu dropdown **Polda / Polres** (semua Polda dan semua Polres dalam cakupan, dikelompokkan per level) sebelum filter satker khusus `admin_sistem`/`admin_polda`; memilih Polda/Polres mengisi salah satu state `polda_id`/`polres_id`; opsi satker hanya berisi satker yang berinduk langsung pada wilayah terpilih (tanpa Polres/turunan saat Polda dipilih), dan daftar personel, peta, serta tabel mengikuti cakupan yang sama (Rekap Kehadiran/Rekap Harian/Verifikasi/Detail, Strong Point, Data Personel, Dashboard, Tracking, Titik Dinas; halaman dorman Laporan/Penilaian/Rencana/Hasil/Output juga diperbarui). Diuji API + UI Chrome headless |
| Pagination seragam di seluruh modul daftar | komponen `Pagination.svelte` (tombol besar, pilihan 25/50/100 per halaman, default 25); lihat CHECKLIST §3.24 |
| CRUD akun admin + username + cakupan + reset password | halaman **Akun Admin** (`/admin`); Admin Polres juga dapat membuka dan hanya mengelola `admin_satker_polres` di satker bawah polresnya |
| Modul PH / Strong Point terpisah | migrasi `0006` + `0017` + `0018` + `0023`; `/ph/*`; halaman **Strong Point** dengan tab Jadwal, Rekap, Penempatan Anggota, Titik |
| **Strong Point v2** | Titik dapat dimiliki Polda/Polres/satker (satker tanpa titik sendiri memakai titik induk); **satu anggota dapat memiliki beberapa titik**; jadwal disusun per bulan; sesi pagi/sore dengan jam per sesi; telat & pulang cepat per sesi |
| **Jadwal bulanan + fallback** | Filter jadwal per bulan (tanggal 1–akhir bulan); pengingat menyusun bulan depan; `POST /ph/jadwal/salin`; jika lupa, sistem menyalin jadwal bulan sebelumnya secara otomatis (ditandai di UI) |
| Laporan absensi & strong point berbasis **rentang tanggal** | `dari`/`sampai` di `/absensi/*`, `/ph/*`, `/dashboard/kehadiran`; UI tidak lagi memakai periode bulan |
| **Modul kinerja/periode dinonaktifkan dari UI** | Menu Kinerja, Penilaian, Print Laporan, Kesiapan, Periode dihapus dari navigasi; route lama diarahkan ke `/dashboard`; tabel & API dibiarkan dorman |
| Jam server palsu development (`fake`) | `/dev/waktu` + `cargo run --bin fake --`; hanya aktif dengan `APP__ALLOW_FAKE_TIME=true` |
| **Jam server realtime** | `GET /api/v1/waktu` tanpa akses DB; dashboard, web personel, dan Android menghitung offset lalu berdetak lokal tiap detik; resync 5 menit (15 detik saat jam palsu) dan saat tab/aplikasi aktif kembali |
| Absensi Android satu alur + peta OSM | status kehadiran → validasi GPS/peta → foto → kirim/offline; riwayat disusun **satu baris per tanggal**; `PetaAbsensi.kt` |
| **Scan QR dulu + Titik Apel** | Khusus Dinas Kantor, urutan Android **scan QR → lokasi GPS → selfie → kirim**; web personel **pilih status → scan QR → lokasi GPS → selfie → kirim** (check-in dan check-out). QR titik dinas `SIAPBALI:TITIK:<kode>`; QR apel `SIAPBALI:APEL:<kode>`. Titik apel bersifat **global semua satker** dan check-in apel tetap berstatus Dinas Kantor (`via_apel=true`). Apel hanya check-in; check-out wajib di titik dinas dan QR apel ditolak. Pengelolaan titik apel hanya superuser, admin Polda, dan admin Polres; halaman **Titik Apel** menyediakan CRUD + cetak kartu QR. Rekap tabel/PDF menampilkan **DK-Apel** (PH tetap badge terpisah, tidak menimpa). |
| Wizard izin pertama kali sebelum login | `WizardIzinScreen.kt` + DataStore `wizard_izin_selesai` |
| **Status Pendidikan, Piket 8/12/24 Jam/Bebas, Lepas Dinas** | migrasi `0030`–`0032`; `personel.sedang_pendidikan` diatur admin lewat Data Personel; `pendidikan` & `lepas_dinas` cukup check-in + selfie tanpa lokasi; wizard piket 8/12/24 jam + bebas + lepas dinas di Android/web personel/iOS (iOS sudah dikompilasi di macOS 21 Des 2026, uji perangkat belum); check-out piket dibatasi durasi + 1 jam; piket bebas tanpa radius/check-out; check-out lintas hari menandai tanggal check-out lepas dinas; sudah diuji lewat API dengan jam palsu (23 cek) |
| **Check-out Dinas Kantor di luar kantor (tugas luar)** | Saat check-in DK masih terbuka, `POST /absensi` dengan `checkout_luar=true` (atau `status_kehadiran=dinas_luar` dari klien lama) mencatat satu check-out DK di luar kantor: status tetap `dinas_kantor`, `tugas_luar=true` (migrasi `0034`), jam pulang terisi, tanpa radius/QR tetapi tetap GPS + selfie, tanpa sesi Dinas Luar baru / check-out kedua; laporan matriks/PDF menampilkan jam pulang + **TL** (data lama dua siklus `alih_dari`/DK→DL tetap ditampilkan); diuji 10/10 cek via API dengan jam palsu |
| **Lanjutan setelah check-out Strong Point pagi** | `POST /ph/absensi` check-out strong point pagi menerima `lanjut_status` (`dinas_kantor`/`dinas_luar`, kosong = **Selesai**; migrasi `0035`): lanjut DK membuat siklus `dinas_kantor` lanjutan tanpa check-in ulang dan cukup check-out kantor di akhir hari; lanjut DL menjadikan check-out strong point sebagai awal `dinas_luar` dan cukup check-out DL di akhir tugas; lanjutan berlaku sampai sebelum sesi sore (check-in strong point sore menutup lanjutan otomatis); laporan memakai label **PH→DK/PH→DL** (`lanjut_status` di harian/matriks/sesi/PH), hari tetap 1 hadir; diuji 21/21 cek via API dengan jam palsu |
| **Audit kanal absensi (web/Android/iOS)** | Migrasi `0036_kanal_absensi.sql`: `kanal` (`web`/`android`/`personel_web`/`ios`, nullable untuk data lama) di `refresh_token`, `absensi`, `absensi_ph`. Kanal login disimpan saat login, dibawa di JWT (`Claims.kanal`, `AuthUser::kanal()`), dipertahankan saat refresh, dan ditulis otomatis ke absensi/absensi PH. DTO: `AbsensiDto.kanal`, `AbsensiListDto.kanal`, `AbsensiPhDto.kanal`, `AbsensiHarianDto.masuk_kanal/pulang_kanal`, `MatriksHariDto.masuk_kanal/pulang_kanal`, `RekapPhHarian.masuk_kanal/pulang_kanal`. Dashboard menampilkan badge **Android/iOS/Web Personel/Web** di Rekap Harian (modal detail), Detail per Orang, Riwayat Absensi, dan Strong Point (rekap harian/detail/modal); data lama tanpa kanal tidak menampilkan badge; diuji 32 cek kanal via API |
| **Unggah foto wajah mandiri (personel)** | Endpoint self-service `GET/POST /foto-wajah` dan `DELETE /foto-wajah/{foto_id}` (helper bersama `routes/foto_wajah.rs` dengan endpoint admin `/personel/{id}/foto-wajah`): personel mengelola foto wajahnya sendiri (JPG/PNG maks. 5 MB/foto, 10 berkas/unggahan, total 20) untuk kebutuhan face match. UI di **Profil** web personel, Android, dan iOS (daftar thumbnail, hapus, dua pilihan **Kamera** dengan deteksi wajah langsung dan **Galeri**); keduanya mendeteksi wajah di perangkat (MediaPipe di web/Android, Vision di iOS) lalu memotong persegi ke area wajah (1,6x sisi wajah, JPEG maks. 640 px) sebelum diunggah, foto tanpa wajah ditolak; berkas `/api/v1/files/{key}` tetap memeriksa pemilik atau pengelola dalam cakupan; endpoint admin tidak berubah; diuji 15 cek foto wajah via API + uji browser modul crop wajah web + compile Android |
| **Active liveness tahap 1 (kedip + tengok)** | Tantangan seragam `kedip_tengok` di Android (MediaPipe Face Landmarker + `face_landmarker.task` ±3,7 MB), iOS (Vision landmarks; sudah dikompilasi di macOS 21 Des 2026, uji kamera fisik belum), dan web personel (`@mediapipe/tasks-vision` WASM + model `static/mediapipe/` ±17,5 MB); metadata `liveness_passed/challenge/skor` disimpan di `absensi` (migrasi `0033`); `liveness_passed=false`/fallback unggah → `perlu_verifikasi=true`; klien lama tanpa metadata tetap diterima; matriks harian + badge dashboard (Rekap Kehadiran) menampilkan status liveness; 6 cek API dengan jam palsu lulus, unit test `validasi_liveness` lulus (63 test backend) |
| **Liveness Strong Point (web, Android, iOS)** | Wizard Strong Point web (`KameraLiveness`), Android (`KameraSelfieScreen` + `Selfie.proses`, termasuk jalur PH di `AbsensiScreen`), dan iOS (`SelfieCameraView` + `HasilLiveness`) mewajibkan selfie kamera depan dengan tantangan `kedip_tengok` untuk check-in dan check-out; ketiganya mengirim `liveness_passed/challenge/skor` pada `POST /ph/absensi` (fallback unggah foto hanya web personel, ditandai `unggah_file`). Server memvalidasi dan menyimpan metadata di `absensi_ph` (migrasi `0038`) + cermin `absensi`, menandai `perlu_verifikasi` bila gagal/fallback. Verifikasi: `bun run check`/`build`, `cargo clippy --all-targets -- -D warnings` + 63 test, `openapi-check` 121 path, `:app:compileProduksiDebugKotlin` lulus; iOS belum dapat dikompilasi di Windows (kode + unit test diperbarui); uji API penuh menunggu DB uji aktif |
| **Mode ketat liveness server** | `APP__ABSENSI_REQUIRE_LIVENESS` dan `APP__STRONG_POINT_REQUIRE_LIVENESS` (default `false`) di `config.rs`: bila `true`, status absensi yang wajib selfie dan seluruh `POST /ph/absensi` menolak HTTP 422 tanpa `foto_base64` + `liveness_passed=true` + `liveness_challenge`; fallback unggah web (`liveness_passed=false`) juga ditolak di mode ketat. Didokumentasikan di `docs/deploy-vps.md`, `deploy/docker-compose.yml`, `docs/selfie.md`, `README.md`; unit test `liveness_terverifikasi` lulus (63 test backend) |
| **Lingkungan build produksi & staging (Android/iOS)** | Android flavor `produksi` (`id.jagradewata.siapbali`) → `https://absensi.jagradewata.id/api/v1/` dan `staging` (`id.jagradewata.siapbali.staging`, nama **SIAP Bali Staging**) → `https://absensi-staging.vinrul.my.id/api/v1/`; iOS konfigurasi `Staging` + scheme `SiapBaliStaging` (`id.jagradewata.siapbali.staging`, nama **SIAP Bali Staging**) → staging, `Release`/scheme `SiapBali` → produksi, `Debug` → staging; skrip `android\build-release.bat` / `build-staging.bat` dan `ios/build-release.sh` / `build-staging.sh`; build Android produksi & staging lulus; iOS sudah `xcodegen generate` + build Debug/Release/Staging di simulator macOS 21 Des 2026 (target 16.0); archive/uji perangkat belum |
| Absensi PH check-in/out wajib lokasi + rekap PH | e2e: GPS kosong 422, di luar radius 422; check-in/check-out ganda 409; rekap menandai tidak strong point / hanya check-in serta total telat & pulang cepat |
| Aplikasi Android dua tab + riwayat harian | bottom nav **Beranda / Absensi** (tab Strong dihapus); wizard status → lokasi → selfie → kirim; riwayat bulan berjalan memakai **filter tanggal mulai/selesai** (default tanggal 1 s.d. akhir bulan) dan menggabungkan absensi masuk/pulang, status, serta sesi strong point (jadwal + realisasi) dalam satu baris per tanggal |
| Selfie absensi & Strong Point | Selfie wajib untuk status presensi, dideteksi MediaPipe/Vision di perangkat lalu diperkecil; Strong Point web personel, Android, dan iOS mewajibkan selfie dengan active liveness untuk check-in dan check-out (fallback unggah hanya web). Unggahan base64 disimpan sebagai `foto_path`; galeri dashboard lewat `/absensi/foto` dan `/ph/foto`; berkas `/api/v1/files/{key}` dengan cek pemilik/cakupan satker |
| **Pengingat push FCM (Android/iOS/web personel)** | Tabel `personel_push_token` + `push_terkirim` (migrasi `0039_push_notifikasi.sql`); `POST/DELETE /api/v1/push/token` (khusus akun personel); modul `service/push.rs` mengirim **FCM HTTP v1** dengan service account (cache token OAuth, retry 429/5xx, nonaktifkan token `UNREGISTERED`) dan penjadwal latar belakang (`APP__PUSH_INTERVAL_DETIK` default 300 detik) yang idempoten via unique `(personel_id, jenis, acuan)`: strong point H-1 19:00, 07:00 jadwal sepanjang hari, 60 menit sebelum mulai; belum check-in pada `jam_masuk` satker (hari kerja, bukan libur, belum ada absensi/absensi_ph); belum check-out 17:00 atau 1 jam setelah `jam_pulang` (Sabtu `jam_pulang_sabtu`); piket 8/12/24 jam saat durasi selesai. Pesan juga masuk tabel `notifikasi`. Android: Firebase Messaging 26 + inisialisasi manual dari BuildConfig per flavor (`google-services.json`/`staging-google-services.json`), layanan `LayananPush`, kanal `pengingat`, registrasi token saat login dan hapus saat logout/ganti password; pengingat lokal WorkManager `Pengingat.kt` dihapus. iOS: Swift Package FirebaseCore/FirebaseMessaging (project.yml, xcodegen di Mac), plist produksi/staging dipilih lewat `FIREBASE_PLIST_NAME`, entitlements Debug/Release, `PushNotificationManager.swift` + `AppDelegate.swift`; belum dikompilasi di Windows. Web personel: `firebase` 13.5.1, `src/lib/push.ts`, service worker `static/firebase-messaging-sw.js`, konfigurasi dipilih dari hostname/`VITE_FIREBASE_PROJECT_ID`, VAPID lewat env. Verifikasi backend: `cargo clippy --all-targets -- -D warnings`, 68 test, `openapi-check` 122 path, uji API dry-run + jam palsu (checkin, ph_h1, ph_60, checkout, piket_8) + idempotensi + hapus token lulus; `bun run check/build` personel; Android `:app:compileProduksiDebugKotlin` + `:app:compileStagingDebugKotlin` lulus |
| Logo **SIAP Bali** di dashboard, cetak/PDF, web personel, Android (login terpusat), favicon, dan ikon launcher | logo transparan tanpa kotak putih di login/sidebar/top bar; judul **SIAP Bali** dengan subjudul **Sistem Informasi Absensi Parame Bali**; web personel memakai `personel/static/siap_bali_rev.png` (berikut favicon 64×64 dan apple-touch-icon 180×180), judul halaman juga **SIAP Bali**, bukan Absensi Kinerja; password dapat ditampilkan/disembunyikan; nama aplikasi Android `SIAP Bali` (`app_name`); alamat server Android otomatis per build (flavor produksi: debug `10.0.2.2`, release `absensi.jagradewata.id`; flavor staging: `absensi-staging.vinrul.my.id`) |
| Publikasi Google Play | AAB release bertanda tangan + aset store (`store/play/`) + kebijakan privasi/hapus data + akun peninjau produksi; panduan lengkap `docs/play-store.md` |
| Auth (JWT + refresh rotasi), RBAC per satker | cek e2e: personel hanya melihat data sendiri, dashboard 403; login dashboard hanya role admin/pimpinan (atasan/personel ditolak 403) |
| Absensi + geofence + antrean offline | e2e: dalam radius 200, luar radius 422, duplikat 409 |
| Rencana kerja + persetujuan + lampiran | e2e alur penuh + wizard Android 4 langkah (jenis → dasar → rincian kegiatan → lampiran); seed menyediakan contoh draft/diajukan/perlu revisi |
| Hasil kerja + verifikasi | e2e API + wizard Android 3 langkah (pilih rencana → realisasi → bukti), draf, kirim, perbaikan; progres memakai slider 0–100 |
| Output + verifikasi | e2e API + wizard Android 3 langkah (pilih hasil terverifikasi → data → berkas), draf, kirim, revisi; status `draft` lewat migrasi `0014` |
| Mesin penilaian 20/20/30/30 + kategori | unit test `scoring.rs`; hari strong point tetap dinilai, telat kantor diabaikan bila check-in |
| Dashboard pimpinan + cetak + CSV | Dashboard baru fokus kehadiran & strong point hari ini (filter tanggal + satker); laporan kinerja tetap ada di kode tetapi tidak dijangkau UI |
| **Peta absensi di dashboard** | `PetaDashboard.svelte` menggambar marker absensi berwarna status, marker check-in strong point (lengkap/TC), titik dinas + radius, dan titik strong point + radius; lapisan dapat dimatikan per kategori, basemap Jalan/Satelit, popup detail, tombol **Layar Penuh** (Fullscreen API; Esc untuk keluar), indikator **Memuat tile peta…**, dan pesan kegagalan bila tile OpenStreetMap tidak dapat dimuat. Memakai endpoint yang ada (`/absensi/harian`, `/ph/rekap/harian`, `/titik-dinas`, `/ph/strong-point`) tanpa endpoint baru |
| Rekap Absensi bertab + Export PDF | `/absensi/rekap` memiliki tab **Rekap Kehadiran**, **Rekap Harian**, **Verifikasi**, dan **Detail per Orang** dengan filter terpisah; rekap kehadiran memakai **matriks harian** (satu baris per personel, satu kolom per tanggal, maks. 31 hari) berisi status, jam masuk/pulang, telat, pulang cepat; **matriks dipaginasi di server** (`page`/`per_page` maks. 100, default dashboard 25, filter `pangkat` di server) agar rentang 31 hari untuk ribuan personel tidak OOM di browser (hanya satu halaman personel yang dikirim & dirender); badge status dan **TA/TC/TM** terpisah (mis. DK TC); sesi strong point pagi/sore beserta realisasinya; jadwal PH tanpa absensi tampil PH + TA; sel dapat diklik untuk modal alamat (Nominatim) + peta Leaflet dan rincian sesi. Kartu ringkasan total periode tampil di atas mode Matriks maupun Ringkasan (klik kartu membuka rincian per personel). Tersedia **Export PDF Ringkasan** dan **Export PDF Matriks Harian** (PDF matriks dibagi per minggu); PDF verifikasi/detail tetap ada |
| **Rekap Harian ringkas** | Tab **Rekap Harian** dengan filter tanggal (default hari ini) + satker; sub-tab **Ringkasan** berisi kartu **Tidak Absen**, **Jadwal PH** (rincian **Sudah PH**/**Belum PH**), DK, DL, Piket, Operasi, Cuti, Izin, dan Sakit; sub-tab **Peta** menampilkan marker check-in berwarna status, titik dinas + radius, strong point + radius, basemap Jalan/Satelit, dan legenda. Klik kartu membuka daftar personel + tombol Detail; memakai matriks satu hari dan endpoint titik yang ada, tanpa endpoint baru |
| Profil Saya di dashboard | `/profil` (admin & pimpinan): avatar bersama `Avatar.svelte` di sidebar + header mengikuti foto wajah pertama yang diunggah, ganti password (`POST /auth/change-password`) dengan tombol mata; unggah foto profil manual dihapus; sukses memicu logout dan redirect `/login` |
| **Avatar dari foto wajah pertama (semua platform)** | Dashboard, web personel, Android, dan iOS memakai foto wajah (face match) pertama yang diunggah (`created_at ASC, id ASC`) sebagai foto profil/avatar; `GET /auth/foto/{id}` fallback ke `personel.foto_path` lama bila belum ada foto wajah; `POST /auth/foto` dipertahankan legacy untuk aplikasi lama; UI unggah foto profil dihapus dari dashboard, web personel, Android, dan iOS; avatar dimuat ulang setelah unggah/hapus foto wajah; `PersonelDto.foto_wajah_url` dan kolom **Foto Wajah** dashboard memakai foto pertama; verifikasi build/web/Android/API (iOS belum dikompilasi di Windows) |
| **Foto wajah personel (multi-upload)** | Data Personel → tombol **Foto** membuka modal unggah banyak foto wajah (JPG/PNG, maks. 5 MB/foto, 10 berkas/unggahan, total 20/personel), thumbnail + hapus per foto; tabel **Foto Wajah** menampilkan foto pertama yang diunggah atau label **Belum** sehingga status unggah terlihat langsung; `PersonelDto.foto_wajah_url`; tabel `personel_foto_wajah` (migrasi `0025`), endpoint `GET/POST /personel/{id}/foto-wajah` dan `DELETE /personel/{id}/foto-wajah/{foto_id}`; semua admin dalam cakupan personel; dipakai sebagai referensi face match |
| **Face match backend (sidecar InsightFace)** | Migrasi `0040_face_match.sql`: tabel `personel_wajah_embedding` (`model`, `embedding double precision[]`, `det_score`, `bbox`, `status` siap/ditolak/gagal, unik `foto_id+model`) dan kolom `face_match_skor/lulus/model/foto_id` di `absensi` + `absensi_ph`. Sidecar Python (`buffalo_sc`, SCRFD-500M + MobileFaceNet 512-d) listen `127.0.0.1:7086`; panduan pasang/uji di `docs/face-match.md`. Kebijakan `APP__FACE_MATCH_POLICY=off|flag|reject` (default `off`), `APP__FACE_SERVICE_URL`, `APP__FACE_MODEL`, `APP__FACE_MATCH_THRESHOLD` (0.45), `APP__FACE_MATCH_MIN_DET_SCORE` (0.5), `APP__FACE_MATCH_MIN_FACE_PX` (80). Saat policy aktif (`flag`/`reject`), unggah foto referensi divalidasi sidecar (tepat 1 wajah, skor & ukuran wajah cukup; gagal → 422/503, batch di-rollback) dan embedding disimpan; selfie `POST /absensi` + `POST /ph/absensi` di-embed dan dibandingkan cosine dengan embedding referensi, hasil disimpan di baris utama + cermin PH dan dikembalikan di DTO (`face_match_*`). Mode `flag` menandai `perlu_verifikasi` bila tidak cocok/ragu/tanpa referensi; `reject` menolak 422 (sidecar mati 503). CLI `backfill_wajah` (`--dry-run`, `--batas N`, `--ditolak`, `--ulang`) menghitung embedding foto lama; default hanya antrean yang belum pernah diproses (foto `ditolak` tidak diulang otomatis agar `--batas` maju), foto rendah kualitas ditandai `ditolak`. Diverifikasi: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` 71 lulus; uji sidecar staging/produksi (1 wajah, dim 512, skor 0.687–0.833); uji API DB uji + fake sidecar: `flag` 7/7 (unggah valid/tolak/rollback, selfie cocok/tidak cocok/tanpa wajah, PH + cermin), `reject` 6/6, SELECT list 5/5, CLI backfill (`siap` + `ditolak`). **Tampilan dashboard**: badge `FaceMatchBadge` (skor cosine + lulus/gagal; ringkas `FM 0.82`/`FM gagal`) di Rekap Kehadiran (matriks, ringkasan, modal detail), Rekap Harian, Verifikasi Offline, Detail per Orang, Riwayat Absensi, Rekap Harian Strong Point, Rekap Strong Point (ringkasan, matriks harian, detail per personel). DTO harian/matriks/rekap absensi + rekap PH membawa agregat face match (`face_match_skor` skor terendah, `face_match_lulus` false bila ada yang gagal; ringkasan `face_match_cocok`/`face_match_gagal`). Rekap Harian (`/absensi/rekap?tab=harian`) kini dapat membuka modal **Detail Absensi** yang sama dengan Rekap Kehadiran lewat klik nama personel atau tombol **Detail** di tabel maupun daftar kategori; peta di modal Detail Absensi menampilkan dua marker berbeda bila keduanya ada (**M** hijau check-in, **P** biru check-out, fit bounds; jika koordinat sama marker digeser kiri/kanan) plus daftar koordinat. Rekap Harian Strong Point (`/ph?tab=harian`) dan **Rekap Strong Point → Matriks Harian** membuka modal **Detail Absensi Strong Point** (status TA/TC/Lengkap, lanjut dinas, liveness, face match, radius/mock/offline/perlu verifikasi, jam & kanal check-in/out, telat/pulang cepat, alamat + peta marker masuk/pulang, foto) lewat tombol **Detail** di tabel, tombol **Lihat detail absensi** di modal kategori, dan klik sel sesi pada matriks. Peta di `/dashboard` (**Peta Absensi**, **Peta Strong Point**, **Peta Operasi**) dan sub-tab **Peta** pada Rekap Harian (`PetaRekapHarian`) serta Rekap Harian Strong Point (`PetaRekapHarianPh`) menampilkan face match pada popup marker + daftar personel, dengan tombol **Detail absensi** yang membuka modal detail absensi/strong point (komponen `DetailAbsensiHarianModal` dan `DetailAbsensiPhModal`). Diverifikasi: `dashboard` `bun run check` + `bun run build` lulus; uji API DB uji untuk endpoint harian/matriks/rekap absensi + rekap/rekap harian PH 5/5 lulus. **Halaman Foto Wajah Ditolak** (`/foto-wajah-ditolak`, menu Master Data untuk `admin_sistem`/`admin_polda`/admin satker-Polres dalam cakupan) memuat kartu foto ditolak dengan alasan, identitas personel, satker, metadata kualitas, pencarian/filter satker hierarkis, pagination, dan tombol hapus foto (`GET /foto-wajah/ditolak`). **Data Personel** menampilkan `face_status` (`siap`/`ditolak`/`menunggu`/`belum`) + `face_status_alasan` di kolom Foto Wajah dan pilihan urutan **Siap face verifikasi lebih dulu** (`urut=siap_verifikasi`); status dihitung dari embedding model aktif (`APP__FACE_MODEL`). |
| **Kartu QR titik dinas** | Halaman **Titik Dinas** memiliki tombol **Cetak Kartu** (massal per satker, pilihan sertakan nonaktif) dan tombol **QR** per baris. QR berisi `SIAPBALI:TITIK:<kode>`; kode 12 karakter stabil diturunkan dari UUID (`TitikDinasDto.kode`) dan ditampilkan sebagai `SB-TD-xxxx-xxxx-xxxx`. Kartu dicetak 4 per A4 (QR 56 mm, error correction H, logo, nama titik, satker, instruksi). **Hanya titik dinas**. Android memakai **ZXing embedded**, web personel memakai **BarcodeDetector + fallback jsQR** untuk scan QR **hanya pada status Dinas Kantor** (check-in/check-out); QR harus cocok dengan titik dinas terdekat, sedangkan status lain dan strong point tidak memakai QR. Server memvalidasi kode bila dikirim; absensi offline dan klien lama tanpa kode tetap diterima. |
| Aplikasi web personel & atasan | Folder `personel/` (SvelteKit SPA, Tailwind, Bun, port 5174): Beranda, Absensi (status → scan QR → GPS → selfie → kirim) + peta OSM + antrean offline, Strong Point (daftar sesi hari ini + wizard), riwayat; halaman kinerja masih ada di disk tetapi tidak dijangkau navigasi; login memakai kanal `personel_web` |
| Deteksi lokasi tiruan (fake GPS) | Android memeriksa `Location.isMock`/`isFromMockProvider` + peringatan Developer Options/mock app; server `APP__MOCK_LOCATION_POLICY=flag|reject` (default `flag`, produksi `reject`); antrean mencatat penolakan; panduan `docs/fake-gps.md` |
| Strong Point: rekap + Export PDF | Rekap per rentang tanggal (default awal bulan s.d. hari ini, maks. 31 hari) dengan sub-tab **Ringkasan** (per personel) dan **Matriks Harian** (baris personel berjadwal, kolom tanggal; sel memuat sesi/jam/titik, melakukan, telat, pulang cepat, TC, TA); tab **Rekap Harian** (satu tanggal + satker) berisi kartu ringkasan (personel, sesi, titik, hadir, belum, TC, telat, pulang cepat; klik kartu → daftar personel) dan daftar **Personel Strong Point Hari Ini** (satu baris per personel per sesi: sesi/jam, titik/regu, check-in/out, telat, pulang cepat, badge Lengkap/TC/TA; klik nama → detail per personel; telat/pulang cepat >60 menit tampil sebagai jam:menit, mis. 90 → **1:30**) serta **Peta** (titik strong point + radius, marker check-in lengkap/TC, Jalan/Satelit); klik nama personel membuka **detail per personel** (`?tab=rekap&personel_id=`, kartu ringkasan + rincian per jadwal + tombol **Export PDF Detail** via `/ph/rekap/personel/{id}/ekspor`); tombol **Export PDF Matriks** memakai `/ph/rekap/harian/ekspor` (A4 landscape, dibagi per minggu, hanya personel yang berjadwal di minggu tsb); PDF `/ph/jadwal/ekspor` berupa tabel Tanggal/Sesi/Jam/Titik/Regu/Anggota dan `/ph/rekap/ekspor` (uji API + Chrome headless) |
| Aplikasi Android (login, absensi GPS, offline, wizard rencana/hasil/output, persetujuan & verifikasi atasan, profil + foto + ganti password, penampil lampiran) | APK debug terbentuk |
| **Pembaruan Android dari Play Store** | `util/PembaruanAplikasi.kt` memakai Play In-App Updates **IMMEDIATE** saat aplikasi dibuka; Play Store menampilkan layar pembaruan lalu aplikasi dimulai ulang. Hanya aktif untuk instalasi Play Store (debug/sideload diabaikan) |
| **Aplikasi iOS (Tahap 5)** | Xcode 27.2 + XcodeGen; login `client=ios`, `device_id=ios-<UUID>`, Keychain, refresh 401 sekali, `must_change_password`, wizard izin, Beranda/jam server, alur absensi status → QR → lokasi/radius → selfie → kirim, QR titik/apel, Strong Point (daftar sesi, check-in/out dengan radius + selfie crop wajah 640 px JPEG, `POST /ph/absensi`, antrean offline terpisah), profil (ubah data, foto multipart, ganti password, logout), riwayat absensi + strong point per tanggal, layar antrean offline dengan hapus per item; dark mode dipaksa Light, ikon `siap_bali_rev.png`; 102 unit test lulus di simulator iPhone 15 Pro iOS 17.2 dengan target minimum **iOS 16.0** (29 Des 2026); build Debug berjalan di iPhone 13 fisik; archive Release `1.0.1 (2)` + export IPA App Store sukses; build `1.0.0 (1)` disubmit ke App Review 13 Des 2026 17.37 WITA, build `1.0.1 (2)` dan `1.0.2 (3)` diunggah 22–23 Des 2026; build `1.0.2 (3)` ditolak App Review 28 Des 2026 (Guideline 5.1.1(iv), tombol "Izinkan" pada wizard izin) dan diperbaiki dengan tombol netral **Lanjut** + `xcodegen generate`; build `1.0.3 (4)` sempat diunggah 29 Des 2026 06.46 WITA (delivery `0a5ceab1-9a24-424b-8d8f-0152c0d55140`) tetapi tidak dipakai; resubmission memakai `1.0.2 (4)` yang diunggah 29 Des 2026 07.04 WITA (delivery `ed398ef4-efba-4906-94a9-7f5f9fd4751e`, `PROCESSING`), disetujui App Review dan dirilis di App Store 30 Des 2026 (membawa gerbang versi minimum klien); detail `docs/ios/README.md` |
| Audit log mutasi | `GET /audit` (admin global & admin Polda) + halaman **Pengaturan → Audit Log** di dashboard; mencatat mis. `PATCH /api/v1/satker/<uuid>` dengan status respons |
| Rate limit | **Dinonaktifkan sementara**; aktifkan dengan `APP__RATE_LIMIT_ENABLED=true`. Bila aktif: login 5/menit/IP, umum 120/menit/IP |
| **Ikon satker pada peta** | `POST/DELETE/GET /api/v1/satker/{id}/foto`; halaman Satker memiliki unggah/pratinjau/hapus ikon; dashboard dipisah menjadi tab **Peta Absensi** dan **Peta Strong Point**; marker memakai ikon satker atau marker bawaan |
| **Peta rekap bernomor** | Rekap absensi harian dan strong point harian memiliki panel **Personel di Peta** (nomor, nama, pangkat, status); marker bernomor; daftar/matriks rekap diurutkan pangkat tertinggi → terendah. Popup Leaflet marker personel pada dashboard, rekap harian absensi/strong point, tracking, dan modal lokasi menampilkan **Satker** personel + unit (bila ada); diuji Chrome headless pada popup dashboard & rekap harian (5 cek lulus) |
| **Modul Operasi** | Migrasi `0037_operasi.sql` (`operasi`, `titik_operasi`); endpoint `/operasi`, `/titik-operasi`, rekap harian/rentang + ekspor PDF; halaman sidebar **Operasi** (Daftar Operasi, Titik Operasi, Rekap Harian Operasi, Rekap Operasi) dengan `RekapOperasiHasil.svelte`. Pengelolaan hanya superuser/admin Polda/admin Polres; rekap untuk atasan/pimpinan/admin. Titik operasi **aktif** terdekat dipakai sebagai pembanding jarak/radius; tanggal di luar rentang operasi → `di_luar_rentang=true` data kosong; rekap rentang diiris dengan rentang operasi. Diuji 62 unit test, skrip API (CRUD, check-in/out operasi jam palsu 08:00–11:30 → durasi 210 menit & dalam radius, rekap, PDF, 403 personel, hapus cascade → 404), dan 10 cek UI Chrome headless (grup sidebar terlipat lalu dibuka, tambah operasi, tautan Titik, tambah titik, pilih operasi via Combobox di rekap harian/rentang, tombol Export PDF aktif); skrip sementara dihapus setelah uji |
| **Modul Mutasi Personel** | Migrasi `0041_mutasi.sql` (`mutasi` + `mutasi_personel`, enum `mutasi_status`/`mutasi_jenis`); halaman **Master Data → Mutasi Personel** (`/mutasi`) dengan tab **Riwayat Mutasi** dan **Mutasi Keluar**, modal buat mutasi multi-select dengan tujuan per baris + tombol bulk **Set Jenis & Tujuan untuk Semua**, modal detail, dan tombol batalkan untuk status terjadwal. Hanya superuser dan admin Polda; tanpa persetujuan dan tanpa lampiran SK. Tanggal hari ini langsung diterapkan; tanggal mendatang disimpan `terjadwal` dan diterapkan otomatis oleh penjadwal (`service/mutasi.rs`, interval 60 detik, tick awal 5 detik, `FOR UPDATE SKIP LOCKED`); gagal validasi → batch `gagal` + `alasan_gagal`. Mutasi keluar Polda menonaktifkan personel (`is_active=false`), mencabut refresh token, melepas atasan/bawahan, menghapus penempatan/jadwal PH mulai tanggal mutasi dan seluruh peran; personel nonaktif dieksklusi dari daftar Data Personel (`ListFilter.hanya_aktif`), matriks, `REKAP_SQL`, `rekap_ph`, dan `rekap_ph_harian`; `PATCH /personel/{id}` menolak pindah satker (diarahkan ke Mutasi Personel) |
| **Allowlist akses web personel** | Migrasi `0043_akses_web_personel.sql` (tabel `akses_web_personel` + index parsial `aktif`); allowlist default-deny kanal `personel_web` saat `APP__WEB_PERSONEL_ALLOWLIST_ENABLED=true` (default `false`). Hanya `admin_sistem` (superuser) yang dapat mengelola lewat halaman **Pengaturan → Akses Web Personel** (`/akses-web-personel`) dan endpoint `GET/POST /pengaturan/akses-web-personel`, `POST /pengaturan/akses-web-personel/impor`, `PATCH/DELETE /pengaturan/akses-web-personel/{personel_id}`. Penegakan di login, refresh (cabut token bila ditolak), dan `AuthUser` extractor; nonaktif/hapus entri mencabut refresh token `kanal='personel_web'`; `berlaku_sampai` tidak boleh lampau; hanya akun personel aktif yang dapat didaftarkan. Android/iOS tidak terpengaruh. Halaman login web personel menampilkan pesan 403 dari API. Verifikasi: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` 79 lulus, `bun run check` + `bun run build` dashboard, `openapi-check` 131 path / 24 schema |
| **Pembaruan wajib aplikasi & versi minimum** | Migrasi `0044_versi_aplikasi.sql`: tabel `versi_aplikasi` (unik `platform+channel`, seed android/play, android/apk, ios/appstore) + kolom `refresh_token.app_platform/app_channel/app_version_code`. Backend: `repo/versi_aplikasi.rs`, `service/versi_aplikasi.rs`, `routes/versi_aplikasi.rs` (`GET /aplikasi/versi` & `GET /aplikasi/apk/{nama}` publik; `GET /pengaturan/versi-aplikasi`, `PUT /pengaturan/versi-aplikasi/{platform}/{channel}`, dan `POST /pengaturan/versi-aplikasi/upload-apk` khusus `admin_sistem`), unggah APK multipart maks. 128 MB disimpan di `<APP__UPLOAD_DIR>/apk/` dengan SHA-256 & ukuran dihitung server (`apk_url` relatif `/api/v1/aplikasi/apk/{nama}`), batas body unggah 129 MB (route lain 64 MB), nginx `client_max_body_size 130m`, middleware `middleware/versi.rs` (HTTP 426 `app_update_required` berisi platform/channel/min_version_*/store_url/apk_url/apk_sha256), error `AppError::UpgradeRequired`, klaim JWT `app_platform/app_channel/app_version_code`, env `APP__VERSION_GATE_ENABLED` (default `false`). Dashboard: halaman `/versi-aplikasi` (menu Pengaturan → Versi Aplikasi, khusus superuser; validasi & konfirmasi kenaikan minimum; tombol unggah APK langsung yang mengisi URL/SHA-256/ukuran otomatis). Android `Api.urlAbsolut` me-resolve `apk_url` relatif. Android 1.6.0 (versionCode 8): `InfoAplikasi.kt` deteksi kanal play/apk, header `X-App-*` di semua request, `PerluPembaruanException` + `PembaruanWajib` global, `LayarPembaruan` blocking (Play In-App Updates/tautan toko untuk play; unduh APK + verifikasi SHA-256 + FileProvider installer + `REQUEST_INSTALL_PACKAGES` untuk apk), antrean offline berhenti sementara saat 426; `PembaruanAplikasi` hanya aktif di kanal play. iOS 1.0.3 (build 4): `ApiHeader` dinamis (`X-App-Platform: ios`, `X-App-Channel: appstore`, versi dari Bundle), `ApiError.perluPembaruan`, `StatusPembaruan` + `LayarPembaruanView` blocking dengan tombol Buka App Store, `TokenRefresher` mengirim header & meneruskan 426; belum dikompilasi di Windows. Verifikasi: `cargo fmt --check`, clippy, 91 test lulus (unit enum, validasi kebijakan, evaluasi wajib_update/penegakan, parsing header login, validasi `apk_url` unggahan & sanitasi nama APK, allowlist middleware, route), dashboard check/build, OpenAPI 136 path / 27 schema, Android compile debug produksi lulus |
| **Aplikasi Robot Absensi** | Folder baru `robot/` (SvelteKit SPA, **Bun**, port dev 5175, deploy `web-robot` 8090) khusus superuser (`admin_sistem`) dengan login kanal `robot` + cookie refresh terpisah `kinerja_robot_refresh`. Migrasi `0045_robot_absensi.sql` + `0046_robot_kanal_absensi.sql` + `0047_robot_jadwal_dinas_luar.sql`: `robot_personel` (rentang jam masuk/pulang + `kanal_absensi` android/ios), `robot_foto_wajah`, `robot_jadwal` (PH/operasi/dinas_luar/izin/cuti/sakit), `robot_aksi` (rencana & log); check constraint `kanal` di `refresh_token`/`absensi`/`absensi_ph` ditambah `robot`. Backend: `repo/robot.rs`, `service/robot.rs` (penjadwal latar belakang, `APP__ROBOT_ENABLED` default true, `APP__ROBOT_INTERVAL_DETIK` default 30), `routes/robot.rs` (`/api/v1/robot/*`: ringkasan, jalankan, personel + tersedia + foto-wajah, jadwal, absensi, aktivitas) — semuanya khusus `admin_sistem`. Perilaku: hari kerja bukan libur → Dinas Kantor dengan jam acak dalam rentang (hindari menit sama dengan absensi sebelumnya), lokasi acak dalam radius titik dinas kantor (hindari lokasi sama), foto referensi acak + variasi gambar server (`image` crate) crop/terang/kontras/warna, metadata liveness & face match acak lulus, `kanal` absensi mengikuti pengaturan anggota (`android`/`ios`); jadwal PH membuat/menautkan `jadwal_ph` + `absensi_ph` & cermin `absensi`, check-in 10–15 menit sebelum & check-out 10–15 menit sesudah, lokasi di radius strong point; Operasi memakai jam & lokasi dari jadwal; Dinas Luar memakai jam check-in/out & koordinat lokasi jadwal ditulis dua baris `absensi` status `dinas_luar` (tidak dibatasi radius, `jarak_m`/`dalam_radius` tetap dihitung terhadap titik dinas); Izin/Cuti/Sakit satu baris. Halaman robot: Dashboard, Anggota Robot (tambah dari data personel, atur rentang jam, unggah foto wajah dipotong pas wajah via MediaPipe 1,22×, hapus dari daftar), Jadwal Robot (Operasi/Pam & Dinas Luar dengan peta Leaflet + geocode Nominatim), Kelola Absensi (tambah/edit/hapus kelompok absensi anggota robot, termasuk status PH / Strong Point dengan titik dari penempatan anggota; dropdown Titik Dinas Personel untuk Dinas Kantor dan Titik Strong Point untuk PH; peta Leaflet klik/geser marker + geocode/reverse geocode untuk lat/lng masuk & pulang), Aktivitas. Guard anti-double absensi: penjadwal tidak membuat/mengeksekusi rencana pada tanggal yang sudah memiliki absensi manual atau dari Kelola Absensi (`ada_absensi_manual_tanggal`), sehingga absensi tidak tercatat ganda. Absensi robot memakai kanal Android/iOS sesuai pengaturan anggota sehingga laporan dashboard tidak menampilkan badge robot (label kanal Robot dihapus; `device_id='robot'` hanya penanda internal). Rencana tidak dibuat sebelum minimal satu foto wajah tersedia; rencana gagal karena prasyarat (foto/titik dinas) dihapus dan dibuat ulang otomatis setelah prasyarat tersedia (tidak ada lagi gagal permanen). UI robot didesain ulang (tema indigo–cyan, header dua baris dengan navigasi atas, kartu rounded, login baru) dan header menampilkan **jam server WITA realtime** dari `GET /api/v1/waktu` (badge PALSU saat jam palsu). Dokumentasi `docs/robot-absensi.md`; deploy `deploy/nginx-robot.conf` + service `web-robot`. Verifikasi: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` **100 lulus** (8 test robot, termasuk validasi status jadwal Dinas Luar dan kanal android/ios), `bun run check`/`build` robot, `bun run check`/`build` dashboard, `openapi-check` **148 path / 27 schema**, uji API integrasi jadwal Dinas Luar 17 cek lulus, smoke UI jadwal Dinas Luar 8 cek lulus, uji API jam palsu 60 cek lulus (login superuser vs admin_polda 403, tambah anggota, unggah foto, rencana & eksekusi DK 2 hari dengan jam/lokasi/foto berbeda, PH check-in/out + cermin, operasi, CRUD absensi manual, edit/hapus jadwal) |
| Dokumentasi API | `/docs` (148 path), `/api-docs/openapi.json` |
| Backup script | `deploy/backup.sh` (belum dijadwalkan di server) |

**Belum / pekerjaan lanjutan** — lihat §9 backlog.

---

## 2. Struktur & perintah

```
backend/    Rust 1.99, axum 0.8.9, sqlx 0.9, PostgreSQL 18
dashboard/  Svelte 5.57, SvelteKit 3.2, Tailwind 4.3, Vite 8.3, Leaflet 1.9 (peta OSM) — kelola dengan **bun**
personel/   Aplikasi web personel & atasan (SPA mobile-first) — Svelte 5, SvelteKit 3, Tailwind 4, Leaflet, **bun**
robot/      Aplikasi web Robot Absensi khusus superuser — Svelte 5, SvelteKit 3, Tailwind 4, MediaPipe, Leaflet 1.9, **bun**
android/    Kotlin 2.4.21, AGP 9.0.1, Gradle 9.3, Compose BOM 2025.06, OkHttp 4.12
deploy/     docker compose (db :5433, dashboard :8088, personel :8089, robot :8090), nginx, backup.sh
docs/       PRD.md, penilaian.md, UAT.md, CHECKLIST.md, HANDOFF.md (dokumen ini), deploy-vps.md, robot-absensi.md
tools/uji/  api-smoke.js (e2e DB uji), openapi-check.js
```

```powershell
# Database + API (demo)
cd deploy; podman compose up -d db           # atau: docker compose up -d db
cd ..\backend; cargo run --bin seed -- --reset; cargo run
# profil VPS (hanya Ditreskrimsus; jangan pada DB produksi berisi data):
# cargo run --bin seed -- --reset --vps

# Jam server palsu (development; .env harus APP__ALLOW_FAKE_TIME=true)
cargo run --bin fake -- 20-11-2026 07:45
cargo run --bin fake -- status
cargo run --bin fake -- reset

# Database uji terpisah (untuk e2e/unit test)
# DATABASE_URL=postgres://kinerja:kinerja_dev@127.0.0.1:5433/kinerja_test
cd backend; $env:DATABASE_URL="postgres://kinerja:kinerja_dev@127.0.0.1:5433/kinerja_test"; sqlx migrate run
cd ..; bun tools/uji/api-smoke.js              # spawn API di :8091

# Dashboard (Bun)
cd dashboard; bun install; bun run dev      # http://localhost:5173
bun run check; bun run build                # type-check + build statis ke build/

# Aplikasi web personel (Bun)
cd personel; bun install; bun run dev       # http://localhost:5174 (proxy /api → :8080)
bun run check; bun run build                # build statis ke personel/build

# Aplikasi Robot Absensi (Bun) — khusus superuser
cd robot; bun install; bun run dev          # http://localhost:5175 (proxy /api → :8080)
bun run check; bun run build                # build statis ke robot/build

# Android
cd android; .\gradlew.bat :app:assembleProduksiDebug
adb install -r app\build\outputs\apk\produksi\debug\app-produksi-debug.apk

# Android debug untuk HP fisik (USB + adb reverse; API lokal tetap 127.0.0.1):
cd android; .\gradlew.bat :app:assembleProduksiDebug "-PalamatDebug=http://127.0.0.1:8080/api/v1/"
adb install -r app\build\outputs\apk\produksi\debug\app-produksi-debug.apk
adb reverse tcp:8080 tcp:8080
# Wi-Fi tanpa USB: set APP__HOST=0.0.0.0 di backend/.env + izinkan port 8080 di firewall,
# lalu build dengan -PalamatDebug=http://<ip-pc>:8080/api/v1/.

# Uji Dinas Kantor + QR dengan jam palsu (backend harus APP__ALLOW_FAKE_TIME=true):
cd ..\backend; .\target\debug\fake.exe 16-12-2026 07:30
\.\target\debug\fake.exe reset   # kembali ke jam sistem

# Android release bertanda tangan (APK + AAB; butuh android/keystore.properties)
cd android; .\build-release.bat

# Android release staging (APK signed, server absensi-staging.vinrul.my.id)
cd android; .\build-staging.bat

# Test backend
cd backend; cargo test; cargo clippy --all-targets -- -D warnings
```

Akun seed:

| Peran | Username / NRP | Password |
|---|---|---|
| Admin global | `superuser` | `Superuser#2026` |
| Admin Polda | `admin_polda` | `AdminPolda#2026` |
| Admin Satker Polda | `admin_satker_polda` | `AdminSatker#2026` |
| Admin Polres | `admin_polres` | `AdminPolres#2026` |
| Admin Satker Polres | `admin_satker_polres` | `AdminSatker#2026` |
| Pimpinan Polda | `000002` | `Pimpinan#2026` |
| Pimpinan Polres | `000022` | `PimpinanPolres#2026` |
| Pimpinan Satker Polda | `000012` | `PimpinanSatker#2026` |
| Pimpinan Satker Polres | `000023` | `PimpinanSatker#2026` |
| Atasan | `000100` | `Atasan#2026` |
| Personel | `85000001` | `Polri#2026` |

Role **`pimpinan`** (Peta & Ringkasan) tidak dibuat otomatis oleh seed. Berikan role ini lewat
**Data Personel** (tombol Ubah → Peran) menggunakan akun admin global (`superuser`). Role ini
bercakupan global dan hanya membuka Dashboard (kartu ringkasan + peta) serta Tracking (kartu + peta).

Untuk database produksi tanpa data demo, buat hanya akun admin global lewat
`backend/sql/seed_admin_global.sql` (idempoten, menyetel sandi `Superuser#2026` dan role
`admin_sistem`).

Admin hanya dapat login lewat dashboard (`client=web`). Android, iOS, dan web personel hanya menerima
akun personel (termasuk pimpinan/atasan); akun admin ditolak dengan HTTP 403. Web personel
mengirim `client=personel_web` dan menyegarkan sesi lewat cookie httpOnly; iOS mengirim
`client=ios` dan menyimpan refresh token di Keychain.

---

## 3. Keputusan teknis & alasan (jangan diubah tanpa alasan kuat)

1. **sqlx 0.9 butuh SQL literal `'static`.** API baru `SqlSafeStr` menolak `&String`/`format!`.
   Semua query ditulis literal; filter opsional memakai pola `($n::tipe IS NULL OR kolom = $n)`.
2. **Numeric → f64.** Kolom `numeric` di-cast `::float8` saat SELECT dan di-bind `$n::float8::numeric`
   saat INSERT. Jangan menambah `rust_decimal` tanpa memigrasikan seluruh repo/penilaian.
3. **Refresh token juga dikirim di body.** Browser dashboard memakai cookie httpOnly; Android
   menyimpan `refresh_token` di DataStore dan mengirimnya di body `POST /auth/refresh`. Web
   personel memakai cookie httpOnly dengan `device_id = "web-personel"`; access token hanya
   berada di memori browser.
4. **SvelteKit 3**: `svelte.config.js` **tidak dipakai**; adapter static dikonfigurasi di
   `vite.config.ts` lewat `sveltekit({ adapter })`. Alias `$lib` dihapus → gunakan `#lib/...`
   (subpath import di `package.json`, plus `paths` di `tsconfig.json` agar type-check lolos).
5. **Tailwind 4** tanpa `tailwind.config.js`: token warna di `src/app.css` (`@theme`).
6. **Chart dibuat manual (SVG)** di `#lib/components/{Donut,TrendChart,CategoryPie}.svelte` —
   sengaja tanpa pustaka chart agar tidak ada dependensi rapuh.
7. **AGP 9.0.1 + Gradle 9.3 + compileSdk 36**, dengan opt-out `android.newDsl=false` dan
   `android.builtInKotlin=false`. AGP 9.5 menuntut Gradle > 9.3; AGP 9.1+ menuntut compileSdk 37
   yang belum tersedia di SDK manager. Jangan naikkan salah satu tanpa mengecek ketiganya.
8. **OkHttp, bukan Ktor.** `ktor-client-core-jvm:3.2.0` berisi nama kelas berspasi → gagal di-dex
   untuk `minSdk 26`. `data/Api.kt` memakai OkHttp + kotlinx.serialization (`SnakeCase`).
9. **Android tanpa Hilt/Room/KSP.** DI manual (`data/Graf.kt`), antrean offline di DataStore
   (JSON) + WorkManager. Ini disengaja untuk menekan risiko versi; lihat backlog bila ingin Room.
10. **Bun untuk dashboard.** `bun install` tidak terpengaruh `NODE_ENV=production` seperti npm
    (yang melewati devDependencies). Jangan kembalikan `package-lock.json`.
11. **PostgreSQL 18**: mount volume harus di `/var/lib/postgresql` (bukan `.../data`).
12. **Audit log berbasis middleware**, bukan dipanggil per handler: setiap POST/PUT/PATCH/DELETE
    dicatat `{metode} {path}` + status. Detail semantik (before/after) belum diisi.
13. **Rate limit** berbasis memori per IP (login 5/menit, umum 120/menit). Dapat dimatikan
    sementara lewat `APP__RATE_LIMIT_ENABLED=true|false`; **default saat ini false**. Untuk
    >1 instans API, ganti dengan Redis.
14. **Nilai indikator tanpa data = 0.** Absensi memakai hari kerja yang sudah lewat saja
    (periode berjalan tidak menghukum hari yang belum terjadi).
15. **Organisasi 3 level.** `satker_level` = `polda` → `polres` → `satker`; satker boleh
    berada langsung di bawah polda atau di bawah polres. Hierarki divalidasi di
    `service/akses.rs::hierarki_sah`; jangan membuat satker melompati level.
16. **Peran ber-scope, bukan peran datar.** `personel_role.scope_satker_id` menentukan
    cakupan admin/pimpinan. `AuthUser` memuat `role_scopes` + `satker_akses` yang dihitung
    per request; jangan menggantinya dengan pengecekan `roles.contains()` saja.
17. **Strong Point v2 dipisah dari absensi kantor, tetapi tetap terkait penilaian.**
    - Titik strong point dapat dimiliki satker level **Polda, Polres, atau Satker**. Satker yang
      belum punya titik sendiri otomatis memakai titik induk lewat
      `repo/ph.rs::induk_titik_ids` (recursive CTE); bila satker sudah punya titik sendiri,
      titik itu ikut dipakai bersama titik induk. Admin ber-scope hanya dapat mengelola titik
      dalam cakupannya.
    - **Jadwal disusun langsung per bulan**, tanpa pola mingguan. Admin memilih bulan lalu
      menambah jadwal (tanggal/rentang, sesi, jam, regu, anggota). Bila anggota punya satu
      penempatan, titik dipakai otomatis; bila punya beberapa titik, form jadwal mengirim
      `strong_point_id` per anggota. Server mengelompokkan anggota berdasarkan titik yang
      dipilih dan membuat satu jadwal per titik (422 bila ada anggota belum ditempatkan, atau
      titik yang dipilih bukan penempatan anggota). Tombol **Salin Bulan Lalu**
      (`POST /ph/jadwal/salin`) menyalin jadwal bulan sebelumnya dengan memetakan tanggal
      berdasarkan hari dan urutan minggu (Senin ke-1, Selasa ke-2, dst.).
    - **Penempatan anggota bersifat tetap dan boleh lebih dari satu titik**:
      `penempatan_ph(personel_id, strong_point_id)` dengan unique pasangan
      `(personel_id, strong_point_id)`. Tidak ada riwayat tanggal; perubahan penempatan seorang
      anggota memakai `PUT /ph/penempatan/{personel_id}` yang mengganti seluruh titiknya secara
      atomik, sedangkan penambahan massal memakai `POST /ph/penempatan`. Modal penempatan
      langsung memilih **satker → titik → checkbox anggota** (tanpa pilihan level; satker
      Polda/Polres ikut ditampilkan karena dapat memiliki personel sendiri). Hanya akun
      `jenis_akun='personel'` yang dapat ditempatkan; titik harus milik satker itu sendiri atau
      induk Polda/Polres-nya.
    - **Fallback bulan sebelumnya**: bila bulan yang sudah berjalan belum memiliki jadwal,
      `pastikan_jadwal_scope` menyalin jadwal bulan terakhir yang tersedia ke bulan tersebut
      (maks. satu kali per satker, dilindungi advisory lock). Baris hasil salinan ditandai
      `disalin_dari_bulan` agar dashboard memperingatkan admin. Bulan yang belum berjalan
      tidak di-fallback supaya admin masih bisa menyusun lebih awal.
    - **Pengingat**: `GET /ph/jadwal/status?bulan=&satker_id=` melaporkan jumlah jadwal bulan
      terpilih, jumlah jadwal bulan depan, dan `perlu_susun_bulan_depan`. Dashboard menampilkan
      peringatan agar jadwal bulan depan disusun sebelum tanggal 1.
    - **Satu jadwal = satu sesi dan satu titik.** Check-in dibuka `jam_mulai − menit_buka_strong_point`
      (default 30 menit; diatur superuser lewat `PUT /pengaturan/jam-buka`) dan ditolak setelah
      `jam_selesai`; check-out sesi sampai pukul **23:59** hari yang sama.
      Aturan sesi berulang/2 jam dari versi lama **dihapus**.
    - **Absensi harian memakai state machine check-in/check-out.** `POST /absensi` menentukan
      `checkin`/`checkout` dari catatan terbuka, bukan dari field `jenis` klien. Dinas Kantor
      dibuka `jam_masuk − menit_buka_absensi` (default 30 menit) s.d. `jam_pulang`; Piket/Shift dan Operasi/Pam dicatat per
      siklus tanpa jadwal (check-out otomatis bila selisih ≤ 24 jam + 1 jam); **Dinas Luar wajib
      check-in dan check-out**; Cuti/Izin/Sakit hanya check-in sekali per hari. `GET /absensi/konteks`
      memberi tahu aksi dan sesi strong point yang aktif.
    - **Lepas dinas piket/operasi lintas hari.** Check-out pada hari berikutnya (mis. shift
      25 Nov 20:00–26 Nov 08:00) menandai tanggal check-out dengan `lepas_dinas=true`; hari itu
      dihitung hadir (bukan TA) dan tampil **LD/Lepas dinas** di matriks, Rekap Harian, dan PDF.
      Tanpa check-out, hari berikutnya tetap TA.
    - **Hari strong point menggantikan Dinas Kantor.** Bila ada jadwal strong point, Dinas Kantor
      ditolak; check-in/check-out strong point dicerminkan ke `absensi` berstatus `ph` sehingga
      hadir, telat, dan pulang cepat ikut rekap kehadiran. Jika sesi baru sudah dibuka sedangkan
      sesi lama belum check-out, aplikasi memprioritaskan check-in sesi baru dan sesi lama tetap
      tercatat tanpa check-out (bukan pulang cepat).
    - `absensi_ph.menit_telat` dihitung bila check-in melewati `jam_mulai`;
      `menit_pulang_cepat` dihitung bila check-out sebelum `jam_selesai`. Rekap menjumlahkan
      keduanya.
    - Laporan memakai **rentang tanggal** `dari`–`sampai` (default 30 hari, maks. 366), bukan
      `bulan`. Rekap PH dibatasi sampai hari ini agar tanggal yang belum berjalan tidak
      dihitung tidak hadir.
    - **Hari libur nasional tidak mengubah jadwal strong point**; jadwal mengikuti jadwal yang
      ditetapkan admin satker.
    - Jam kerja kantor & penilaian tetap: telat kantor diabaikan bila check-in strong point;
      pulang cepat tetap dihitung (`service/scoring.rs`).
    - Tab **Jadwal** berupa roster bulanan + daftar jadwal berpaginasi (Tanggal/Sesi/Jam/Titik/Regu/Anggota),
      dengan filter bulan. Seed memberi Ditreskrimsus jadwal Senin–Jumat pagi+sore dan satker lain
      contoh tanggal 3–5; seluruh personel ditempatkan ke titik induknya.
    - Aplikasi Android kini hanya memiliki tab **Beranda** dan **Absensi**. Wizard absensi:
      pilih status → GPS/radius → foto → kirim. Saat masih ada check-in terbuka, tombol langsung
      menjadi check-out tanpa memilih status. Tab **Strong** dihapus; jadwal strong point tampil di
      Beranda/Absensi. Web personel tetap memiliki halaman Strong terpisah.
    - **Selfie wajib untuk status presensi** (Dinas Kantor, Dinas Luar, Piket, Operasi, PH).
      Android memeriksa wajah dengan MediaPipe di perangkat, memotong area wajah, lalu
      memperkecil/mengompres foto sebelum mengirim base64. Cuti/Izin/Sakit tidak wajib selfie.
      Strong Point (web personel, Android, iOS) kini juga mewajibkan selfie dengan active liveness
      untuk check-in dan check-out. Web personel menyediakan fallback unggah foto bertanda perlu
      verifikasi; Android/iOS mewajibkan kamera depan liveness.
    - **Penyajian foto:** `foto_url` memakai `/api/v1/files/{key}`; endpoint `/files/{*key}`
      memeriksa pemilik atau cakupan satker. Galeri memakai `/absensi/foto` dan `/ph/foto`
      (filter `dari`/`sampai`); detail per orang memakai `foto_masuk_url`/`foto_pulang_url`
      dari `GET /absensi/harian`.
18. **Pengingat jadwal tanpa FCM.** Android memakai WorkManager + notifikasi lokal
    (H-1 19:00; jadwal tanpa jam diingatkan pagi hari, jadwal berjam tetap 60 menit sebelum).
    Tidak ada ketergantungan layanan push eksternal.
19. **Database uji terpisah (`kinerja_test`).** Seed demo ada di `kinerja_db`; skrip e2e
    men-spawn API sendiri di port 8091 dengan `APP__DATABASE_URL` ke `kinerja_test`.
20. **Satu tabel identitas, dua jenis akun.** `personel.jenis_akun` membedakan `admin` dan
    `personel`. Admin memakai `username` (tanpa NRP), personel memakai NRP (tanpa username).
    Ini menjaga seluruh foreign key audit/verifikasi tetap valid tanpa tabel polimorfik.
21. **Kanal login ditegakkan di server.** `client=android` dan `client=ios` hanya menerima
    `jenis_akun=personel` (termasuk pimpinan/atasan); akun admin ditolak 403. Jangan hanya
    menyembunyikan tombol di aplikasi. Untuk `client=web`, dashboard hanya menerima akun dengan
    role **admin atau pimpinan**; role atasan/personel saja ditolak 403 (gunakan Android/iOS). Jika satu akun memiliki
    beberapa role (mis. pimpinan + atasan + personel), login tetap diizinkan karena ada role
    pimpinan; kemampuan di dashboard mengikuti **gabungan role** tersebut. Role admin tetap
    melihat Master Data meski juga pimpinan; sembunyikan Master Data hanya untuk pimpinan murni
    (`adalahPimpinanSaja`). Jika ingin pemisahan ketat, gunakan akun terpisah atau tambahkan
    pemilih mode aktif saat login.
22. **Halaman admin dan personel dipisah.** `/personel` hanya menangani akun personel; peran
    admin ditolak. Akun admin dikelola di `/admin` oleh admin global/Polda/Polres saja.
    Admin Polda hanya boleh membuat `admin_satker_polda`; admin Polres hanya
    `admin_satker_polres`.
23. **Zona waktu dibatasi tiga pilihan** (`Asia/Jakarta`, `Asia/Makassar`, `Asia/Jayapura`)
    dan divalidasi di server, bukan hanya di combo box dashboard.
24. **Sabtu setengah hari memakai `satker.jam_pulang_sabtu`.** Bila hari kerja memuat Sabtu
    dan kolom ini terisi (mis. 10:00/12:00), penilaian absensi hari Sabtu memakai jam pulang
    tersebut. Kolom NULL berarti Sabtu memakai jam pulang biasa.
25. **Periode bulan berjalan dibuat otomatis.** `find_or_current` membuat periode bulan ini
    (bobot default 20/20/30/30) bila belum ada. Penutupan **tetap manual** oleh admin global
    karena harus menunggu verifikasi rencana/hasil/absensi selesai.
26. **Periode yang sudah ditutup dapat dibuka kembali oleh admin global.**
    `POST /periode/{id}/buka` mengembalikan status ke `open` dan menyimpan
    `dibuka_kembali_oleh`, `dibuka_kembali_at`, serta `alasan_buka_kembali` agar perubahan
    status dapat diaudit. Jangan membuka kembali tanpa alasan yang jelas.
27. **Kesiapan satker bersifat manual dan per periode.** Admin melihat jumlah personel,
    yang sudah dinilai, dan status siap ditutup. Admin satker hanya dapat menandai satkernya;
    admin Polda/Polres dapat menandai satker dalam cakupannya; admin global melihat semua.
    Saat periode dibuka kembali, seluruh tanda siap direset agar tidak menyesatkan.
28. **Hari libur adalah kalender, bukan hanya status absensi.** `hari_libur` menyimpan
    tanggal + nama + jenis (`nasional`, `cuti_bersama`, `khusus`). `satker_id NULL` berarti
    berlaku semua satker; terisi berarti khusus satker. Tanggal libur aktif otomatis
    dikeluarkan dari penyebut skor absensi. Status absensi `libur_nasional` tetap ada untuk
    data manual/legacy, tetapi penilaian tidak lagi bergantung pada status itu.
29. **Kebijakan lokasi tiruan ditentukan server, bukan klien.** Android mengirim
    `is_mock_suspect` dari `Location.isMock`/`isFromMockProvider`; backend membaca
    `APP__MOCK_LOCATION_POLICY` (`flag` default development, `reject` produksi). Jangan
    memblokir berdasarkan `BuildConfig.DEBUG`/`device_id` karena bisa dipalsukan. Developer
    Options/aplikasi mock terpilih hanya peringatan UI, bukan penolakan. Detail:
    `docs/fake-gps.md`.
30. **Modul kinerja/periode dinonaktifkan dari UI, bukan dihapus.** Aplikasi kini fokus pada
    **absensi kehadiran + strong point**. Menu Kinerja, Penilaian, Print Laporan, Kesiapan,
    dan Periode dihapus dari navigasi dashboard; route lama diarahkan ke `/dashboard`.
    Tabel dan endpoint (`/rencana-kerja`, `/hasil-kerja`, `/output`, `/periode`, `/penilaian`,
    `/laporan`) tetap ada agar data lama tidak hilang. Laporan absensi/strong point memakai
    **rentang tanggal**, bukan periode bulanan. Jangan menambah fitur baru ke modul dorman
    ini tanpa keputusan produk; jangan `DROP TABLE`.
31. **Jam server realtime tanpa socket.** `GET /api/v1/waktu` membaca `service::waktu`
    (termasuk jam palsu) tanpa akses database dan mengembalikan `epoch_ms` + tanggal/jam WITA.
    Klien menghitung `offset = epoch_ms_server − tengah(latensi request)`, lalu berdetak lokal
    tiap detik. Resync tiap 5 menit; saat `palsu=true` resync tiap 15 detik dan epoch fake yang
    tidak berubah tidak menggeser offset (agar jam tetap berdetak). Jangan ganti dengan polling
    per detik, WebSocket, atau SSE: untuk jam, itu membebani server dan baterai tanpa manfaat.
    Sinkronisasi ulang juga dipicu saat tab browser kembali terlihat/fokus.
32. **Rekap kehadiran berbentuk matriks per tanggal.** `GET /api/v1/absensi/matriks`
    mengembalikan satu baris per personel dengan peta tanggal → detail (status, jam, menit telat,
    menit pulang cepat, koordinat, foto). Rentang **maksimal 31 hari** divalidasi di server dan
    klien. **Paginasi server-side:** bila `page` atau `per_page` dikirim (maks. 100; dashboard
    selalu mengirim `page` + `per_page=25`), respons hanya memuat satu halaman personel urut
    pangkat tertinggi lalu nama dengan `meta` `{page, per_page, total, total_pages}` dan filter
    `pangkat` diterapkan di SQL `personel::list`; query absensi/jadwal PH/lepas dinas dibatasi
    `personel_ids` halaman sehingga server tidak memuat seluruh grid. Tanpa `page`/`per_page`
    endpoint tetap mengembalikan seluruh personel (kompatibilitas `tools/uji/api-smoke.js`,
    ekspor PDF, dan klien lama). Jangan mengembalikan matriks penuh ke dashboard untuk cakupan
    ribuan personel: 149 personel × 28 hari saja ±2,1 MB / 4.172 sel dan membuat browser OOM
    saat dirender semua; dengan paginasi 25 baris hanya ±343 KB. Hari strong point memakai jam/koordinat PH (bukan absensi kantor) bila keduanya ada.
    **Filter personel Rekap Kehadiran/Verifikasi/Detail memakai pencarian server-side** via
    `Combobox` mode `onquery` ke `GET /api/v1/personel?q&satker_id&page&per_page` (cakupan
    `scope_filter` sama dengan matriks). Jangan pra-muat daftar personel memakai
    `/personel?per_page=200`: endpoint itu dibatasi 200 per halaman sehingga untuk 11.000+
    personel hanya 200 pertama yang masuk dan dropdown per satker bisa berisi 1 orang.
    **Muat bertahap (infinite scroll):** saat belum ada filter satker/polda/polres, halaman
    100 personel pertama dimuat lalu gulir sampai bawah daftar memanggil halaman berikutnya
    (`page=2, 3, …`) dan menambahkannya ke combobox (`ada_lagi` dihitung dari
    `meta.page * meta.per_page < meta.total`); saat filter satker/polda/polres sudah aktif,
    daftar dimuat sekali (`per_page=200`) tanpa muat bertahap (pencarian `q` tetap ke server).
    Detail per Orang mengambil `GET /personel/{id}` untuk kartu header (pangkat/NRP/satker).
    Alamat pada modal diambil lewat reverse geocode Nominatim di browser (antrean 1 req/detik,
    cache), bukan disimpan di database. Matriks memuat semua personel aktif dalam cakupan,
    ditambah personel nonaktif yang masih punya data. PDF `/absensi/matriks/ekspor` membagi
    tanggal menjadi blok 7 hari per bagian dengan kop/tabel berulang agar tetap terbaca; karena
    bisa panjang saat seluruh satker dipilih, filter satker/personel disarankan untuk cetak.
    Hari kerja efektif tanpa catatan absensi diberi flag `tidak_absen` (TA), termasuk hari
    ini sebelum check-in; hari libur, akhir pekan di luar hari kerja, dan tanggal mendatang
    tidak ditandai. Badge status dan penanda ditampilkan terpisah (mis. **DK TC**), sehingga
    status DK/PH tetap terbaca meski check-out belum ada. TC hanya aktif setelah tanggal
    berganti (toleransi check-out sampai 23.59; Piket/Operasi 25 jam), jadi pada hari
    berjalan check-in tanpa check-out hanya menampilkan status + jam masuk. Hari setelah
    shift piket/operasi yang diakhiri check-out ditandai `lepas_dinas` (LD) dan tidak dihitung
    TA; tanpa check-out hari tersebut tetap TA.
    Jadwal strong point dimuat per sesi (`sesi_strong`): pagi/sore, jam jadwal, realisasi
    check-in/check-out, telat/pulang cepat, serta flag TC/TA per sesi. Jika ada jadwal tetapi
    tidak ada absensi, sel menampilkan PH + TA; jika statusnya Izin/Sakit/Dinas Luar/Cuti,
    status tersebut tetap tampil bersama penanda Jadwal PH.
33. **Rekap Harian memakai ulang matriks satu hari.** Tab **Rekap Harian** memanggil
    `GET /absensi/matriks?dari=<tanggal>&sampai=<tanggal>` (bukan endpoint baru), lalu
    menghitung kartu di klien: Tidak Absen (`tidak_absen`), **Lepas Dinas** (`lepas_dinas`),
    Jadwal PH (`jadwal_strong` dengan rincian Sudah PH dari `ph_absen` dan Belum PH), serta status
    DK/DL/Piket/Operasi/Cuti/Izin/Sakit dari `statusEfektif`. Sub-tab **Peta** memakai data matriks yang sama (koordinat
    check-in), ditambah `GET /titik-dinas` dan `GET /ph/strong-point` dengan filter `satker_id`;
    hanya titik aktif yang digambar, radius memakai `radius_m`, marker personel diwarnai per
    status, dan basemap dapat diganti Jalan/Satelit. Kartu dapat diklik untuk modal daftar
    personel dan tombol **Detail** menuju modal absensi penuh. Jangan menduplikasi query agregat
    di server kecuali kartu perlu dihitung untuk periode yang lebih besar.
34. **Peta dashboard memakai ulang endpoint yang ada.** `PetaDashboard.svelte` di `/dashboard`
    memanggil `/absensi/harian`, `/ph/rekap/harian`, `/titik-dinas`, dan `/ph/strong-point`
    dengan filter tanggal + satker aktif. Marker absensi menyembunyikan baris `ph_hadir` agar
    tidak bertumpuk dengan marker check-in strong point; hanya titik aktif yang digambar.
    Kegagalan endpoint titik/rekap PH diabaikan (peta tetap tampil) supaya dashboard tidak
    ikut gagal saat salah satu layanan bermasalah.
35. **Selfie absensi: deteksi wajah di perangkat, verifikasi identitas belum ada.**
    `com.google.mediapipe:tasks-vision:0.10.35` + `blaze_face_short_range.tflite` di assets;
    `util/Selfie.kt` membetulkan EXIF, mendeteksi wajah, memotong dengan margin, membatasi
    640 px, JPEG kualitas 80 (biasanya ±40–90 KB), lalu base64. Server menolak 422 bila status
    presensi tidak menyertakan `foto_base64`. Native lib sudah 16 KB page-aligned (syarat Play).
    Ini **deteksi**, bukan pencocokan identitas: orang lain masih bisa memakai wajah berbeda
    atau memanggil API langsung. Fase berikutnya: face embedding terhadap selfie acuan +
    liveness, serta wajibkan selfie pada check-in/check-out Strong Point. Detail: `docs/selfie.md`.
36. **Tracking lokasi maksimal sekali per jam.**
    - Tabel `lokasi_personel` (migrasi `0021`) menyimpan titik mentah; `GET /lokasi/terakhir`
      memakai `LEFT JOIN LATERAL` agar seluruh personel aktif tetap tampil walau belum pernah
      mengirim lokasi. Scope memakai `satker_akses` dan hanya atasan/pimpinan/admin.
    - Android: `sync/PelacakLokasi.kt` (WorkManager periodik 1 jam + one-time saat aplikasi
      dibuka/login), prioritas balanced, batas usia titik 30 menit, jeda klien 55 menit,
      penanda `is_mock_suspect`. Worker hanya jalan setelah check-in dan sebelum 17.00 WITA,
      memeriksa `GET /absensi/konteks` (`aksi=checkout` atau `strongTerbuka`). Server juga
      menolak 422 di luar aturan tersebut. Worker berhenti sendiri bila sesi tidak ada atau
      izin `ACCESS_BACKGROUND_LOCATION` belum diberikan.
    - Izin latar belakang adalah **sensitive permission** Play Store: deklarasi Location
      permissions, video, Data safety, dan kebijakan privasi wajib diperbarui. Pengguna lama
      dapat mengaktifkannya lewat Profil → Tracking Lokasi.
    - **Refresh token Android diserialkan dengan `Mutex` di `data/Api.kt`.** Dua worker yang
      berjalan bersamaan sempat berebut refresh token (satu sukses, satu 401) sehingga tracking
      gagal; `segarkan(tokenLama)` juga memakai token baru hasil refresh worker lain.
    - Dashboard: `/tracking` (menu Absensi → Tracking Personel) berisi peta Leaflet, penanda
      hijau ≤2 jam/kuning ≤24 jam/abu-abu lebih lama, tabel lokasi terakhir, filter satker, dan
      auto-refresh 60 detik. Detail + batasan: `docs/tracking.md`.
    - `POST /lokasi` **dikecualikan dari audit middleware** karena frekuensi tinggi; data titik
      tersimpan di `lokasi_personel`. Jangan menambah pengecualian lain tanpa alasan serupa.
37. **Penempatan strong point dapat dihapus dan boleh multi-titik.** `DELETE
    /ph/penempatan/{personel_id}` menghapus semua titik anggota; `DELETE
    /ph/penempatan/{personel_id}/{strong_point_id}` menghapus satu titik; `PUT
    /ph/penempatan/{personel_id}` mengganti seluruh titik secara atomik. Dashboard tab
    **Penempatan Anggota** menampilkan chip titik dan tombol **Ubah/Tempatkan** + **Hapus**.
38. **Matriks akses dashboard dipusatkan di `profilAkses()` (frontend).** Urutannya:
    `admin_sistem`/`admin_polda` = penuh; `admin_satker_polda`/`admin_polres`/
    `admin_satker_polres` = `satker` (master data, jadwal, penempatan, dan titik strong point
    dalam cakupan satkernya, tetapi tanpa dashboard/peta/tracking); pimpinan ber-scope =
    perilaku lama; role `pimpinan` = dashboard (ringkasan card + peta) dan tracking saja;
    atasan = perilaku lama. Jangan menyebar pengecekan role ad-hoc di halaman;
    gunakan helper `profilAkses()`, `bolehAksesPeta()`, dan `halamanBeranda()`. Backend menjaga
    hal yang tidak boleh diakses lewat data mentah: `/dashboard/kehadiran` dan
    `/lokasi/terakhir` menolak admin satker/Polres; `/titik-dinas` dan `/ph/strong-point`
    menolak perubahan/penetapan radius selain oleh `admin_sistem` atau `admin_polda`
    (default 20 m).
39. **Foto wajah personel disimpan terpisah dari avatar.** Tabel `personel_foto_wajah` boleh
    memiliki banyak baris per personel; foto disimpan di `APP__UPLOAD_DIR` dengan prefiks
    `foto-wajah/{personel_id}/`. Semua admin dalam cakupan personel boleh list/upload/hapus
    lewat `/personel/{id}/foto-wajah`; personel juga boleh mengelola **foto wajahnya sendiri**
    lewat `/foto-wajah` (GET/POST) dan `DELETE /foto-wajah/{foto_id}` (helper bersama di
    `routes/foto_wajah.rs`; batas 5 MB/foto, 10/unggah, 20 total). Unggah dari Profil (kamera
    atau galeri) wajib mendeteksi wajah dan memotong persegi ke area wajah di perangkat
    (`personel/src/lib/wajah.ts`, `util/FotoWajah.kt`, `FotoWajahProcessor` iOS) sebelum
    dikirim. **Foto pertama yang diunggah** (`created_at ASC, id ASC`, helper
    `personel_foto::pertama_path`) dipakai sebagai foto profil/avatar di semua platform;
    `GET /auth/foto/{id}` memprioritaskannya lalu fallback ke `personel.foto_path` lama.
    UI unggah foto profil manual sudah dihapus; `POST /auth/foto` dipertahankan sebagai
    endpoint legacy untuk kompatibilitas aplikasi lama. Berkas disajikan
    `/api/v1/files/{key}` dengan cek pemilik/cakupan (pemilik selalu boleh, personel lain 403).
    Sejak integrasi face match (keputusan 53), foto referensi yang lolos validasi sidecar
    menjadi acuan pencocokan identitas selfie; namun face match tetap bukan anti-spoofing.
40. **QR titik dinas + titik apel, scan dulu untuk Dinas Kantor.** Kode 12 karakter
diturunkan dari bagian acak UUID (`kode_titik`), sehingga stabil tanpa kolom tambahan. Cetak
kartu ada di dashboard (Titik Dinas dan Titik Apel). Android memakai **ZXing embedded** dan
menempatkan halaman Scan QR **sebelum** Lokasi/Selfie hanya saat status `dinas_kantor`
(check-in maupun check-out). Web personel memakai urutan **pilih status → Scan QR → Lokasi GPS
→ Selfie → Kirim**: status checkout/selesai ditentukan `GET /absensi/konteks`, kamera belakang
lewat `getUserMedia`, deteksi `BarcodeDetector` bila tersedia dengan fallback dinamis `jsqr`, dan
input kode manual 12 karakter. QR dinas harus cocok dengan titik dinas
terdekat; QR apel dicari lewat `GET /titik-apel/kode/{kode}` dan hanya diterima saat check-in.
Titik apel global (`titik_apel`) memakai radius sendiri (default **20 m**), check-out tetap di
titik dinas, dan absensi apel tetap berstatus `dinas_kantor` dengan penanda `via_apel`. Server
memvalidasi kode bila dikirim; mode offline dan klien lama tanpa kode tetap diterima agar
antrean/rollout tidak macet. Strong point tidak memakai QR.
41. **Jam buka absensi dan strong point diatur terpisah oleh superuser.** Tabel singleton
`pengaturan_absensi` (migrasi `0029`) menyimpan `menit_buka_absensi` dan
`menit_buka_strong_point` (default 30, rentang 0–240). `GET/PUT /pengaturan/jam-buka`
hanya untuk `admin_sistem` (akun `superuser`); UI ada di menu **Pengaturan → Jam Buka
Absensi** (`/jam-buka`). Nilai berlaku di `POST /absensi` (`jam_masuk −
menit_buka_absensi`), `POST /ph/absensi` (`jam_mulai − menit_buka_strong_point`), dan
`GET /absensi/konteks` (`buka_kantor` serta `bisa_masuk`). Jangan hardcode 30 menit lagi
di route; klien Android/iOS/web cukup membaca `buka_kantor`/`bisa_masuk` dari server.
42. **Pendidikan, Piket berdurasi/bebas, dan Lepas Dinas.** `status_kehadiran` mendapat
nilai `pendidikan` dan `lepas_dinas` (migrasi `0030`, terpisah karena PostgreSQL tidak
mengizinkan nilai enum baru dipakai di transaksi yang sama); `absensi.piket_jenis`
enum `delapan_jam|dua_belas_jam|dua_puluh_empat_jam|bebas` (migrasi `0031`, baris piket
lama diisi `dua_puluh_empat_jam`); `personel.sedang_pendidikan` (migrasi `0032`,
default false) hanya diubah admin lewat `PATCH /personel/{id}`.
    - `pendidikan` (hanya bila `personel.sedang_pendidikan=true`) dan `lepas_dinas`:
      cukup check-in + selfie, tanpa GPS/radius, sekali per hari, dihitung hadir dan bukan
      TA; skor penilaian 100 bila check-in tercatat.
    - Piket 8/12/24 jam: check-in wajib radius dan menyertakan `piket_jenis`; check-out
      diterima sampai durasi + 1 jam (9/13/25 jam). Lewat batas itu catatan dianggap tidak
      terbuka sehingga scan berikutnya menjadi check-in baru. Check-out lebih cepat tetap
      diterima dan dihitung pulang cepat terhadap durasi piket. Klien lama tanpa
      `piket_jenis` dianggap Piket 24 jam.
    - Piket `bebas`: check-in saja (tanpa radius, tidak membuka check-out), maksimal sekali
      per hari; personel tetap boleh check-in status lain atau piket berdurasi pada hari
      yang sama.
    - Check-out lintas hari tetap memakai tanggal check-in; tanggal check-out otomatis
      ditandai **lepas dinas** di matriks dan personel tetap boleh check-in status lain di
      hari tersebut. Jangan menambah aturan lepas dinas manual di route.
    - `GET /absensi/konteks` mengembalikan `piket_jenis_terkunci` dan `boleh_pendidikan`;
      Android, web personel, dan iOS menampilkan wizard piket (8/12/24 jam, bebas, lepas
      dinas) setelah memilih Piket/Shift, dan semuanya wajib selfie.
43. **Alih status Dinas Kantor → Dinas Luar (DK → DL) — LEGACY/data lama.** Alur ini sudah
digantikan oleh keputusan #46 (check-out Dinas Kantor di luar kantor, `tugas_luar`). Dulu,
saat catatan `dinas_kantor` masih terbuka, `POST /absensi` dengan `status_kehadiran=dinas_luar`
diperlakukan sebagai alih status (bukan check-out DK): server menutup segmen Dinas Kantor
(baris `pulang` pada grup lama, tanpa cek radius, `perlu_verifikasi=false`) lalu membuat
check-in Dinas Luar baru (grup baru, selfie + GPS, tanpa radius) dalam satu transaksi
(`repo::absensi::insert_alih`, kini dihapus). `alih_dari` (`dinas_kantor`) pada
`AbsensiHarianDto`/`MatriksHariDto` dan label PDF **DK→DL** dipertahankan hanya agar data lama
tetap terbaca; jangan membuat alur/tombol baru yang mengarah ke DK→DL. `GET /absensi/hari-ini`
untuk data lama mengembalikan segmen terakhir (masuk DL) dan pasangan pulang pada grup yang
sama; Android dan web personel wajib memakai nilai server itu saat tersedia dan **tidak**
fallback mengambil baris `pulang` Dinas Kantor dari riwayat.
44. **Active liveness tahap 1: tantangan `kedip_tengok` di perangkat.** Klien mengirim metadata
`liveness_passed`, `liveness_challenge`, `liveness_skor` pada `POST /absensi` (opsional;
klien lama/offline tanpa metadata tetap diterima dengan `liveness_passed=null` dan
`perlu_verifikasi=false`). Server memvalidasi `liveness_challenge` ≤ 40 karakter dan
`liveness_skor` 0..1 (di luar itu 422), menyimpannya di kolom `absensi.liveness_*`
(migrasi `0033`), dan menandai `perlu_verifikasi=true` bila `liveness_passed=false`
(termasuk fallback unggah foto web dengan `challenge=unggah_file`). Tantangan seragam:
kedip (tutup lalu buka) → tengok ke satu sisi → tengok ke sisi sebaliknya; tombol foto
baru aktif setelah lulus. Landmark: Android MediaPipe Face Landmarker
(`face_landmarker.task`, ±3,7 MB di assets, `tasks-vision:0.10.35`), iOS Vision
`VNDetectFaceLandmarksRequest`, web personel `@mediapipe/tasks-vision` WASM
(`personel/static/mediapipe/` ±17,5 MB: `vision_wasm_internal.{js,wasm}` + model). Ambang
seragam: Android/web rasio mata < 0,16 tertutup / > 0,22 terbuka; iOS adaptif terhadap
median 9 sampel terakhir (< 60% median tertutup, > 80% median terbuka); tengok Android/web
offset hidung–pipi > 0,08, iOS yaw Vision ±0,30 rad dengan fallback offset hidung 0,06;
wajah ≥ 14% bingkai dan di area tengah. Matriks harian membawa
`liveness_passed` agregat (captured_at terbaru); dashboard menampilkan badge lulus/gagal.
Strong Point web personel, Android, dan iOS kini mewajibkan selfie dengan liveness yang sama
dan mengirim `liveness_passed/challenge/skor` pada `POST /ph/absensi` (disimpan di
`absensi_ph`, migrasi `0038`, dan cermin `absensi`; `liveness_passed=false` menandai
`perlu_verifikasi`). Android memakai `KameraSelfieScreen` + `Selfie.proses` (termasuk jalur
PH di `AbsensiScreen`); iOS menyimpan `HasilLiveness` dari `SelfieCameraView` lalu
meneruskannya ke request dan antrean offline. Klien lama/antrean offline tanpa metadata tetap diterima pada mode longgar default. Mode ketat
opsional per lingkungan: `APP__ABSENSI_REQUIRE_LIVENESS=true` mewajibkan metadata liveness
lulus (`liveness_passed=true` + `liveness_challenge` tidak kosong) untuk status absensi yang
wajib selfie, dan `APP__STRONG_POINT_REQUIRE_LIVENESS=true` mewajibkan selfie + metadata
liveness lulus untuk check-in/check-out Strong Point; pelanggaran ditolak HTTP 422. Keduanya
default `false` (kompatibel aplikasi lama); aktifkan di staging/produksi setelah aplikasi
Android/iOS baru tersebar. Android lolos `:app:compileProduksiDebugKotlin`; iOS belum dapat
dikompilasi di Windows (kode + unit test diperbarui; uji kamera fisik belum).
45. **Dua lingkungan build: produksi dan staging (Android + iOS).** Produksi memakai
`https://absensi.jagradewata.id/api/v1/`; staging memakai
`https://absensi-staging.vinrul.my.id/api/v1/`. Android memakai product flavor
`produksi`/`staging` (`android/app/build.gradle.kts`): aplikasi staging ber-applicationId
`id.jagradewata.siapbali.staging`, nama **SIAP Bali Staging**
(`src/staging/res/values/strings.xml`), dan dapat terpasang berdampingan dengan produksi.
`BuildConfig.ALAMAT_SERVER` diisi per flavor; `Api.kt` memilih `ALAMAT_DEBUG` saat debug dan
`ALAMAT_SERVER` saat release. Debug produksi default `10.0.2.2`, debug staging default
server staging; keduanya dapat ditimpa `-PalamatDebug`. Skrip: `android\build-release.bat`
(produksi: `assembleProduksiRelease` + `bundleProduksiRelease`) dan
`android\build-staging.bat` (`assembleStagingRelease`). iOS memakai xcconfig:
`Shared.xcconfig` (produksi), `Release.xcconfig` (produksi), `Staging.xcconfig` (staging),
`Debug.xcconfig` (staging); `Info.plist` memakai `$(APP_DISPLAY_NAME)`. Build configuration
`Staging` (tipe release) di `project.yml` memakai bundle ID
`id.jagradewata.siapbali.staging` dan scheme `SiapBaliStaging`; scheme `SiapBaliVps` memakai
config `Release` agar UI test VPS tetap ke produksi. Skrip di macOS: `ios/build-release.sh`
(archive + IPA produksi) dan `ios/build-staging.sh` (archive + IPA staging) yang menjalankan
`xcodegen generate` lalu memverifikasi `API_HOST`, bundle ID, dan nama di Info.plist arsip.
`project.pbxproj` di Windows tidak diedit manual — jalankan `xcodegen generate` di Mac
setelah menarik perubahan. Untuk upload TestFlight staging perlu App ID/app record terpisah
untuk bundle ID `.staging`.
46. **Check-out Dinas Kantor di luar kantor (tugas luar).** Menggantikan alih DK → DL (#43).
Saat catatan `dinas_kantor` masih terbuka, `POST /absensi` dengan `checkout_luar=true` (atau
`status_kehadiran=dinas_luar` dari klien lama) dicatat sebagai **check-out Dinas Kantor di
luar kantor** dalam satu siklus: `status_kehadiran` tetap `dinas_kantor`, `jenis=pulang`,
`tugas_luar=true` (kolom baru migrasi `0034_absensi_tugas_luar.sql`), tanpa cek radius dan
tanpa QR, tetapi tetap wajib GPS + selfie dan harus pada hari yang sama (sebelum tengah
malam); tidak membuat sesi/check-out kedua. `checkout_luar=true` tanpa check-in DK terbuka
ditolak 422. `GET /absensi/konteks` mengembalikan `bisa_checkout_luar=true` selama DK
terbuka dengan `status_terkunci=dinas_kantor` (alias lama `bisa_alih_dinas_luar` tetap ada
dengan nilai sama). Android, web personel, dan iOS menampilkan kartu **Check-out di Luar
Kantor?** yang mengirim `checkout_luar=true` tanpa `kode_titik`/`kode_apel`; antrean offline
menyimpan flag tersebut. DTO `AbsensiDto`, `AbsensiHarianDto`, `MatriksHariDto` memuat
`tugas_luar` (agregat `bool_or` pada rekap harian/matriks). `insert_alih` dihapus; `alih_dari`
dan label DK→DL hanya untuk data lama. Laporan PDF matriks menambah badge **TL**; dashboard
menampilkan jam pulang + badge **Tugas Luar** (sel matriks **TL** dengan legenda) dan
tidak menampilkan badge "Luar"/luar radius untuk tugas luar; web personel menampilkan
**Tugas luar** di Beranda dan Riwayat. `perlu_verifikasi` tidak diisi untuk check-out tugas
luar (kebijakan saat ini; bila nanti perlu ditandai, ubah di route, bukan di klien). iOS
sudah dikompilasi di macOS 21 Des 2026 (uji perangkat belum).
47. **Lanjutan setelah check-out strong point pagi (DK / Dinas Luar / Selesai).** Setelah
check-out strong point **pagi** (`sesi=pagi` atau jadwal lama tanpa sesi dengan `jam_mulai`
sebelum 12.00), `POST /ph/absensi` menerima `lanjut_status`: `dinas_kantor`, `dinas_luar`,
atau kosong/null = **Selesai** (perilaku lama). Nilai hanya diterima pada check-out sesi
pagi; check-in, check-out sesi sore, nilai selain DK/DL, atau masih ada siklus `absensi`
terbuka ditolak 422. Migrasi `0035_absensi_ph_lanjut.sql` menambah `absensi_ph.lanjut_status`
(CHECK hanya DK/DL/null) dan `absensi.lanjut_dari_ph boolean default false`.
    - **Lanjut Dinas Kantor:** server membuat baris `absensi` `dinas_kantor` `masuk` pada jam
dan lokasi check-out strong point dengan `lanjut_dari_ph=true` (tanpa check-in ulang, tanpa
QR/radius/selfie baru). Personel cukup melakukan check-out Dinas Kantor di akhir hari lewat
`POST /absensi` biasa (QR + radius + selfie bila online; boleh `checkout_luar`).
    - **Lanjut Dinas Luar:** baris `absensi` `dinas_luar` `masuk` pada jam dan lokasi
check-out strong point menjadi awal Dinas Luar; tidak perlu check-in Dinas Luar lagi, cukup
check-out Dinas Luar di akhir tugas (GPS + selfie, sebelum tengah malam).
    - **Selesai:** tidak membuat baris lanjutan; hari berstatus PH seperti sebelumnya.
    - **Sesi sore:** bila di hari yang sama ada jadwal strong point sore, lanjutan berlaku
sampai sebelum sesi sore; check-in sesi sore menutup otomatis siklus lanjutan (`pulang` pada
waktu check-in sore, `lanjut_dari_ph=true`) dan penutupan otomatis ini tidak dihitung pulang
cepat. Idempotensi: retry check-out PH memakai `client_uuid` turunan tetap sehingga baris
lanjutan tidak dibuat dua kali (`ON CONFLICT DO NOTHING`).
    - **Laporan:** `AbsensiDto.lanjut_dari_ph`; `AbsensiHarianDto.lanjut_status`;
`MatriksHariDto.lanjut_status`; `MatriksSesiStrongDto.lanjut_status`; `AbsensiPhDto.lanjut_status`;
`RekapPhHarian.lanjut_status`. DTO harian/matriks memuat `masuk_jam` = check-in paling awal
(PH pagi), `pulang_jam` = check-out final; hari dengan lanjutan dihitung 1 hadir dan status
efektifnya mengikuti status lanjutan. Dashboard/PDF menampilkan **PH → DK** / **PH → DL**
(sel matriks **PH→DK/PH→DL**, legenda PDF); halaman Strong Point dashboard menampilkan
keterangan lanjut. Android, web personel, dan iOS menampilkan tiga pilihan (**Selesai**,
**Lanjut Dinas Kantor**, **Lanjut Dinas Luar**) di konfirmasi check-out strong point pagi;
antrean offline menyimpan `lanjut_status`. iOS belum dikompilasi di Windows.
48. **Kanal absensi diaudit dari sesi login, bukan `device_id`.** Saat login, `client`
(`web`/`android`/`personel_web`/`ios`) disimpan ke `refresh_token.kanal` (migrasi
`0036_kanal_absensi.sql`), dibawa dalam JWT `Claims.kanal` (opsional; token lama tanpa kanal
tetap valid), dan dipertahankan saat refresh. Setiap `POST /absensi` dan `POST /ph/absensi`
menulis `user.kanal()` ke kolom `kanal`; baris turunan (cermin PH, lanjutan PH, tutup lanjutan)
memakai kanal sesi pelaku. Semua kolom `kanal` nullable dan dibatasi CHECK ke empat nilai itu;
data lama tampil tanpa badge. Dashboard memakai komponen `KanalBadge.svelte` + helper
`#lib/kanal` di Rekap Harian, Detail per Orang, Riwayat Absensi, dan Strong Point. Jangan
menurunkan kanal dari `device_id` (nilainya bebas di klien).
49. **Unggah foto wajah self-service memakai helper yang sama dengan admin.**
`routes/foto_wajah.rs` berisi `daftar`, `simpan_unggahan`, dan `hapus_satu`; handler admin di
`routes/personel.rs` memanggil helper tersebut setelah cek cakupan, sedangkan `/foto-wajah`
makai `user.id()` sebagai pemilik dan pengunggah (`created_by`). `DELETE /foto-wajah/{id}`
milik orang lain mengembalikan 404 (bukan 403) agar keberadaan foto tidak bocor. Klien
tidak boleh menyimpan token di luar pola yang ada; gambar diambil lewat endpoint `/files`
ber-bearer (web `apiBlobUrl`, Android `Api.unduh`, iOS `Endpoint.berkas`). iOS belum
dikompilasi di Windows.
50. **Filter `satker_id` lewat `akses::scope_filter` (Polda tanpa Polres).** Jangan memakai
`scope = vec![satker_id]` pada endpoint daftar/rekap/ekspor: helper memeriksa `satker_id`
berada dalam cakupan dasar (403 bila tidak) lalu mengembalikan cakupan `turunan_filter` yang
diiris dengan cakupan aktor. Root **Polres** memakai `subtree(root)` (Polres + satker di
bawahnya), sedangkan root **Polda** hanya Polda itu sendiri + satker yang berinduk langsung
padanya (`level='satker'`); Polres dan satker di bawah Polres tidak ikut. `/personel` juga
memanggil `scope_filter`; `GET /personel?...&tepat_satker=true` tetap exact (form atasan).
`GET /satker` untuk `admin_polda`/`admin_polres` memakai seluruh subtree cakupan (bukan hanya
anak langsung). Dashboard memakai `#lib/satker.ts` (`satkerEfektif`, `opsiSatkerWilayah`,
`personelDalamWilayah`) dan `FilterWilayah.svelte` (satu dropdown Polda/Polres yang mengisi
`poldaId` atau `polresId`, tidak keduanya); `opsiSatkerWilayah` hanya mengembalikan satker
berlevel `satker` yang berinduk langsung pada wilayah terpilih (tanpa Polres/turunannya). Jaga
urutan state `satker_id > polres_id > polda_id` saat membentuk parameter API.
51. **Modul Operasi terpisah dari status absensi `operasi`.** Tabel `operasi` (nama, `tanggal_mulai`,
`tanggal_selesai`, CHECK rentang, soft delete) dan `titik_operasi` (FK `operasi_id` cascade,
koordinat, `radius_m` default 20, `is_active`, soft delete); kode titik diturunkan dari UUID
seperti titik dinas (`SB-OP-xxxx-xxxx-xxxx`). Menghapus operasi ikut soft-delete seluruh
titiknya. Rekap hanya memuat absensi `masuk` berstatus `operasi` dan memasangkan `pulang`
berdasarkan `grup_id` yang sama; titik pembanding selalu titik operasi **aktif** terdekat, dengan
`dalam_radius = jarak <= radius_m`, durasi `pulang_at - masuk_at` (menit). Tanggal rekap harian di
luar rentang operasi mengembalikan `di_luar_rentang=true` dengan data kosong; rekap rentang
mengiris `dari.max(tanggal_mulai)..sampai.min(tanggal_selesai)`. Hak kelola (`/operasi`
POST/PATCH/DELETE, `/titik-operasi`*) hanya `admin_sistem`, `admin_polda`, `admin_polres`; daftar/rekap
(`GET /operasi`, rekap + ekspor) untuk atasan, pimpinan, dan admin. PDF memakai jalur
`service::laporan` + `service::pdf` (Chrome/Edge headless) yang sama dengan rekap lain.
52. **Pengingat push memakai FCM HTTP v1 dari backend, bukan Cloud Functions/Blaze.**
`service/push.rs` membaca service account JSON (`APP__FCM_SERVICE_ACCOUNT_PATH`), membuat
JWT OAuth RS256 dengan `jsonwebtoken`, menyimpan token akses di memori, lalu mengirim
`POST /v1/projects/{project}/messages:send` (payload `notification` + `data`, channel
Android `pengingat`, APNs `sound`, Web Push). Penjadwal `mulai_scheduler` dijalankan dari
`main.rs` hanya bila `APP__PUSH_ENABLED=true` dan konfigurasi lengkap (`APP__PUSH_DRY_RUN=true`
untuk uji tanpa FCM). Jendela waktu = `APP__PUSH_INTERVAL_DETIK` (default 300 detik, minimal
30 detik); target pengingat: PH H-1 pukul 19:00 WITA, PH sepanjang hari pukul 07:00, PH 60
menit sebelum `jam_mulai`, check-in pada `jam_masuk` satker, check-out `max(17:00,
jam_pulang+1 jam)` (Sabtu `jam_pulang_sabtu`), piket 8/12/24 jam saat `captured_at + durasi`.
Idempotensi memakai `INSERT ... ON CONFLICT DO NOTHING` ke `push_terkirim` sebelum kirim;
token `UNREGISTERED`/404/400 registration token dinonaktifkan (`is_active=false`), bukan
dihapus. Project Firebase produksi (`siap-bali-release`) dan staging (`siap-bali-staging`)
wajib terpisah; service account, APNs key, VAPID key, dan token klien tidak boleh dicampur.
Android tidak memakai plugin google-services (agar build `.debug` tetap jalan) melainkan
`FirebaseOptions` dari `BuildConfig.FIREBASE_*` per flavor; `Pengingat.kt` WorkManager
dihapus. iOS memilih `GoogleService-Info.plist` vs `Staging-GoogleService-Info.plist` lewat
`FIREBASE_PLIST_NAME` di xcconfig/Info.plist, entitlements Debug (`development`) dan
Release/Staging (`production`); APNs Push Notifications harus aktif di App ID kedua bundle.
Web personel memilih config Firebase berdasarkan hostname (staging/localhost → staging)
atau `VITE_FIREBASE_PROJECT_ID`; VAPID wajib diisi lewat env `VITE_FCM_VAPID_*` agar token
web terdaftar.
53. **Face match diputuskan di server lewat sidecar InsightFace.** Sidecar Python
(`/opt/absensi-face`, systemd `absensi-face.service`) hanya listen `127.0.0.1:7086` dan
menyediakan `POST /embed` (base64 → wajah terbesar, `det_score`, bbox, embedding 512-d);
jangan menambah location nginx untuk `/embed`. Backend memanggilnya via `service/face.rs`
(`FaceClient`); `Settings::face_model` harus sama dengan `FACE_MODEL` sidecar. Migrasi
`0040_face_match.sql` menambah `personel_wajah_embedding` (FK foto cascade) dan kolom
`face_match_skor/lulus/model/foto_id` di `absensi` + `absensi_ph`. Kebijakan
`APP__FACE_MATCH_POLICY`: `off` melewati face match dan validasi unggah (kompatibel
deployment lama), `flag` menyimpan skor dan menandai `perlu_verifikasi` bila tidak
cocok/ragu/kualitas rendah/tanpa referensi/sidecar mati, `reject` menolak HTTP 422 (sidecar
mati 503). Saat policy aktif, unggah foto referensi (`routes/foto_wajah.rs`) wajib lolos:
tepat satu wajah, `det_score >= APP__FACE_MATCH_MIN_DET_SCORE`, sisi bbox >=
`APP__FACE_MATCH_MIN_FACE_PX`; seluruh batch di-rollback bila satu berkas gagal. Foto lama
tidak boleh di-resize massal — sidecar menangani resize/alignment sendiri; cukup jalankan
`backfill_wajah` (default hanya foto yang belum pernah diproses; `--ditolak` untuk mengulang
foto ditolak, `--ulang` untuk semua foto, `--batas N`, `--dry-run`; aman dihentikan dan
dijalankan ulang). Foto ditolak disimpan berstatus `ditolak` dengan alasan dan perlu unggah
ulang; sidecar mati menghentikan CLI. Untuk 10.000+ foto jalankan bertahap dalam `tmux`/
`nohup` di luar jam sibuk; panduan ada di `docs/face-match.md`. Detail pemasangan, troubleshooting, dan kalibrasi ambang: `docs/face-match.md`.
54. **Mutasi personel: batch/SK dengan tujuan per baris, tanpa persetujuan.** Tabel `mutasi`
(header) + `mutasi_personel` (baris) menyimpan snapshot satker/unit/jabatan/atasan asal dan tujuan
(`satker_tujuan_id` untuk `dalam_polda`, `instansi_tujuan` untuk `keluar_polda`; CHECK memastikan
salah satu terisi sesuai jenis). Satu batch boleh berisi banyak personel dengan tujuan berbeda —
jangan memindahkan tujuan ke header. Tanggal mutasi adalah tanggal penerapan: saat dibuat dengan
tanggal hari ini (`waktu::hari_ini_wita()`), `service/mutasi.rs::buat_mutasi` menjalankan
`terapkan_tx` dalam transaksi yang sama; tanggal mendatang disimpan `terjadwal` dan diterapkan oleh
`mulai_scheduler` (dipanggil dari `main.rs` tanpa bergantung flag push; interval 60 detik, tick awal
5 detik) yang mengunci header `FOR UPDATE SKIP LOCKED`, menerapkan satu batch per transaksi, dan
menandai `gagal` + `alasan_gagal` bila validasi gagal (tanpa apply sebagian). Mutasi keluar Polda
memakai `is_active=false` (bukan `deleted_at`) agar arsipnya tetap tampil di `GET /mutasi/keluar`;
personel keluar dikecualikan dari daftar personel lewat `ListFilter.hanya_aktif`, dari matriks, dan
dari `REKAP_SQL`/`rekap_ph`/`rekap_ph_harian` (jangan menambah `AND p.is_active` di
`repo::personel::list` secara global karena matriks membutuhkan logika historis; pakai flag filter).
`PATCH /personel/{id}` menolak perubahan `satker_id` (kirim 422) dan form dashboard tidak mengirim
`satker_id` saat edit; pindah satker wajib lewat Mutasi Personel. Notifikasi dikirim lewat
`notifikasi::kirim_tx` di dalam transaksi. Riwayat absensi/penilaian tidak diubah.
55. **Allowlist akses web personel lewat saklar env + tabel.** Login/refresh/request kanal
`personel_web` diperiksa terhadap tabel `akses_web_personel` (migrasi `0043`) hanya bila
`APP__WEB_PERSONEL_ALLOWLIST_ENABLED=true` (default `false` agar rollout aman). Allowlist
beridentitas `personel_id` (bukan username) dan hanya baris `aktif=true`, `berlaku_sampai`
kosong atau ≥ hari ini (WITA), personel `is_active`, `jenis_akun='personel'`, dan belum
terhapus yang boleh lolos; keputusan dipusatkan di `service::akses::web_personel_diizinkan`
+ `PESAN_WEB_PERSONEL_DITOLAK` (HTTP 403). Semua endpoint `/pengaturan/akses-web-personel*`
memakai `user.require_admin_global()` (`admin_sistem`); halaman dashboard `/akses-web-personel`
hanya tampil dan dapat dibuka untuk `admin_sistem`. Menonaktifkan entri (`PATCH aktif=false`)
atau menghapusnya mencabut refresh token `kanal='personel_web'` (hapus dalam satu
transaksi), dan `AuthUser` extractor menolak token kanal web personel yang tidak lagi ada di
allowlist sehingga pencabutan berlaku segera. `tambah` bersifat upsert (entri nonaktif
diaktifkan kembali); impor massal menerima maks. 1000 NRP dan mengembalikan
`ditambahkan`/`sudah_ada`/`tidak_ditemukan`/`ditolak`. Jangan menaruh allowlist di env atau
menurunkan identitas dari `username`; env hanya saklar on/off. Android/iOS/dashboard tidak dicek.
56. **Gerbang versi minimum aplikasi: kebijakan per platform+kanal, saklar env, HTTP 426.**
Tabel `versi_aplikasi` (migrasi `0044_versi_aplikasi.sql`) menyimpan `android/play`,
`android/apk`, `ios/appstore` dengan `min_version_code <= latest_version_code`, `aktif`, dan
metadata `diubah_oleh/updated_at`. Saklar global `APP__VERSION_GATE_ENABLED` (default `false`)
dibaca `Settings`; penolakan 426 efektif hanya bila saklar `true` DAN baris kanal `aktif`.
Perbandingan hanya memakai `version_code` integer (bukan nama versi). Identitas klien dibaca dari
header `X-App-Platform/X-App-Channel/X-App-Version-Code/X-App-Version-Name`; bila header tidak
ada, middleware memakai klaim JWT (`app_*` atau `kanal` android/ios) dan menganggap versi `0`.
Sesi dashboard (`kanal=web`) dan web personel (`kanal=personel_web`) serta request tanpa header
TIDAK pernah dicek agar dashboard tidak terkunci. `/auth/login` dikecualikan di middleware tetapi
diperiksa di handler login karena aplikasi lama hanya mengirim `client` di body; `/waktu`,
`/aplikasi/versi`, dan `/dev/*` di-allowlist. Login dan refresh menyimpan `app_platform`,
`app_channel`, `app_version_code` ke `refresh_token` + klaim JWT dan rotasi mempertahankannya;
refresh juga menolak 426 memakai fallback data tersimpan/kanal `android`/`ios`. Middleware
didaftarkan di dalam audit (penolakan 426 pada mutasi tercatat) dan di luar rate-limit.
Jangan hardcode angka versi di kode backend; superuser mengubahnya lewat dashboard. Seed migrasi
(7/1.5.0, 3/1.0.2) dan `seed --reset` harus tetap mengisi tiga kanal (tabel ikut ter-TRUNCATE
CASCADE dari personel). Unggah APK dashboard (`POST /pengaturan/versi-aplikasi/upload-apk`, field
multipart `file`/`apk`, maks. 128 MB, magic ZIP/APK) menyimpan berkas di `[APP__UPLOAD_DIR]/apk/`
bernama `<uuid>-<nama-aman>.apk`, menghitung SHA-256/ukuran, dan mengembalikan `apk_url` relatif
`/api/v1/aplikasi/apk/<nama>` yang disajikan publik (allowlist middleware versi). Route unggah
memakai `DefaultBodyLimit` 129 MB dan batas luar `RequestBodyLimitLayer` 129 MB; route API lain
tetap 64 MB. `apk_url` manual tetap boleh `https://`; klien Android me-resolve path relatif lewat
`Api.urlAbsolut`. Nginx VPS wajib `client_max_body_size 130m`.

73. **Robot Absensi adalah aplikasi web terpisah (`robot/`) dengan backend sendiri di dalam API.**
Login hanya untuk `admin_sistem` memakai kanal `robot`; cookie refresh-nya terpisah
(`kinerja_robot_refresh`) agar tidak menimpa sesi dashboard, dan refresh robot mengirim
`{ client: "robot" }`. Penjadwal (`service/robot.rs`) membuat rencana di `robot_aksi` untuk
hari ini (WITA), mengecek hari kerja + `hari_libur`, lalu mengeksekusi saat `rencana_at`
terlewati. Dinas Kantor memilih jam acak dalam rentang anggota dan menghindari menit yang
sama dengan absensi sebelumnya; lokasi diacak di dalam radius `titik_dinas` kantor satker
(menghindari lokasi sama); foto referensi acak + variasi gambar (`image` crate) sehingga
foto tiap hari berbeda; metadata liveness/face match diisi acak yang lulus. Bila ada
`robot_jadwal` pada tanggal tersebut, Dinas Kantor tidak dibuat: PH membuat/menautkan
`jadwal_ph` + `absensi_ph` + cermin `absensi` (check-in 10–15 menit sebelum, check-out
10–15 menit sesudah, lokasi acak di radius strong point), Operasi memakai jam & lokasi
jadwal, Dinas Luar memakai jam check-in/out & koordinat lokasi jadwal (dua baris `absensi`
status `dinas_luar`, tidak dibatasi radius), Izin/Cuti/Sakit satu baris masuk. Semua absensi robot memakai `kanal` pengaturan
anggota (`android`/`ios`, migrasi `0046_robot_kanal_absensi.sql`) agar tidak tampak sebagai
robot di laporan dashboard; `device_id='robot'` dipertahankan sebagai penanda internal
pasangan check-in/out dan tidak diekspos di DTO/laporan. Absensi bisa diedit/dihapus lewat
`/robot/absensi` hanya untuk anggota daftar robot; edit/hapus absensi PH disinkronkan ke
`absensi_ph`. Status PH / Strong Point dapat ditambahkan manual di Kelola Absensi dengan titik
strong point dari `penempatan_ph` anggota (membuat/menautkan `jadwal_ph` + `jadwal_ph_personel`,
menulis `absensi_ph` + cermin `absensi`); daftar absensi PH memuat `strong_point_id`/
`strong_point_nama`. Penjadwal tidak double absen: sebelum membuat dan sebelum mengeksekusi
rencana, `ada_absensi_manual_tanggal` memeriksa absensi manual/Kelola Absensi yang tidak tertaut
`robot_aksi` pada tanggal tersebut; bila ada, rencana tidak dibuat atau dilewati (`dilewati`).
Web robot memakai `leaflet` + `@types/leaflet` (`PetaPicker.svelte`, `geocode.ts`) untuk peta
interaktif dan pencarian/reverse alamat Nominatim di form jadwal Operasi dan Kelola Absensi. Penjadwal berjalan otomatis saat backend start/restart (tidak perlu memanggil
`POST /robot/jalankan` di produksi; endpoint hanya pemicu manual). Detail lengkap:
`docs/robot-absensi.md`.

---

## 4. Konvensi kode

**Backend**
- Lapisan: `routes/` (HTTP + validasi ringan) → `repo/` (SQL) → `service/` (aturan bisnis murni).
- Error: `AppError` di `error.rs`; pesan untuk pengguna berbahasa Indonesia, detail internal
  hanya masuk log (`Self::Internal` tidak membocorkan isi).
- Query ke DB selalu lewat `repo/`; route tidak menulis SQL langsung (kecuali agregat dashboard).
- Filter opsional `satker_id` pada endpoint daftar memakai `service::akses::scope_filter`
  (subtree untuk Polres/Satker; Polda + satker langsung untuk Polda; selalu dibatasi cakupan),
  bukan `vec![satker_id]`; `tepat_satker` khusus form atasan tetap exact.
- Respons daftar: `{ data, meta: { page, per_page, total } }`. DTO enum memakai `snake_case`.
- Tanggal/waktu: simpan `timestamptz` (UTC), tampilkan WITA (`service/waktu.rs`).
- Tambah endpoint baru: daftarkan di `routes/<modul>.rs` → `router.rs` → `openapi.json`.

**Dashboard**
- Svelte 5 runes (`$state`, `$derived`, `$props`); event memakai `onclick={...}`.
- Komponen di `src/lib/components`, data & tipe di `src/lib/{api,types.ts}`, sesi di
  `src/lib/stores/session.svelte.ts`.
- Semua panggilan API lewat `#lib/api/client` (auto-refresh 401 sekali).
- Gaya visual: kartu putih, navy `#0b2545`, emas `#d4a017`, teks slate.
- `lib/components/Modal.svelte` mengunci tinggi maksimal pada viewport, membuat header/tombol tutup
  tetap terlihat, dan menggulir isi saja. Tombol aksi diletakkan pada snippet `footer`
  (contoh modal **Buat Rencana Kerja**) agar selalu tampil tanpa perlu menggulir.
- Item sidebar **Absensi Saya** dan **Persetujuan** tidak dimasukkan ke struktur menu baru; halaman
  dan API-nya tetap aktif bila diakses langsung.
- **Sidebar bergrup** dengan submenu yang dapat dilipat (`(app)/+layout.svelte`):
  **Master Data** (Satker & Jam Kerja, Titik Dinas, Titik Apel, Hari Libur, Data Personel);
  **Absensi** (Rekap Kehadiran, Rekap Harian, Detail Rekap, Verifikasi Offline); **Strong Point**
  (Jadwal Strong Point, Rekap Strong Point); **Kinerja** (Rencana Kerja, Hasil Kerja, Output);
  **Laporan** (Penilaian, Print Laporan); **Pengaturan** (Akun Admin, Kesiapan Periode, Periode).
  Grup **Master Data** disembunyikan untuk pimpinan murni dan akses langsung ke
  `/satker`, `/personel`, `/libur`, `/absensi/titik-dinas` dialihkan ke dashboard. Submenu dan tab
  **Verifikasi Offline** juga disembunyikan (`?tab=verifikasi` dialihkan ke rekap). Tombol
  **Buat Rencana**, **Tambah Hasil**, **Tambah Output**, dan **Ajukan** rencana disembunyikan
  untuk pimpinan murni; admin tetap melihatnya.
  Grup otomatis terbuka saat salah satu submenunya aktif; submenu Absensi memakai
  `/absensi/rekap?tab=rekap|detail|verifikasi` dan Strong Point memakai
  `/ph?tab=jadwal|rekap` sehingga sidebar dan tab di halaman tetap sinkron.
- **Ekspor PDF** dashboard: halaman Rencana Kerja, Hasil Kerja, Output, dan **Rekap Absensi** mengirim filter ke
  `GET /{modul}/ekspor` (absensi: `rekap/ekspor`, `verifikasi/ekspor`, `detail/ekspor`) dengan bearer token
  lewat `apiBlob` (`#lib/api/client`), lalu mengunduh blob.
  Backend menyusun HTML lengkap (kop + tabel + footer) via `service/laporan.rs` dan mencetaknya
  dengan `service/pdf.rs` memakai Chrome/Edge `--headless --print-to-pdf`; lokasi browser
  auto-detect atau `APP__CHROME_PATH`.
- **Rekap Absensi** (`/absensi/rekap`) memakai tab lokal tanpa route baru: **Rekap Kehadiran**
  (periode + satker), **Rekap Harian** (satu tanggal + satker, kartu ringkasan), **Verifikasi**
  (periode + satker + personel, aksi Setujui + foto), dan **Detail per Orang** (periode + satker
  + personel wajib). Tiap tab punya filter sendiri dan memuat data saat dibuka. Filter satker dan
  personel memakai `Combobox.svelte` (cari nama/NRP) — jangan diganti `<select>` biasa. Filter
  personel Rekap/Verifikasi/Detail memakai pencarian server-side `onquery` ke `/personel`
  (debounce 250 ms, label terpilih dipertahankan lewat prop `pilihan`; tanpa filter
  satker/polda/polres memuat 100 per halaman dan menambah halaman berikutnya saat daftar
digulir sampai bawah; dengan filter satker/polda/polres sekali muat maks. 200) — jangan
  memuat seluruh personel ke browser. Tab
  Verifikasi/Detail memakai `GET /absensi/harian` (satu baris per personel per tanggal: masuk &
  pulang digabung, `menit_telat` hanya untuk Dinas Kantor), rekap memakai `GET /absensi/rekap`
  yang juga mengembalikan total `menit_telat` per personel, sedangkan **Rekap Kehadiran mode
  Matriks Harian** memakai `GET /absensi/matriks?page&per_page&pangkat` (paginasi server-side,
  halaman hanya dirender untuk personel di halaman itu) dan Rekap Harian memakai
  `GET /absensi/matriks` satu hari lalu menghitung kartu di klien.
  Penyetujuan dari tab Verifikasi mengulang `POST /absensi/{id}/verifikasi` untuk setiap
  `perlu_verifikasi_ids` pada baris tanggal tersebut.
- **Halaman detail** dashboard: `/rencana-kerja/{id}`, `/hasil-kerja/{id}`, dan `/output/{id}`
  memuat data lengkap + lampiran (`apiBlobUrl` → object URL, dibuka di tab baru). Tautan berasal
  dari judul baris tabel maupun tombol **Detail**.

**Web personel (`personel/`)**
- SPA SvelteKit dengan `ssr=false`; `+layout.ts` root, CSS global diimpor dari
  `src/routes/+layout.svelte` (jangan lupa, kalau tidak Tailwind tidak termuat).
- Desain sengaja berbeda dari dashboard: mobile-first, header ringkas, **bottom navigation**
  6 tab (Beranda, Absensi, Rencana, Hasil, Output, Strong), kartu membulat, aksen teal
  `brand-*`, bukan sidebar navy/gold.
- Sesi: access token hanya di memori; refresh memakai **cookie httpOnly** hasil login.
  Backend mengizinkan refresh cookie bila `device_id = "web-personel"` atau role
  admin/pimpinan. `#lib/api/client` memancarkan event `personel:sesi-berakhir` saat refresh
  gagal; layout mendengarkan event itu lalu redirect ke `/login`.
- Wizard izin browser tampil sekali setelah login (`localStorage['personel.izin_selesai']`),
  menjelaskan lokasi, kamera, notifikasi, dan antrean offline.
- Antrean offline: `#lib/offline.ts` (kunci per pengguna). Absensi yang gagal tetap disimpan;
  antrean PH membuang kegagalan permanen 4xx (kecuali 401) seperti Android.
- Absensi: `GET /absensi/hari-ini` menentukan tombol Masuk/Pulang; bila gagal, kedua tombol
  tampil dan mode offline aktif. Status Dinas Kantor/Piket memerlukan radius kecuali offline.
- Strong Point: `#lib/strong.ts` menggabungkan sesi server + antrean; check-in terbuka > 2 jam
  dianggap sesi baru. Dokumentasi foto hanya untuk check-in; check-out tanpa dokumentasi.
- Reverse geocode memakai `https://geocode.vinrul.my.id/reverse` (sama dengan Android).
- Wizard memakai komponen `WizardHeader` (judul, deskripsi, “Langkah X dari Y”, progress bar)
  seperti tampilan wizard Android.
- Foto disimpan sebagai base64 JPEG (kanvas, sisi maks. 1280, kualitas 0.82) agar cocok dengan
  field `foto_base64` backend.
- Keterbatasan web dibanding Android: tidak ada WorkManager/notifikasi latar (pengingat hanya
  dapat dibuat saat tab aktif, belum diimplementasikan), dan alamat server mengikuti origin
  aplikasi (proxy `/api`), jadi tidak ada pengaturan alamat server.

**Android**
- Satu `KinerjaViewModel` menangani semua state & pemanggilan repo; layar Compose hanya
  memanggil method VM.
- Navigasi: bottom bar 6 tab (Beranda, Absensi, Rencana, Hasil, Output, Strong Point) + Profil
  lewat ikon di top bar (tanpa Navigation-Compose). Tab **Nilai** tetap diringkas di Beranda;
  `NilaiScreen` masih ada di kode dan dapat diaktifkan kembali.
- **Persetujuan di Android** (`ui/PersetujuanScreen.kt`) dibuka dari kartu **Persetujuan Rencana**
  di Beranda atau tombol **Tinjau Persetujuan** pada tab Rencana (tanpa tab terpisah).
  Daftar `GET /rencana-kerja/persetujuan` hanya memuat bawahan langsung berstatus `diajukan`,
  dilengkapi dialog detail rincian + lampiran, lalu keputusan Setujui / Minta Revisi / Tolak
  lewat `POST /rencana-kerja/{id}/keputusan`. Catatan wajib saat meminta revisi.
- **Dual role**: tab Rencana memakai filter `personel_id` milik akun yang login, sedangkan tombol
  persetujuan menampilkan bawahan langsung. Dengan begitu akun seperti `000100` tetap dapat
  mengajukan rencana ke `000002` sekaligus memutuskan rencana `85000001`. Pimpinan yang ditunjuk
  sebagai `atasan_id` juga boleh memutuskan (gate backend + menu dashboard diperluas).
- **Penampil lampiran** (`ui/LihatLampiran.kt`): unduh biner lewat `Api.unduh`/`GET /lampiran/raw`
  dengan bearer token, lalu render PDF memakai `PdfRenderer` (maks. 10 halaman) atau tampilkan
  gambar dengan pinch-zoom. Dipakai dari detail persetujuan dan daftar lampiran wizard.
- **Detail rencana** (`DialogDetailRencana`) dapat dibuka dari setiap kartu Rencana, termasuk
  status `disetujui`/`diajukan`/`ditolak` lewat **Lihat Detail Rencana**, serta dari
  draft/revisi lewat **Lihat Detail**.
- **Wizard rencana kerja** (`ui/WizardRencana.kt`): langkah jenis → dasar tugas → rincian kegiatan
  (bisa banyak entri, lihat `rencana_tahapan`) → lampiran multi-berkas. Tombol **Simpan Draf**
  (`ajukan=false`) dan **Ajukan ke Atasan** (`ajukan=true`); lampiran diunggah setelah rencana
  tersimpan karena `POST /lampiran` membutuhkan `owner_id`.
- **Mode ubah** dipakai untuk status `draft`/`perlu_revisi`: detail dimuat lewat
  `GET /rencana-kerja/{id}`, wizard terisi otomatis (termasuk catatan atasan), lalu
  `PATCH /rencana-kerja/{id}` mengganti rincian kegiatan dalam satu transaksi. Tombol
  **Simpan Perubahan** dan **Ajukan Ulang ke Atasan**. Lampiran lama dapat dihapus (dihapus saat
  simpan) dan berkas baru ditambahkan.
- **Wizard hasil kerja** (`ui/WizardHasil.kt`): langkah pilih rencana disetujui → realisasi
  (uraian, slider progres 0–100 dengan default 100%, jumlah realisasi, kendala, tanggal lewat
  kalender) → bukti multi-berkas. **Simpan Draf** menyimpan `ajukan=false`; **Kirim ke Atasan**
  mengunggah bukti lalu `POST /hasil-kerja/{id}/ajukan`. Mode ubah tersedia untuk
  `draft`/`perlu_revisi`.
- **Verifikasi hasil kerja** (`ui/VerifikasiHasilScreen.kt`): daftar bawahan langsung berstatus
  `diajukan`, dialog detail + lampiran, keputusan **Terverifikasi** (skor kualitas lewat slider
  0–100, default 85) atau **Perlu Revisi** (catatan wajib). Dibuka dari kartu Beranda atau tab Hasil.
- **Wizard output** (`ui/WizardOutput.kt`): langkah pilih hasil kerja `terverifikasi` → data output
  (8 jenis, judul, uraian, tanggal, URL untuk `link_sistem`) → berkas bukti. Sama seperti hasil,
  draf disimpan lebih dulu (`ajukan=false`), berkas diunggah, lalu diajukan; jika unggahan gagal
  status tetap draf agar dapat diperbaiki. Hanya `GET /output/{id}` yang mengembalikan `lampiran`.
- **Verifikasi output** (`ui/VerifikasiOutputScreen.kt`): daftar `dalam_verifikasi` dari bawahan
  langsung, detail + lampiran, keputusan **Disetujui (Valid)** dengan skor kesesuaian & keabsahan
  (slider 0–100, default 90/92) atau **Kembalikan dan Revisi** dengan catatan wajib. Kelengkapan
  dihitung server dari berkas/URL.
- **Detail output** (`ui/DetailOutput.kt`) menampilkan status, jenis, tanggal, uraian, tautan,
  komponen nilai, catatan atasan, dan lampiran yang dapat dibuka di penampil internal.
- Status output `draft` ditambahkan lewat migrasi `0014`; seed menyediakan contoh draft, dalam
  verifikasi, perlu revisi, dan disetujui untuk akun demo.
- **Profil & Pengaturan** (`ui/ProfilScreen.kt`): avatar bulat dari `GET /auth/foto/{id}`
  (dimuat ke `vm.fotoProfil`, mengikuti foto wajah pertama), **Edit Profil** (nama, pangkat lewat combobox 22 tingkat Polri + 17 pangkat ASN + 4 golongan PPPK terendah→tertinggi,
  jabatan, telepon, email via `PATCH /auth/profile`), **Foto Wajah** (kamera/galeri + deteksi & crop wajah), dan **Ganti Password**
  (`POST /auth/change-password`). Tiap kolom password punya ikon mata tampil/sembunyi (`IkonMata`,
  tanpa dependensi tambahan). Satker/NRP/peran tetap hanya admin. Ganti password memicu
  `bersihkanDataSesi()` sehingga aplikasi kembali ke layar login. Unggah foto profil manual sudah dihapus.
- **Avatar di Beranda** memakai komponen bersama `FotoProfil` dan hanya digambar bila foto berhasil
  dimuat (`tampilkanInisial = false`); tanpa foto, salam langsung dimulai dari teks.
- **Profil dashboard** (`(app)/profil/+page.svelte`): avatar memakai komponen bersama
  `Avatar.svelte` dengan versi global `avatarVersi` di store sesi; tidak ada unggah foto profil.
  Ganti password lewat `POST /auth/change-password`. `apiBlobUrl('auth/foto/{id}')` dipetakan ke
  `/api/v1/auth/foto/{id}`. Ganti password mencabut seluruh sesi → panggil `logout()` lalu
  `goto('/login?ubah=password')`; jangan hanya menampilkan pesan sukses. Web personel memakai pola
  yang sama: avatar global (`avatarVersi`/`segarkanAvatar`) disegarkan setelah unggah/hapus foto wajah.
- Semua tanggal memakai `FieldTanggal` + `DatePickerDialog` Material 3 (tidak ada input tanggal manual).
- Satu pengajuan wizard = satu baris `rencana_kerja`; rincian kegiatan disimpan sebagai
  `rencana_tahapan` dengan kolom tambahan (migrasi `0013`) agar tetap satu alur persetujuan.
- Filter `/rencana-kerja/persetujuan`: `atasan_id` dan status `diajukan` sekarang digabung dengan
  `AND` (sebelumnya `OR` membuat atasan melihat semua rencana dalam cakupan).
- DTO @Serializable dengan `JsonNamingStrategy.SnakeCase` — jangan menulis `@SerialName` manual.
- Tanggal ISO (`yyyy-MM-dd`), waktu kirim `Instant.now().toString()`.

---

## 5. Peta API (ringkas)

Base `/api/v1`. Semua butuh `Authorization: Bearer` kecuali login/refresh.
Login menerima `username` (admin), `nrp` (personel), dan `client`
(`web`/`android`/`personel_web`/`ios`). Kanal login disimpan pada sesi dan ditulis ke `kanal`
pada setiap absensi/absensi PH; respons `/absensi/harian`, `/absensi/matriks`, dan
`/ph/rekap/harian` memuat `masuk_kanal`/`pulang_kanal` untuk audit dashboard.

```
POST   /auth/login | /auth/refresh | /auth/logout | /auth/change-password
GET    /auth/me          PATCH /auth/profile     POST /auth/foto (legacy)   GET /auth/foto/{id} # avatar
GET|POST /foto-wajah     DELETE /foto-wajah/{foto_id}   # self-service foto wajah (face match)
GET    /foto-wajah/ditolak?q&satker_id&page&per_page=   # admin: foto referensi ditolak + alasan
GET    /satker            POST /satker            GET|PATCH /satker/{id}
GET    /admin             POST /admin             GET|PATCH /admin/{id}   POST /admin/{id}/reset-password
GET    /personel          POST /personel          GET|PATCH /personel/{id}
GET|POST /personel/{id}/roles    POST /personel/{id}/reset-password
GET|POST /personel/{id}/foto-wajah     DELETE /personel/{id}/foto-wajah/{foto_id}
GET|POST /mutasi          GET /mutasi/{id}         POST /mutasi/{id}/batalkan   # superuser & admin Polda
GET    /mutasi/keluar?q&page&per_page=     GET /mutasi/personel/{personel_id}
GET    /titik-dinas       POST /titik-dinas       PATCH|DELETE /titik-dinas/{id}
GET|POST /operasi         PATCH|DELETE /operasi/{id}     # kelola: superuser/admin Polda/admin Polres
GET    /operasi/rekap-harian?operasi_id&tanggal=     GET /operasi/rekap-harian/ekspor?operasi_id&tanggal=
GET    /operasi/rekap?operasi_id&dari&sampai=        GET /operasi/rekap/ekspor?operasi_id&dari&sampai=
GET|POST /titik-operasi?operasi_id=     PATCH|DELETE /titik-operasi/{id}
GET|POST /ph/strong-point?satker_id=   PATCH|DELETE /ph/strong-point/{id}
GET|POST /ph/penempatan?satker_id=        # satu anggota dapat memiliki beberapa titik
PUT    /ph/penempatan/{personel_id}       # ganti seluruh titik anggota
DELETE /ph/penempatan/{personel_id}[/{strong_point_id}]
GET|POST /ph/jadwal?dari&sampai&satker_id= POST /ph/jadwal/salin
GET    /ph/jadwal/status?bulan&satker_id=  # pengingat bulan depan + fallback
GET    /ph/jadwal/saya?dari&sampai=        GET|PUT|DELETE /ph/jadwal/{id}
GET    /ph/jadwal/ekspor?dari&sampai&satker_id=      # PDF tabel jadwal
POST   /ph/absensi        GET /ph/absensi/saya?dari&sampai=   GET /ph/absensi/jadwal/{id}
POST   /ph/absensi/{id}/verifikasi                 GET /ph/rekap?dari&sampai&satker_id=
GET    /ph/rekap/harian?dari&sampai&satker_id=     GET /ph/rekap/harian/ekspor?dari&sampai&satker_id=
GET    /ph/rekap/personel/{id}/ekspor?dari&sampai&satker_id=   GET /ph/rekap/ekspor?dari&sampai&satker_id=      GET /ph/foto?dari&sampai&personel_id=
POST   /absensi           GET  /absensi?dari&sampai&personel_id&perlu_verifikasi   GET /absensi/saya
GET    /absensi/harian?dari&sampai&personel_id&perlu_verifikasi   # masuk+pulang digabung
GET    /absensi/rekap     GET  /absensi/rekap/ekspor      GET /absensi/verifikasi/ekspor
GET    /absensi/detail/ekspor   GET /absensi/titik-terdekat   POST /absensi/{id}/verifikasi
GET    /rencana-kerja     POST /rencana-kerja     GET /rencana-kerja/persetujuan
GET    /rencana-kerja/ekspor?periode_id&satker_id&personel_id&status   # PDF
GET|PATCH /rencana-kerja/{id}     POST /rencana-kerja/{id}/ajukan | /keputusan
GET    /hasil-kerja       POST /hasil-kerja       GET /hasil-kerja/{id}   POST /hasil-kerja/{id}/verifikasi
GET    /hasil-kerja/ekspor?periode_id&satker_id&personel_id&status     # PDF
GET    /output            POST /output            GET|PATCH /output/{id}   GET /output/verifikasi
GET    /output/ekspor?periode_id&satker_id&personel_id&status           # PDF
POST   /output/{id}/ajukan | /verifikasi
POST   /lampiran          GET  /lampiran/raw/{key} DELETE /lampiran/{id}
GET    /periode           POST /periode           PUT /periode/{id}/bobot
POST   /periode/{id}/tutup   POST /periode/{id}/buka
GET    /periode/{id}/kesiapan     POST /periode/{id}/kesiapan/{satker_id}
GET    /libur              POST /libur             PATCH|DELETE /libur/{id}
GET|PUT /pengaturan/jam-buka   # superuser: menit buka absensi & strong point
GET|POST /pengaturan/akses-web-personel    POST /pengaturan/akses-web-personel/impor
PATCH|DELETE /pengaturan/akses-web-personel/{personel_id}   # superuser: allowlist web personel
GET    /aplikasi/versi?platform=&channel=   # publik: kebijakan versi + penegakan_aktif + wajib_update
GET    /aplikasi/apk/{nama}        # publik: unduh APK hasil unggahan dashboard
GET    /pengaturan/versi-aplikasi   PUT /pengaturan/versi-aplikasi/{platform}/{channel}  # superuser
POST   /pengaturan/versi-aplikasi/upload-apk   # superuser: multipart file APK (maks. 128 MB)
GET    /penilaian          POST /penilaian/{periode_id}/hitung      # dorman (UI dinonaktifkan)
GET    /penilaian/personel/{personel_id}          POST /penilaian/{id}/keputusan
GET    /dashboard/{ringkasan,capaian-indikator,tren,sebaran-kategori,rekap}   # dorman
GET    /dashboard/kehadiran?tanggal=&satker_id=    # dipakai UI baru
GET    /laporan/penilaian[?format=csv]
GET    /notifikasi        POST /notifikasi/{id}/baca
GET    /audit             # admin global & admin Polda
GET    /robot/ringkasan   POST /robot/jalankan         # khusus superuser (admin_sistem)
GET|POST /robot/personel  GET /robot/personel/tersedia?q&page&per_page=
GET|PATCH|DELETE /robot/personel/{personel_id}      # atur rentang jam / hapus dari daftar
GET|POST /robot/personel/{personel_id}/foto-wajah    GET|DELETE /robot/foto-wajah/{foto_id}
GET|POST /robot/jadwal?dari&sampai&personel_id       PATCH|DELETE /robot/jadwal/{id}
GET|POST /robot/absensi?personel_id&status&dari&sampai&q&page&per_page=
PATCH|DELETE /robot/absensi/{personel_id}/{grup_id}  # tambah/edit/hapus kelompok absensi robot
GET    /robot/aktivitas?tanggal=&personel_id=&limit=  # log rencana & eksekusi robot
GET    /health            # di luar /api/v1
GET    /docs              # di luar /api/v1
```

---

## 6. Skema database (ringkas)

`satker` (3 level, +`jam_pulang_sabtu`) · `personel` (+`atasan_id`, `jenis_akun`, `username`, `sedang_pendidikan`; kolom `unit`/`email` lama, tidak diisi UI baru) ·
`personel_role` (+`scope_satker_id`) · `refresh_token` (+`kanal` audit) · `titik_dinas` ·
`personel_foto_wajah` (banyak foto wajah per personel; PK `id`) ·
`personel_wajah_embedding` (embedding referensi per foto+model, status siap/ditolak/gagal, FK cascade) ·
`operasi` (nama, `tanggal_mulai`, `tanggal_selesai`, soft delete) · `titik_operasi` (FK
`operasi_id`, koordinat, `radius_m` default 20, `is_active`, soft delete) ·
`absensi` (unik personel+tanggal+jenis, `client_uuid` unik, `piket_jenis` untuk status `piket`, `kanal` audit, `face_match_*`) · `strong_point` (+`satker_id` induk
Polda/Polres) · `penempatan_ph` (unik pasangan `personel_id`+`strong_point_id`) ·
`jadwal_ph` (+`sesi` pagi/sore, `is_arsip`, `disalin_dari_bulan`) ·
`jadwal_ph_personel` · `absensi_ph` (+`menit_telat`, `menit_pulang_cepat`, `lanjut_status`, `kanal` audit, `face_match_*`) · `rencana_kerja` ·
`rencana_tahapan` · `hasil_kerja` · `output` · `lampiran` · `periode` · `bobot_indikator` ·
`periode_satker_kesiapan` · `hari_libur` · `pengaturan_absensi` (singleton: `menit_buka_absensi`,
`menit_buka_strong_point`) · `penilaian` (unik personel+periode) ·
`penilaian_detail` (jsonb komponen) · `notifikasi` · `audit_log` ·
`mutasi` (batch/SK: nomor_sk, tanggal_sk, tanggal_mutasi, status terjadwal/diterapkan/dibatalkan/gagal, dibuat_oleh, diterapkan_at, alasan_gagal) ·
`mutasi_personel` (snapshot asal + tujuan per baris: jenis dalam_polda/keluar_polda, satker/unit/jabatan/atasan asal & tujuan, instansi_tujuan) ·
`akses_web_personel` (allowlist login web personel: PK `personel_id`, `aktif`, `keterangan`, `berlaku_sampai`, `ditambahkan_oleh`, `ditambahkan_at`, `diubah_at`) ·
`versi_aplikasi` (kebijakan versi per `platform` android/ios + `channel` play/apk/appstore: min/latest code & name, `store_url`, `apk_url`, `apk_sha256`, `apk_size_bytes`, `catatan_rilis`, `aktif`, `diubah_oleh`, `updated_at` AS `diubah_at`; kolom `refresh_token.app_platform/app_channel/app_version_code`) ·
`robot_personel` (PK `personel_id`, `aktif`, rentang `jam_masuk_*`/`jam_pulang_*`, `kanal_absensi` android/ios, `dibuat_oleh`) ·
`robot_foto_wajah` (foto referensi robot, path `robot-wajah/…`) ·
`robot_jadwal` (jadwal `ph/operasi/dinas_luar/izin/cuti/sakit` per tanggal, koordinat, `strong_point_id`, `titik_operasi_id`, `jadwal_ph_id`; constraint status diperbarui migrasi `0047_robot_jadwal_dinas_luar.sql`) ·
`robot_aksi` (rencana & log eksekusi unik `personel_id+tanggal+sesi_key`, `rencana_at`, `hasil`, `pesan`, `absensi_id`, `absensi_ph_id`, `data jsonb`; check `kanal` menyertakan `robot`).

`personel.nrp` hanya wajib untuk `jenis_akun='personel'`; `personel.username` hanya wajib
untuk `jenis_akun='admin'` (constraint `personel_identitas_check`).

Migrasi: `backend/migrations/0001_init.sql` … `0044_versi_aplikasi.sql` (penempatan tetap,
fallback bulanan, hapus pola mingguan, pengaturan jam buka `0029`, enum status & piket `0030`/`0031`,
`personel.sedang_pendidikan` `0032`, kolom liveness `0033`, `absensi.tugas_luar` `0034`, kolom lanjutan strong point `0035`, kolom `kanal` audit `0036`,
tabel modul Operasi `0037`, kolom liveness `absensi_ph` `0038`, tabel token push `personel_push_token`
dan log `push_terkirim` `0039`, tabel `personel_wajah_embedding` + kolom `face_match_*` `0040`,
tabel `mutasi` + `mutasi_personel` + enum status/jenis mutasi `0041`, tabel `akses_web_personel` `0043`, tabel `versi_aplikasi` + kolom `refresh_token.app_*` `0044`, tabel Robot Absensi + kanal `robot` `0045`, kanal `robot_personel.kanal_absensi` `0046`, status `dinas_luar` pada jadwal robot `0047`). Status absensi `libur_nasional` menggantikan nama lama
`ph` (nama `ph` sekarang khusus modul PH).
Tambah migrasi baru = file `000N_nama.sql` lalu `sqlx migrate run` + `cargo sqlx prepare` bila
memakai `query!` (saat ini semua runtime query, jadi `.sqlx` belum diperlukan).

---

## 7. Pengujian

| Lapis | Perintah | Cakupan |
|---|---|---|
| Unit | `cd backend; cargo test` | geofence, scoring, deteksi berkas, kanal login (`as_str`/`dari_str`), policy mock GPS, policy face match, cosine & kualitas referensi wajah, validasi liveness, status PDF DK tugas luar, status PDF lanjutan PH→DK/PH→DL, status matriks, format durasi & titik terdekat operasi, normalisasi input mutasi, status kesiapan face per personel, keputusan allowlist web personel, validasi tanggal berlaku & pembersih teks allowlist, enum platform/kanal aplikasi, validasi kebijakan versi + evaluasi wajib_update/penegakan, parsing header & login, validasi `apk_url` unggahan & sanitasi nama APK, allowlist middleware, parse platform/kanal route (91 test) |
| Lint Rust | `cargo clippy --all-targets -- -D warnings` | — |
| API e2e | `bun tools/uji/api-smoke.js` (DB `kinerja_test`, API :8091) | RBAC ber-scope, CRUD satker/personel/admin/titik dinas, kesiapan, libur, **penempatan tetap**, **salin jadwal bulanan**, **status & fallback jadwal bulan sebelumnya**, sesi, check-in telat/pulang cepat, rekap rentang, PDF, jam palsu, mock GPS flag, **jam buka superuser**, **status pendidikan/piket 8/12/24 jam/bebas/lepas dinas**, **check-out Dinas Kantor di luar kantor (tugas luar)**, **metadata liveness**. Catatan: sebagian tanggal masih hardcode `2026-11`/`2026-12` sehingga bisa gagal bila dijalankan di bulan lain; blok check-out luar memakai tanggal tetap `2026-09-10`/`2026-09-09` dan lolos 10/10 lewat skrip sementara pada jam palsu `2026-10-15`; **lanjutan strong point pagi** diuji 21/21 lewat skrip sementara (jam palsu `2026-10-14` s.d. `2026-10-19`, termasuk auto-close sesi sore dan validasi 422) |
| OpenAPI | `bun tools/uji/openapi-check.js` | JSON valid + seluruh `$ref` ada (136 path, 27 schema) |
| **Pembaruan wajib versi aplikasi** | `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test`; `cd dashboard; bun run check; bun run build`; `bun tools/uji/openapi-check.js`; `cd android; .\gradlew.bat :app:compileProduksiDebugKotlin` | 91 test backend lulus (enum platform/kanal, validasi kebijakan, evaluasi wajib_update/penegakan, validasi `apk_url` unggahan & sanitasi nama APK, route); dashboard 0 error + build; OpenAPI 136 path / 27 schema; Android compile debug produksi lulus. Uji e2e API 426 (env on/off, header lama/hilang/baru, kanal aktif=false), RBAC superuser, audit, dan uji perangkat/App Store masih perlu dijalankan; iOS belum dikompilasi di Windows |
| **Allowlist akses web personel** | `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test`; `cd dashboard; bun run check; bun run build`; `bun tools/uji/openapi-check.js` | Unit: `web_personel_allowlist_dihormati_saat_saklar_aktif`, `validasi_berlaku_menolak_tanggal_lampau`, `bersihkan_mengosongkan_teks_spasi`; total 79 test lulus; dashboard 0 error + build; OpenAPI 131 path / 24 schema. Uji e2e login/refresh allowlist (env on/off, RBAC non-superuser 403) masih perlu dijalankan pada DB uji |
| **Modul Mutasi Personel** | `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test`; `cd dashboard; bun run check; bun run build`; `bun tools/uji/openapi-check.js` | 4 unit test normalisasi (minimal 1 personel, duplikat, satker tujuan wajib, instansi tujuan wajib + pembersihan tujuan satker untuk keluar Polda); type-check & build dashboard lulus; OpenAPI 128 path |
| **Face match backend** | `cargo test` (unit) + uji API DB `kinerja_test`/fake sidecar + CLI `backfill_wajah` | Unit: policy `off`/`flag`/`reject`, cosine, kualitas referensi. API `flag` 7/7: unggah valid + embedding `siap`, 2 wajah 422, batch gagal rollback, selfie cocok `face_match_lulus=true`, selfie tidak cocok `perlu_verifikasi=true`, tanpa wajah tersimpan `lulus=false`, PH menyimpan `face_match_*` + cermin absensi. `reject` 6/6: valid 200, mismatch/tanpa wajah 422. SELECT list 5/5. Backfill `--dry-run`, `siap`, `ditolak` (2 wajah), `--ulang` lulus. Sidecar asli diuji terpisah di staging/produksi |
| **Face match dashboard** | `cd dashboard; bun run check; bun run build` + uji API DB uji | Badge face match di semua rekap absensi (matriks, ringkasan, modal detail, Rekap Harian, Verifikasi, Detail per Orang, Riwayat) + rekap Strong Point (ringkasan, matriks harian, detail per personel, Rekap Harian); agregat harian/matriks `face_match_skor` (skor terendah) & `face_match_lulus` (false bila ada gagal); ringkasan `face_match_cocok`/`face_match_gagal`; endpoint `/absensi/harian`, `/absensi/matriks`, `/absensi/rekap`, `/ph/rekap/harian`, `/ph/rekap` diuji 5/5 pada DB uji; modal Detail Absensi Strong Point + sel matriks harian klikabel (`bun run check` 0 error, `bun run build` lulus); peta dashboard/rekap harian menampilkan face match & tombol Detail (`DetailAbsensiHarianModal`, `DetailAbsensiPhModal`; `bun run check` + `bun run build` lulus) |
| Audit kanal & foto wajah | skrip sementara (DB `kinerja_test`, API :8097) | 47 cek lulus: kanal `android`/`ios`/`personel_web` tersimpan di check-in/check-out (termasuk setelah refresh), riwayat/rekap harian/matriks memuat kanal; self-service unggah/daftar/unduh/hapus foto wajah, lintas pengguna 404/403, admin tetap dapat mengelola; skrip dihapus setelah uji |
| **Deteksi & crop foto wajah** | uji browser web personel + compile Android | Web: `bun run check`/`build` lulus; modul `wajah.ts` diuji di Chrome (Face Landmarker IMAGE dimuat dari `/mediapipe`, geometri kotak landmark, kanvas/foto tanpa wajah ditolak dengan pesan). Android: `:app:compileProduksiDebugKotlin` lulus (kamera `KameraFotoWajah.kt` + `FotoWajah.kt`). iOS: `FotoWajahProcessor`, `KameraFotoWajahView`, dan pilihan Kamera/Galeri ditambahkan (belum dikompilasi di Windows) |
| **Modul Operasi** | skrip sementara API + Chrome headless (DB `kinerja_test`, API :8080, Vite :5173) | API: CRUD operasi/titik, check-in/out status operasi jam palsu 08:00–11:30 → durasi 210 menit & dalam radius, rekap harian/rentang + flag luar rentang, PDF valid, personel 403, hapus operasi cascade. UI: grup Operasi terlipat (buka → 4 submenu), tambah operasi, tautan Titik, titik terikat operasi, tambah titik, pilih operasi via Combobox di rekap harian/rentang, tombol Export PDF aktif (10 cek lulus); skrip dihapus setelah uji |
| Periode otomatis | `bun tools/uji/periode-auto-check.js` | Hapus periode DB uji → dashboard memicu pembuatan bulan berjalan |
| Type-check UI | `cd dashboard; bun run check` | 0 error |
| Type-check web personel | `cd personel; bun run check` | 0 error |
| Liveness Strong Point | `cd personel; bun run check; bun run build` + `cd android; .\gradlew.bat :app:compileProduksiDebugKotlin` | Web, Android (`KameraSelfieScreen` + `Selfie.proses`, termasuk jalur PH di `AbsensiScreen`), dan iOS (`SelfieCameraView` + `HasilLiveness`) memakai tantangan `kedip_tengok` untuk check-in/check-out dan mengirim `liveness_*`; web fallback unggah ditandai perlu verifikasi; `POST /ph/absensi` menyimpan metadata (migrasi `0038`) dan cek validasi skor 0..1. iOS belum dikompilasi di Windows |
| Build UI | `bun run build` | SPA statis |
| Push FCM | `cargo test`; uji API dry-run + jam palsu (`POST /dev/waktu`, `POST /dev/push/jalankan`); `bun run check`/`build` personel; `gradlew :app:compileProduksiDebugKotlin` + `:app:compileStagingDebugKotlin` | 68 test backend; endpoint token, checkin, ph_h1, ph_60, checkout, piket_8, idempotensi, hapus token lulus via API + DB uji; web personel check/build lulus; Android kedua flavor debug kompilasi lulus. iOS belum dikompilasi di Windows; uji FCM iOS di iPhone fisik (APNs) dan web di HTTPS + VAPID key |
| Android | `.\gradlew.bat :app:assembleProduksiDebug` / `:app:assembleStagingDebug` | APK debug flavor produksi & staging; release diuji dengan `build-release.bat`/`build-staging.bat` |
| Seed VPS | `cargo run --bin seed -- --reset --vps` (DB uji) | 40 personel, penempatan titik tetap, jadwal PH bulan berjalan, absensi & rekap PH sampai hari ini (maks. 19), status rencana/hasil/output lengkap |
| **Robot Absensi** | `cargo fmt --check`; `cargo clippy --all-targets -- -D warnings`; `cargo test`; `cd robot; bun run check; bun run build`; `bun tools/uji/openapi-check.js`; uji API jam palsu | 100 unit test backend (8 test robot: radius lokasi, jam acak/anti-sama, offset PH 10–15 menit, metadata face/liveness, normalisasi/variasi JPEG, konversi WITA, validasi status jadwal termasuk Dinas Luar, validasi kanal android/ios); robot 0 error + build; OpenAPI 148 path / 27 schema; uji API integrasi jadwal Dinas Luar 17 cek lulus (validasi 422 koordinat/jam, tambah/edit/daftar, konflik 409, scheduler membuat rencana masuk & pulang, check-in 09:30 & check-out 14:30 dalam grup sama, lokasi luar radius `dalam_radius=false`, `robot_aksi` berhasil, kanal android; migrasi `0047` diterapkan ke DB uji & demo); smoke UI jadwal Dinas Luar 8 cek lulus (opsi Dinas Luar, label jam, tanpa field titik operasi, peta + geocode, klik peta mengisi lat/lng, simpan lewat UI, tampil di daftar, tanpa error JS); uji API integrasi PH manual + guard anti-double absensi 23 cek lulus (tambah PH koordinat kosong → acak radius strong point, daftar memuat strong point + masuk/pulang, kanal ios, laporan harian, duplikat PH 409, scheduler melewati tanggal dengan PH manual, edit PH ganti titik + jam, tambah DK manual dengan titik dinas → `dalam_radius=true`, guard manual sebelum/sesudah rencana); uji API jam palsu 60 cek lulus (DK 2 hari jam/lokasi/foto berbeda, PH, operasi, CRUD absensi, jadwal); smoke test UI Chrome headless lulus (login superuser, dashboard, anggota, jadwal, absensi, aktivitas, logout); smoke UI fitur Kelola Absensi PH/peta/geocode/guard 20 cek lulus (peta Leaflet tampil, dropdown titik dinas + titik strong point mengisi koordinat, koordinat PH mengikuti penempatan, klik peta masuk/pulang, geocode Nominatim, simpan PH manual lewat UI dan nama strong point tampil di daftar, peta + geocode jadwal Operasi, tanpa error JS); pengujian interaktif CRUD manual lewat UI belum dijalankan (CRUD sudah diuji via API); uji alur Dinas Kantor dengan jam nyata tanpa fake time 14 cek lulus (jam acak dalam rentang 08:00–08:10/08:15–08:20 WITA, lokasi dalam radius 20 m, foto JPEG, metadata liveness/face match); uji kanal absensi android/ios 23 cek lulus (DK dengan kanal ios + check-out berpasangan lewat penanda internal, PH dengan kanal android di `absensi_ph` + cermin `absensi`, tambah absensi manual kanal ios, `/absensi/harian` menampilkan `masuk_kanal`/`pulang_kanal` android/ios, kanal selain android/ios ditolak 422; migrasi `0046` diterapkan ke DB uji & demo); uji pemulihan rencana 13 cek lulus (tanpa foto → tidak ada rencana/gagal; unggah foto → rencana dibuat & check-in dieksekusi; foto dihapus sebelum check-out → gagal; unggah ulang → rencana gagal dihapus & check-out berhasil); smoke test UI Chrome headless + tangkapan layar lulus (login baru, header dua baris dengan jam server WITA 10:52:01, 5 halaman tanpa error/overflow) |

Jangan menjalankan skrip e2e pada `kinerja_db` (data demo untuk uji manual). Skrip men-spawn
API sendiri di port 8091; pastikan tidak ada `kinerja-api.exe` lain yang mengunci `target/debug`.

---

## 8. Jebakan yang sudah ditemui (hemat waktu)

- `npm install` melewati devDependencies karena `NODE_ENV=production` di shell ini → gunakan
  `bun install` (atau `npm install --include=dev`). `bun.exe` hanya ada di Windows.
- `tools/uji/api-smoke.js` masih bergantung tanggal hardcode (`2026-11-01`, `2026-12-01`, dst.)
  yang mengikuti bulan saat seed dijalankan; bila hari sistem sudah berganti bulan, beberapa cek
  lama gagal sebelum mencapai skenario baru. Verifikasi fitur status/piket bisa memakai jam palsu
  pada tanggal tetap (seperti data Oktober 2026 di bagian akhir skrip).
- `sqlx::query_as` menolak `String` dinamis (SqlSafeStr) → SQL harus literal.
- `ALTER TYPE ... ADD VALUE` tidak boleh satu transaksi dengan pemakaian nilai baru → pisahkan
  ke migrasi berbeda (contoh `0003` menambah nilai, `0004` me-rename `ph` → `libur_nasional`).
- Unique constraint lama `personel_role` harus di-drop sebelum indeks `NULLS NOT DISTINCT`;
  jika tidak, peran global + ber-scope bentrok.
- CLI `sqlx` membaca `DATABASE_URL`, bukan `APP__DATABASE_URL`; seed/API membaca `APP__*`.
- DB default `.env.example` bernama `kinerja`, padahal container ini memakai `kinerja_db` dan
  DB uji `kinerja_test`.
- `cargo build` gagal bila `kinerja-api.exe` sedang berjalan → matikan dulu proses API.
- Server yang dijalankan lewat `run_in_background` sering tidak menangkap stdout Rust;
  jalankan `cargo build` lalu `target\debug\kinerja-api.exe` langsung. Proses `nohup ... &`
  mati antar tool call → skrip uji memakai `Bun.spawn`.
- Emulator: `adb shell input text` menggandakan karakter pada input tertentu (mis. `#`) —
  ketik bertahap (`Polri`, `'#'`, `2026`) alih-alih satu string.
- Emulator GPS: `adb emu geo fix <longitude> <latitude>` (urutan longitude dulu), lalu
  `pm grant ... ACCESS_FINE_LOCATION`.
- Emulator: gunakan `-gpu host -cores 4 -memory 4096` agar responsif; fallback ke
  `-gpu swiftshader_indirect` bila emulator crash.
- Signing Android dibaca dari `android/keystore.properties` (gitignored). Jangan menaruh
  password keystore di `build.gradle.kts` atau berkas yang di-commit; `storeFile` harus ada
  saat `assembleRelease`/`bundleRelease`, sedangkan build debug tetap berjalan tanpa berkas itu.
- **Ikon Play Store tidak boleh memakai lambang instansi** (Impersonation policy → Misleading
  Icon). Materi listing memakai `siap_bali_rev.png` (tanpa lambang instansi, teks "Parame"),
  sedangkan APK/dashboard tetap memakai logo pin + centang dan istilah "Personel". Jika reviewer
  masih menolak bentuk perisai/pita, fallback ke `store/play/icon-pin-1024.png`. Jangan membuat
  ulang ikon dari `logo_polda_bali.png` lama. Rilis pertama ditolak dengan versionCode 1; AAB
  diperbaiki memakai versionCode 2.
- `network_security_config.xml` dipisah per build: `src/main` = `cleartextTrafficPermitted=false`
  (release/HTTPS) dan `src/debug` = `true` (emulator HTTP). Jangan membalik keduanya.
- **QR Android hanya untuk Dinas Kantor.** Halaman Scan disisipkan sebelum selfie hanya saat
  status `dinas_kantor`; jangan menambahkan scan ke PH/strong point atau status lain. Kode QR
  harus cocok dengan titik dinas terdekat (dari `/absensi/titik-terdekat`). Server memvalidasi
  kode bila dikirim; mode offline/klien lama tanpa kode tetap diterima.
- **Peta blank di VPS:** layout fullscreen sudah diuji di Chrome headless; bila peta kosong di
  server, periksa (1) `dashboard/build` yang terdeploy benar-benar build terbaru, (2) browser
  klien dapat membuka `https://tile.openstreetmap.org/{z}/{x}/{y}.png` (proxy/CSP/firewall), dan
  (3) badge **Memuat tile peta…** / **Tile peta gagal dimuat** muncul. Blank map adalah gejala
  tile tidak termuat, bukan ukuran kontainer Leaflet.
- Seed `--vps` hanya membuat Polda Bali + Ditreskrimsus dan **tidak** membuat akun Polres
  (`admin_polres`, `000022`, `000023`); jangan mencampurnya dengan database yang sudah berisi
  data development. `--reset` tetap menghapus seluruh data.
- Deploy native: proxy nginx `/files/` harus diarahkan ke `/api/v1/files/` (bukan
  `lampiran/raw/`) agar galeri foto absensi/strong point bekerja.
- Chrome headless di systemd membutuhkan `HOME` yang dapat ditulis (mis. `/var/lib/absensi`)
  dan `ReadWritePaths` yang mencakup folder tersebut; tanpa itu ekspor PDF gagal 500.
- Dengan `ssl_verify_client on`, `curl` langsung ke domain akan ditolak; uji lewat Cloudflare
  (Authenticated Origin Pulls) atau server block diagnostik `optional_no_ca`.
- Postgres 18: jangan mount ke `/var/lib/postgresql/data`.
- SvelteKit 3: `svelte.config.js` yang tersisa akan menggagalkan build (`config_file_unsupported`).
- `asset()` dari `$app/paths` menolak path berawalan `/`; logo dashboard memakai `src` absolut.
- `personel.nrp` kini **nullable** untuk akun admin. Setiap query yang menampilkan personel
  wajib menambahkan `jenis_akun = 'personel'`, jika tidak akun admin ikut muncul.
- Jangan mengisi `nrp` untuk akun admin atau `username` untuk personel;
  constraint `personel_identitas_check` akan menolak.
- Personel tanpa `atasan_id` tidak bisa mengajukan rencana — form tambah personel wajib
  memilih atasan satu satka.
- **Atasan langsung wajib berperan `atasan` atau pimpinan** dan berada di satker yang sama;
  dropdown form personel serta validasi `create/update` menerapkan aturan ini. Opsi dimuat
  lewat pagination `/personel?satker_id=…&tepat_satker=true` (seluruh personel tepat satker,
  tanpa cap 200), bukan cache global 200. Validasi peran hanya dijalankan saat atasan
  ditetapkan/diubah agar data lama tetap bisa disunting.
- Jangan membatasi pilihan satker di form personel ke `level === 'satker'` saja. Admin Polres
  yang cakupannya tidak punya satker anak (mis. Polres Dodik) tetap harus bisa menambah
  personel pada node polres itu sendiri; backend `boleh_kelola_personel` mengizinkan
  `target.id == scope`.
- `seed` sekarang menjalankan migrasi sebelum menulis data; jangan hapus langkah itu —
  nilai enum baru (mis. `status_output='draft'`) gagal disisipkan bila skema DB uji tertinggal.
- Alur output Android sengaja membuat baris `draft` lebih dulu, mengunggah berkas, baru
  `POST /output/{id}/ajukan`. Jangan mengubah urutan ini: jika unggahan gagal, draf tetap dapat
  diperbaiki. Daftar verifikasi atasan hanya memuat `dalam_verifikasi`.
- Emulator: jangan menekan BACK untuk menyembunyikan keyboard bila keyboard sudah tertutup —
  aktivitas ikut tertutup. Pindah field dengan `keyevent 61` (TAB), lalu satu BACK saat keyboard pasti tampil.
- Emulator: foto yang di-`adb push` tidak muncul di pemilih foto Android 14 sampai dipindai:
  `adb shell am broadcast -a android.intent.action.MEDIA_SCANNER_SCAN_FILE -d file:///sdcard/Download/<nama>.png`.
- Foto profil legacy disimpan di `upload_dir/foto/<personel_id>/<uuid>.<ext>` dan `personel.foto_path`
  hanya menyimpan kunci; jangan menaruh biner di database. Avatar saat ini memprioritaskan
  foto wajah pertama di `personel_foto_wajah` (urutan `created_at ASC, id ASC`), baru fallback
  ke `personel.foto_path`.
- **Kanal login `personel_web` baru**; API yang masih berjalan dari biner lama akan menolak
  login web personel dengan 400/422. Jalankan ulang `cargo run` setelah mengubah enum.
- Web personel berjalan di **:5174** (dashboard :5173). Jangan tertukar saat menguji; proxy
  `/api` hanya ada di dev server. Produksi wajib HTTPS agar geolocation/kamera tidak diblokir
  browser (kecuali `localhost`).
- Aplikasi web personel memakai cookie refresh httpOnly dengan penanda `device_id = "web-personel"`.
  Jangan mengubah penanda itu tanpa memperbarui `akses::refresh_cookie_diizinkan`; tanpa penanda,
  refresh cookie untuk role atasan/personel akan ditolak 403.
- `Pesan`/`WizardHeader`/`Sheet` adalah komponen khusus `personel/`; jangan memakai komponen
  dashboard karena gaya dan alias impornya berbeda.
- Ekspor PDF butuh Chrome/Edge terpasang. Di mesin ini `chrome.exe` dan `msedge.exe` terdeteksi;
  bila tidak, set `APP__CHROME_PATH`. Chrome dijalankan dengan profil sementara di folder temp
  dan seluruh berkas sementara dibersihkan setelah PDF terbentuk.
- `kinerja-api.exe` yang sedang berjalan mengunci `target/debug` → matikan dulu sebelum
  `cargo build` (lihat §8).
- **Strong point v2:** `strong_point` dapat dimiliki level Polda/Polres/satker. Bila menambah
  `JOIN satker`, kualifikasi semua kolom (mis. `sp.id`, `sp.nama`) — `id`/`nama` di kedua tabel
  membuat PostgreSQL menolak dengan "column reference is ambiguous".
- `personel.nrp` NULL untuk akun admin; query daftar penempatan/penjadwalan yang menampilkan
  personel wajib menambahkan `jenis_akun = 'personel'`, kalau tidak decoding `nrp: String` gagal 500.
- Rekap PH sengaja dibatasi `sampai = min(sampai_diminta, hari_ini_wita())`; saat menguji dengan
  tanggal masa depan, rekap akan kosong (bukan bug). Gunakan tanggal hari ini/lampau.
- **Fallback jadwal** hanya berjalan untuk bulan yang **sudah berjalan** (`awal_bulan <= awal bulan
  hari ini`). Bulan depan tetap kosong sampai disusun/salin agar admin bisa menyiapkan lebih awal.
  Baris hasil fallback punya `disalin_dari_bulan`; salinan manual tidak diberi tanda.
- `salin_jadwal` memetakan tanggal berdasarkan **hari + urutan minggu**; tanggal ke-5 yang tidak
  ada di bulan tujuan akan dilewati. `timpa=true` hanya menghapus jadwal tanpa absensi.
- `penempatan_ph` unik pada pasangan `(personel_id, strong_point_id)`; satu anggota boleh punya
  beberapa titik. `POST /ph/penempatan` menambah pasangan, `PUT /ph/penempatan/{personel_id}`
  mengganti seluruh titik, dan `DELETE` per anggota/titik melepas penempatan. Jangan menambahkan
  kolom tanggal kembali tanpa memigrasikan semua query/repo.
- **Titik jadwal berasal dari penempatan**: `PersonelJadwalInput.strong_point_id` wajib diisi
  bila anggota punya lebih dari satu titik; bila kosong dan hanya ada satu titik, titik itu
  dipakai otomatis. `create_jadwal`/`update_jadwal` memakai `kelompokkan_titik` dan dapat
  membuat beberapa jadwal (satu per titik) dari satu permintaan.
- **Kandidat anggota jadwal memakai `/ph/penempatan?satker_id=…`**, bukan
  `/personel?satker_id=…`: endpoint personel mengikutkan satker turunan dan dibatasi 200 baris,
  sehingga anggota bisa hilang dari modal jadwal. `/ph/penempatan` mengembalikan personel aktif
  tepat satker itu tanpa cap.
- **Jadwal per anggota** memakai `GET/PUT /ph/jadwal/personel/{id}`. PUT adalah rekonsiliasi
  keadaan akhir satu bulan (bukan create per tanggal) dan **tidak menerima `strong_point_id`**.
  Jangan memakai `POST /ph/jadwal` untuk toggle anggota dan jangan `DELETE /ph/jadwal/{id}` untuk
  melepas satu anggota — delete menghapus seluruh baris dan meng-cascade `absensi_ph`. Jadwal yang
  sudah ber-absensi dikunci.
- **`sesuai_penempatan` (migrasi `0028_jadwal_ph_sesuai_penempatan.sql`)** menandai jadwal hasil
  dialog per anggota. `jadwal_ph.strong_point_id` tetap NOT NULL dan hanya diisi titik penempatan
  pertama sebagai warisan skema; **jangan** memakainya untuk validasi check-in. PUT menolak 422
  bila anggota belum punya penempatan aktif.
- **Validasi check-in memakai `penempatan_ph`**, bukan titik jadwal: `create_absensi_ph`
  mengevaluasi semua titik penempatan lewat `geofence::evaluasi`, memilih titik terdekat, lalu
  menyimpan titik itu ke `absensi_ph.strong_point_id`. Label jadwal sebelum check-in adalah
  "Sesuai penempatan"; rekap/riwayat menampilkan titik aktual. Jangan mengembalikan pembacaan
  `jadwal.strong_point_id` di alur ini.
- Klien Android/iOS memakai `titik_penempatan` dari konteks/jadwal untuk menghitung titik
  penempatan terdekat pada **semua** jadwal; `sesuai_penempatan` hanya menentukan label
  "Sesuai penempatan" sebelum check-in. Web personel tidak memvalidasi radius lokal. Android
  juga memilih titik penempatan terdekat saat memulai `PelacakStrongPoint` setelah check-in.
- `status_jadwal` membaca jadwal **mentah** dan tidak memicu fallback; jangan menambahkan
  `pastikan_jadwal_*` di endpoint status agar peringatan tetap muncul.
- Saat menguji jam palsu, pilih tanggal yang tidak punya absensi seed (mis. 1 November atau
  akhir pekan); seed development mengisi absensi kantor semua hari kerja sampai kemarin.
- **Filter tanggal kolom `timestamptz` wajib memakai zona WITA**, mis.
  `(absensi_ph.captured_at AT TIME ZONE 'Asia/Makassar')::date`. `captured_at::date`
  mengikuti zona UTC PostgreSQL sehingga check-in pukul 00.00–07.59 WITA masuk ke tanggal
  UTC sebelumnya; `/ph/absensi/saya` tidak memuat check-in pagi, lalu iOS mengira sesi
  belum check-in dan tidak menawarkan check-out setelah jam sesi berakhir (Android lolos
  karena `/absensi/konteks` mengecek per `jadwal_ph_id` tanpa filter tanggal).
- **Fake GPS:** `APP__MOCK_LOCATION_POLICY=flag` untuk development agar emulator + Fake GPS
  tetap bisa menguji alur; `reject` untuk produksi. Antrean absensi/PH yang ditolak mock
  dihapus dan dihitung `ditolak`, sedangkan kegagalan lain dipertahankan. `adb emu geo fix`
  bukan mock provider dan cocok untuk jalur normal. Jangan memblokir hanya karena
  Developer Options aktif.
- **Push FCM:** jangan menjalankan `cargo run` dengan biner lama setelah menambah migrasi
  (muncul `VersionMissing`); rebuild dulu. `APP__PUSH_DRY_RUN=true` tidak mengirim ke FCM.
  Jangan mencampur service account/plist/VAPID produksi dengan staging. Token yang gagal
  (`UNREGISTERED`) hanya dinonaktifkan; saat pengguna login ulang di perangkat yang sama,
  `ON CONFLICT (token)` mengaktifkannya kembali dan memindahkan kepemilikan. Pengingat
  lokal WorkManager lama sengaja dihapus — jangan menambah pengingat lokal kedua untuk
  jadwal yang sama. `APP__PUSH_INTERVAL_DETIK` mengatur lebar jendela waktu sekaligus selang
  tick; jangan mengubahnya menjadi sangat besar tanpa memahami bahwa pengingat bisa
  tertunda selama jendela itu. iOS tidak dapat dikompilasi di Windows; perubahan
  `project.yml`/Swift harus dijalankan `xcodegen generate` di Mac.
- **App Store Guideline 5.1.1(iv):** layar penjelasan izin sebelum dialog sistem tidak boleh
  memakai tombol berlabel "Izinkan"/"Allow" (ditolak App Review 28 Des 2026 pada build iOS
  `1.0.2 (3)`). Tombol pemicu dialog izin harus berlabel netral seperti **Lanjut**
  (Continue/Next); status ditolak menampilkan tombol **Buka Pengaturan**. Jangan menambah
  kembali tombol "Izinkan Lokasi"/"Izinkan Kamera"/"Aktifkan Notifikasi" di
  `PermissionWizardView.swift`. `SiapBali.xcodeproj` yang di-commit bisa tertinggal dari
  daftar file Swift; jalankan `xcodegen generate` di `ios/` sebelum build/arsip agar file
  baru (mis. `StatusPembaruan.swift`) ikut terkompilasi.

---

## 9. Backlog berprioritas

**P1 — sebelum go-live**
1. **Jadwalkan backup** di server + uji restore (`deploy/backup.sh`).
2. **Isi titik dinas & jam kerja riil** untuk seluruh satker; uji radius di lapangan.
3. **HTTPS**: pasang sertifikat, set `APP__COOKIE_SECURE=true`, dan
   `cleartextTrafficPermitted=false` di `network_security_config.xml`.
4. **Ganti password default** seluruh akun seed/demo; hapus data demo bila perlu
   (`--reset` membuat ulang).
5. **Uji perangkat nyata** (minimal 1 Android 8 dan 1 Android 13) untuk GPS + kamera.
6. **Uji foreground service strong point di perangkat nyata** (Doze, penghemat baterai OEM,
   izin notifikasi/lokasi) dan isi deklarasi **Foreground service permissions → Location** di
   Play Console sebelum rilis berikutnya.



**P2 — peningkatan kualitas**
6. Audit log menyimpan `before`/`after` untuk entitas kritikal (personel, periode, bobot).
7. Pusat notifikasi + pengingat jadwal strong point di dashboard web.
8. Ekspor CSV rekap PH (JSON + PDF sudah ada).
9. **Uji lapangan strong point**: penempatan tetap, salin jadwal bulanan, fallback, dan toleransi
   jendela sesi (−30/+60 menit).
10. **Bersihkan modul kinerja dorman** (halaman `/rencana-kerja`, `/hasil-kerja`, `/output`,
    `/penilaian`, `/laporan`, `/kesiapan`, `/pengaturan`) bila produk memastikan tidak dipakai;
    API dan tabel sengaja dipertahankan sampai keputusan itu.
11. **Pengingat Android per sesi**: saat ini WorkManager memakai jadwal (satu baris per sesi),
    tetapi label notifikasi belum membedakan pagi/sore secara eksplisit.
12. Ekspor PDF server-side dengan kop & QR verifikasi.
13. Rate limit berbasis Redis bila API di-scale.
14. **Play Integrity** (`APP__PLAY_INTEGRITY_MODE=off|log|enforce`) untuk memastikan APK asli;
    bukan pengganti deteksi koordinat.
15. **Validasi plausibilitas server**: lompatan koordinat, kecepatan tidak wajar, dan jarak/waktu
    antarabsensi.
16. Deteksi lokasi tiruan di web personel tidak tersedia di browser; pertimbangkan kebijakan
    foto wajib + verifikasi atasan.
17. **Retensi `lokasi_personel`**: pemantauan strong point menambah ±2 titik/menit/personel.
    Jadwalkan arsip/hapus (mis. data > 90 hari) atau agregasi agar tabel tidak tumbuh tanpa batas.

**P3 — teknis**
18. Pindahkan antrean offline Android ke Room (butuh KSP) agar query lebih kaya.
19. CI (GitHub Actions self-hosted) untuk `api-smoke.js` + `openapi-check.js`.
20. Utoipa/OpenAPI otomatis sebagai pengganti `openapi.json` manual.
21. Uji beban: 200 personel × 1 bulan, target hitung < 60 detik.
22. Push FCM bila kelak butuh notifikasi daring lintas perangkat.

---

## 10. Cara cepat memverifikasi ulang

```powershell
# 1. siapkan data & server
cd deploy; podman compose up -d db        # atau docker compose
cd ..\backend; cargo run --bin seed -- --reset
cargo build; .\target\debug\kinerja-api.exe   # terminal terpisah

# 2. cek cepat
curl http://127.0.0.1:8080/health
curl -X POST http://127.0.0.1:8080/api/v1/auth/login -H "content-type: application/json" -d '{"username":"superuser","password":"Superuser#2026","client":"web"}'
# buka http://127.0.0.1:8080/docs

# 3. UI
cd ..\dashboard; bun install; bun run dev     # login superuser / Superuser#2026

# 4. uji otomatis pada DB terpisah (kinerja_test)
cd ..; bun tools/uji/api-smoke.js
bun tools/uji/openapi-check.js
```
```

Bila mengubah rumus penilaian: perbarui `backend/src/service/scoring.rs`, **tambah unit test**,
lalu sesuaikan `docs/penilaian.md`. Jangan mengubah `nilai_akhir` tanpa memperbarui kategori dan
`penilaian_detail`.

Bila menambah endpoint: perbarui `openapi.json` dan (bila perlu) dokumentasi di `docs/PRD.md`.

Aplikasi Robot Absensi: lihat `docs/robot-absensi.md`. Verifikasi cepat robot:
`cd robot; bun run check; bun run build` lalu login superuser di http://localhost:5175;
scheduler backend dapat diuji dengan `POST /api/v1/dev/waktu` (development) + `POST /api/v1/robot/jalankan`.
