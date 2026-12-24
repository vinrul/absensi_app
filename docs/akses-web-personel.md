# Akses Web Personel Khusus (Allowlist per Personel)

Dokumen rancangan dan catatan implementasi untuk membatasi login **web personel**
(`client=personel_web`) hanya kepada personel tertentu yang didaftarkan oleh
**superuser (`admin_sistem`)**. Tujuan produk: fokuskan personel ke aplikasi Android/iOS;
web personel hanya menjadi kanal fallback, misalnya untuk personel yang memakai perangkat
lama seperti iPhone 7 (maksimal iOS 15.8) yang tidak dapat memasang aplikasi iOS
(target minimum iOS 16.0).

> **Status: sudah diimplementasikan (24 Desember 2026).**
> Backend: migrasi `0043_akses_web_personel.sql`, `repo/akses_web_personel.rs`,
> `routes/akses_web_personel.rs` (`/pengaturan/akses-web-personel*`), penegakan di
> `routes/auth.rs` (login & refresh) dan `auth/extractor.rs`, helper keputusan
> `service/akses.rs`, saklar `APP__WEB_PERSONEL_ALLOWLIST_ENABLED` (default `false`).
> Dashboard: halaman `/akses-web-personel` (menu **Pengaturan → Akses Web Personel**,
> khusus `admin_sistem`). Web personel sudah menampilkan pesan 403 dari API apa adanya
> (pesan seragam `service::akses::PESAN_WEB_PERSONEL_DITOLAK`). Verifikasi:
> `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` **79 lulus**,
> `bun run check` + `bun run build` dashboard, `openapi-check` **131 path / 24 schema**.

## 1. Keputusan rancangan

1. **Allowlist default-deny di server** untuk kanal `personel_web`:
   - Hanya personel aktif yang tercatat di tabel allowlist yang boleh login web personel.
   - Android (`client=android`), iOS (`client=ios`), dan dashboard (`client=web`) tidak
     terpengaruh aturan ini.
2. **Pengelolaan hanya oleh superuser** (`admin_sistem`) melalui halaman dashboard
   khusus dan endpoint `/api/v1/pengaturan/akses-web-personel*`
   (`user.require_admin_global()`). Role `admin_polda` dan role lain ditolak 403 serta
   tidak melihat menu.
3. **Allowlist disimpan di database**, bukan di env atau daftar hardcode. Env hanya
   dipakai sebagai **saklar global on/off** (`APP__WEB_PERSONEL_ALLOWLIST_ENABLED`,
   default `false`) untuk rollout aman.
4. **Identitas allowlist memakai `personel_id` / NRP**, bukan username:
   - Akun `jenis_akun='personel'` login memakai NRP dan tidak memiliki username.
   - `username` hanya dimiliki akun admin, sedangkan web personel menolak akun admin
     (`kanal_login_diizinkan`).
   - Form superuser dapat menerima input NRP lalu mencari `personel_id` yang cocok.
5. **Pencabutan akses berlaku segera**: menghapus/menonaktifkan allowlist mencabut
   refresh token web personel dan request berikutnya ditolak (lihat §4).
6. **Semua mutasi lewat `/api/v1`** sehingga tercatat audit middleware; perubahan
   allowlist sebaiknya juga menyimpan `before/after` di `audit_log`.

## 2. Kondisi saat ini

- `POST /api/v1/auth/login` menerima `client` (`web`/`android`/`personel_web`/`ios`) dan
  `device_id`. Semua akun personel aktif saat ini boleh login dengan
  `client=personel_web` setelah lolos `akses::kanal_login_diizinkan`.
- Web personel (`personel/`) login dengan `device_id: "web-personel"` dan
  `client: "personel_web"`, menyimpan access token di memori dan memakai cookie refresh
  httpOnly.
- `POST /api/v1/auth/refresh` memakai `akses::refresh_cookie_diizinkan(roles, device_id)`:
  `device_id == "web-personel"` atau role dashboard. Belum ada pemeriksaan per personel.
- `AuthUser` (`backend/src/auth/extractor.rs`) sudah membawa `claims.kanal()` sehingga
  kanal sesi dapat diperiksa di request terautentikasi.
- Belum ada tabel allowlist, halaman dashboard, maupun field pengaturan terkait.
- Perangkat lama: iPhone 7 maksimal iOS 15.8; aplikasi native iOS membutuhkan iOS 16.0.
  Kesiapan web personel di Safari iOS 15 tetap perlu diuji (lihat §9).

## 3. Model data usulan

Migrasi baru mis. `0043_akses_web_personel.sql`:

```sql
CREATE TABLE akses_web_personel (
    personel_id      uuid PRIMARY KEY REFERENCES personel (id) ON DELETE CASCADE,
    aktif            boolean NOT NULL DEFAULT true,
    keterangan       text,              -- mis. "iPhone 7, tidak bisa iOS 16"
    berlaku_sampai   date,              -- opsional; NULL = tidak kedaluwarsa
    ditambahkan_oleh uuid REFERENCES personel (id) ON DELETE SET NULL,
    ditambahkan_at   timestamptz NOT NULL DEFAULT now(),
    diubah_at        timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX akses_web_personel_aktif_idx
    ON akses_web_personel (aktif) WHERE aktif;
```

Aturan keanggotaan aktif:

```sql
aktif = true
AND (berlaku_sampai IS NULL OR berlaku_sampai >= tanggal_hari_ini_wita)
AND personel aktif, jenis_akun = 'personel', deleted_at IS NULL
```

Catatan:
- `personel_id` sebagai primary key mencegah duplikat.
- Riwayat penambahan/pencabutan cukup mengandalkan `audit_log`; bila kelak butuh
  riwayat lebih rinci dapat ditambah tabel log terpisah.
- Tidak perlu kolom di tabel `personel` agar logika allowlist tetap terpisah dan aman.

## 4. Penegakan di backend

### 4.1 Login

Di `backend/src/routes/auth.rs::login`, setelah password valid dan `kanal` diketahui:

- Bila `kanal == KanalLogin::PersonelWeb`:
  - Cek apakah `personel.id` ada di allowlist aktif (`repo::akses_web_personel::boleh_login`).
  - Bila tidak → `AppError::Forbidden(
    "Akun ini tidak diizinkan masuk ke web personel. Gunakan aplikasi Android/iOS atau hubungi superuser."
    )`.
- Pemeriksaan allowlist dilakukan **setelah verifikasi password** agar tidak membocorkan
  status akun kepada pihak yang tidak tahu password.
- Akun nonaktif sudah ditolak oleh `personel.is_active`; mutasi keluar/nonaktif otomatis
  tidak bisa login.

### 4.2 Refresh token

Di `backend/src/routes/auth.rs::refresh`:

- Tentukan kanal dari `stored.kanal` (atau `stored.device_id == Some("web-personel")`).
- Bila kanal `personel_web`, cek ulang allowlist aktif.
- Bila sudah tidak diizinkan: cabut refresh token tersebut (`revoke_refresh_token`) dan
  kembalikan `403`.
- Ini memastikan personel yang dihapus dari allowlist tidak dapat memperpanjang sesi.

### 4.3 Request terautentikasi

Di `backend/src/auth/extractor.rs` (`AuthUser::from_request_parts`):

- Bila `claims.kanal() == Some(KanalLogin::PersonelWeb)`, cek allowlist aktif sebelum
  mengembalikan `AuthUser`.
- Bila tidak diizinkan → `AppError::Forbidden` dengan pesan yang sama.
- Dengan cara ini access token yang masih tersisa (TTL ±15 menit) langsung tidak dapat
  dipakai setelah akses dicabut, tanpa menunggu kedaluwarsa.
- Trafik web personel hanya untuk sedikit pengguna, sehingga satu query terindeks per
  request masih wajar. Bila perlu, tambahkan cache singkat (TTL 10–30 detik) yang
  diinvalidasi saat allowlist berubah.

### 4.4 Pencabutan sesi

Saat superuser menonaktifkan/menghapus entri allowlist (atau `berlaku_sampai` lewat):

- Cabut seluruh refresh token milik personel dengan `kanal = 'personel_web'`:

```sql
UPDATE refresh_token
   SET revoked_at = now()
 WHERE personel_id = $1
   AND kanal = 'personel_web'
   AND revoked_at IS NULL;
```

- Jangan mencabut token Android/iOS personel tersebut.

### 4.5 Saklar lingkungan (env)

| Env | Default | Fungsi |
|---|---|---|
| `APP__WEB_PERSONEL_ALLOWLIST_ENABLED` | `false` | Saklar utama penegakan allowlist web personel |

- **`false` (off, mode transisi)**: perilaku lama — semua personel aktif boleh login
  `personel_web`; halaman/endpoint superuser tetap bisa diisi daftar lebih dulu.
- **`true` (on)**: hanya personel di allowlist aktif yang boleh login/refresh/memakai
  sesi web personel. Personel lain mendapat 403.
- Env dibaca lewat `Settings::from_env()`; perubahan env memerlukan restart backend.
- Rekomendasi rollout: isi allowlist terlebih dahulu → set
  `APP__WEB_PERSONEL_ALLOWLIST_ENABLED=true` di `deploy/.env` → restart → verifikasi.
- Kill switch darurat: set kembali `false` lalu restart.
- Variabel ditambahkan ke `Settings` (`web_personel_allowlist_enabled`), `.env.example`,
  `deploy/docker-compose.yml`, dan `docs/deploy-vps.md`.

## 5. Kontrak API usulan (khusus superuser)

Semua endpoint di bawah `/api/v1` dan memakai `user.require_admin_global()`
(`admin_sistem` saja; role lain 403). Mutasi otomatis tercatat audit middleware.

### 5.1 Daftar allowlist

`GET /api/v1/pengaturan/akses-web-personel?q=&page=&per_page=`

Respons 200 (`ListResponse`):

```json
{
  "data": [
    {
      "personel_id": "uuid",
      "nrp": "85010101",
      "nama": "Bripka Contoh",
      "pangkat": "BRIPKA",
      "jabatan": "Bhabinkamtibmas",
      "unit": null,
      "satker_id": "uuid",
      "satker_nama": "Polres Contoh",
      "aktif": true,
      "keterangan": "iPhone 7, tidak bisa iOS 16",
      "berlaku_sampai": "2027-06-30",
      "ditambahkan_oleh": "uuid",
      "ditambahkan_oleh_nama": "Superuser",
      "ditambahkan_at": "2026-12-23T10:00:00Z",
      "diubah_at": "2026-12-23T10:00:00Z",
      "terakhir_login_at": "2026-12-23T09:00:00Z"
    }
  ],
  "meta": { "page": 1, "per_page": 25, "total": 1 }
}
```

Filter `q` mencari NRP, nama, satker, atau keterangan.

### 5.2 Tambah personel ke allowlist

`POST /api/v1/pengaturan/akses-web-personel`

```json
{
  "nrp": "85010101",
  "keterangan": "iPhone 7, tidak bisa iOS 16",
  "berlaku_sampai": "2027-06-30"
}
```

- Alternatif body memakai `personel_id` bila dipilih dari pencarian dashboard.
- Validasi 422: personel tidak ditemukan / bukan `jenis_akun=personel` / sudah dihapus /
  nonaktif; `berlaku_sampai` sebelum hari ini ditolak.
- Bila sudah ada di allowlist: kembalikan 409 atau reaktivasi bila `aktif=false`
  (keputusan implementasi: lebih ramah gunakan `UPSERT` yang mengaktifkan kembali).
- `ditambahkan_oleh` diisi `user.id()`.

### 5.3 Ubah entri

`PATCH /api/v1/pengaturan/akses-web-personel/{personel_id}`

```json
{
  "aktif": true,
  "keterangan": "iPhone 7; diperpanjang",
  "berlaku_sampai": "2028-12-31"
}
```

- Bila `aktif` diubah menjadi `false` atau `berlaku_sampai` diubah menjadi tanggal yang
  sudah lewat, cabut refresh token web personel (§4.4).
- `berlaku_sampai` dapat dikirim `null` untuk menghapus masa berlaku.

### 5.4 Hapus entri

`DELETE /api/v1/pengaturan/akses-web-personel/{personel_id}`

- Hapus baris allowlist dan cabut refresh token web personel.
- Respons `204 No Content` (atau 200 dengan pesan).

### 5.5 Opsional: impor massal NRP

`POST /api/v1/pengaturan/akses-web-personel/impor`

```json
{ "nrp": ["85010101", "85010102"], "keterangan": "Pengguna iPhone 7" }
```

- Mengembalikan ringkasan: berhasil ditambahkan, sudah ada, tidak ditemukan, ditolak
  (akun nonaktif/bukan personel).
- Berguna untuk mendaftarkan banyak personel lama sekaligus.

## 6. Halaman dashboard (khusus superuser)

- Route baru: `/pengaturan/akses-web-personel` (nama menu **Pengaturan → Akses Web
  Personel**).
- Menu hanya untuk role `admin_sistem`; tambahkan guard route di
  `dashboard/src/routes/(app)/+layout.svelte` agar role lain yang membuka URL langsung
  diarahkan keluar. Backend tetap lapisan penolakan utama.
- Isi halaman:
  - Penjelasan singkat: “Hanya personel yang terdaftar di sini yang dapat login ke web
    personel. Personel lain menggunakan aplikasi Android/iOS.”
  - Status saklar env (informasi apakah penegakan aktif; perubahan env tetap lewat
    server).
  - Tabel allowlist: NRP, nama, pangkat, satker, keterangan, berlaku sampai, status
    aktif, ditambahkan oleh/tanggal, terakhir login (opsional), aksi
    **Ubah/Nonaktifkan/Hapus**.
  - Pencarian untuk menambah personel: cari memakai `GET /personel?q=` (hanya personel
    aktif dalam cakupan superuser = semua), tampilkan NRP/nama/pangkat/satker, tombol
    **Tambahkan**; isi opsional keterangan dan masa berlaku.
  - Opsional: area tempel daftar NRP untuk impor massal.
  - Dialog konfirmasi saat mencabut akses: “Sesi web personel personel ini akan langsung
    dihentikan.”
- Semua perubahan memanggil endpoint `/api/v1/pengaturan/akses-web-personel*`; audit
  middleware mencatat aktor dan waktu.

## 7. Alur pengguna

### 7.1 Personel yang diizinkan

1. Personel diarahkan membuka URL web personel (mis. `https://personel.absensi...`).
2. Login NRP + password dengan `client=personel_web`, `device_id=web-personel`.
3. Server memeriksa allowlist aktif → lolos → token + cookie refresh diterbitkan.
4. Sesi berjalan seperti sekarang; refresh/request diperiksa ulang allowlist.

### 7.2 Personel yang tidak diizinkan

1. Login web personel dengan NRP/password benar → server mengembalikan `403`:
   “Akun ini tidak diizinkan masuk ke web personel. Gunakan aplikasi Android/iOS atau
   hubungi superuser.”
2. Halaman login web personel menampilkan pesan tersebut (klien tidak perlu diubah bila
   sudah menampilkan `error.message`; pastikan diuji).
3. Sesi lama yang belum di-refresh/access token masih aktif akan ditolak pada request
   berikutnya setelah allowlist ditegakkan (§4.3).

### 7.3 Android/iOS

- Tidak ada perubahan perilaku; login `client=android`/`client=ios` tidak memeriksa
  allowlist web personel.

## 8. Rollout dan migrasi

1. **Tahap 0 — deploy backend & dashboard** dengan env
   `APP__WEB_PERSONEL_ALLOWLIST_ENABLED=false`. Endpoint dan halaman superuser aktif;
   belum ada penolakan.
2. **Tahap 1 — isi allowlist**:
   - Cari tahu pengguna web personel saat ini dari `refresh_token` aktif
     (`kanal='personel_web' AND revoked_at IS NULL`) dan/atau daftar pengguna iPhone 7
     yang diketahui.
   - Superuser menambahkan NRP mereka ke allowlist (atau impor massal).
3. **Tahap 2 — aktifkan penegakan**: set
   `APP__WEB_PERSONEL_ALLOWLIST_ENABLED=true` di `deploy/.env`, restart backend.
   Verifikasi:
   - Personel di allowlist → login web berhasil.
   - Personel tidak di allowlist → login web 403, tetapi tetap bisa login Android/iOS.
4. **Tahap 3 — pemeliharaan**: saat ada personel baru yang perlu fallback web,
   superuser menambah NRP; saat personel tidak lagi memakai perangkat lama atau mutasi
   keluar, cabut aksesnya.
5. **Kill switch**: bila terjadi kesalahan massal, set env kembali `false` dan restart
   backend.

## 9. Catatan khusus perangkat lama (iPhone 7)

- iPhone 7 tidak mendukung iOS 16 sehingga tidak dapat memasang aplikasi iOS saat ini.
  Web personel adalah fallback yang wajar, tetapi harus diuji langsung di perangkat
  tersebut:
  - Safari iOS 15.8: kompatibilitas CSS Tailwind 4 (`@property`, `color-mix`, `oklch`)
    dan JS SvelteKit 3/Vite 8.
  - Kamera `getUserMedia`, liveness MediaPipe Tasks Vision (WASM/WebGL) di Safari iOS
    15; bila liveness gagal, perlu jalur/desain fallback khusus atau batasan kebijakan.
  - Geolocation + HTTPS, penyimpanan antrean offline (IndexedDB/localStorage), dan
    perilaku PWA saat sinyal lemah.
- Bila hasil uji tidak memadai, pertimbangkan build web yang lebih kompatibel atau
  kebijakan selfie/verifikasi alternatif untuk pengguna perangkat lama. Jangan
  mengandalkan asumsi bahwa web personel otomatis berjalan di iOS 15.

## 10. Implementasi (file & langkah — sudah dikerjakan)

### Backend

- `backend/migrations/0043_akses_web_personel.sql`: tabel `akses_web_personel` + index parsial
  `akses_web_personel_aktif_idx`.
- `backend/src/config.rs`: `web_personel_allowlist_enabled` dari
  `APP__WEB_PERSONEL_ALLOWLIST_ENABLED` (default `false`); diperbarui juga
  `backend/.env.example`, `deploy/.env.example`, `deploy/docker-compose.yml`,
  `docs/deploy-vps.md`.
- `backend/src/repo/akses_web_personel.rs`: `list` (join personel/satker + pencarian +
  pagination), `find_row`, `boleh_login(pool, personel_id, hari_ini)`,
  `sudah_terdaftar`, `tambah` (upsert/reactivate), `ubah`, `cabut_refresh_web`, `hapus`
  (hapus entri + cabut refresh token dalam satu transaksi).
- `backend/src/routes/akses_web_personel.rs`: handler GET/POST/PATCH/DELETE + impor massal
  (`POST /impor`), semua `user.require_admin_global()`; validasi `berlaku_sampai` tidak
  boleh sebelum hari ini, hanya akun personel aktif, dan pencabutan refresh token saat
  `aktif=false`/hapus.
- `backend/src/routes/mod.rs`, `backend/src/router.rs`: nest route
  `/pengaturan/akses-web-personel` (di luar gerbang versi aplikasi dashboard web).
- `backend/src/routes/auth.rs`:
  - `login`: cek allowlist untuk `KanalLogin::PersonelWeb` bila env aktif.
  - `refresh`: cek ulang allowlist untuk sesi `personel_web`; cabut token bila ditolak;
    kanal disimpan saat rotasi token.
- `backend/src/auth/extractor.rs`: cek allowlist untuk `claims.kanal == PersonelWeb`
  bila env aktif (request berikutnya ditolak 403 setelah akses dicabut).
- `backend/src/service/akses.rs`: `PESAN_WEB_PERSONEL_DITOLAK` dan
  `web_personel_diizinkan(saklar_aktif, ada_di_allowlist)` + unit test.
- `backend/src/routes/personel.rs` tidak diubah untuk login; dashboard memakai
  `/personel?q=` yang sudah ada (hanya menampilkan personel aktif karena
  `hanya_aktif=true`).
- `backend/openapi.json`, `docs/PRD.md`, `docs/HANDOFF.md`.

### Dashboard

- `dashboard/src/lib/types.ts`: tipe `AksesWebPersonel` dan `ImporAksesWebPersonelHasil`.
- Route `dashboard/src/routes/(app)/akses-web-personel/+page.svelte`: tabel allowlist,
  pencarian/tambah personel, edit keterangan & berlaku sampai, toggle aktif, hapus dengan
  konfirmasi, impor massal NRP, badge aktif/nonaktif/kedaluwarsa.
- `dashboard/src/routes/(app)/+layout.svelte`: menu **Pengaturan → Akses Web Personel**
  hanya `['admin_sistem']`; guard route agar role lain tidak membuka halaman.

### Web personel

- Halaman login (`personel/src/routes/login/+page.svelte`) sudah menampilkan `err.message`
  dari `ApiError`, sehingga penolakan 403 allowlist tampil dengan pesan yang jelas.
- Uji ulang alur login, refresh cookie, dan logout pada perangkat lama tetap diperlukan.

### Dokumentasi

- Diperbarui: `docs/PRD.md` (aturan kanal login web personel & halaman dashboard),
  `docs/HANDOFF.md` (status, keputusan, peta API, skema, pengujian), `backend/openapi.json`.

## 11. Pengujian yang disiapkan

- Sudah berjalan (otomatis): unit test `service::akses::web_personel_allowlist_dihormati_saat_saklar_aktif`,
  `routes::akses_web_personel::tests::validasi_berlaku_menolak_tanggal_lampau`,
  `bersihkan_mengosongkan_teks_spasi`; `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` 79 lulus; `cd dashboard; bun run check` 0 error + `bun run build`; `openapi-check`
  131 path / 24 schema.
- Masih perlu diuji manual/e2e:
- Backend unit: keputusan allowlist (aktif/nonaktif/kedaluwarsa/env off), validasi
  tambah personel (bukan personel, nonaktif, duplikat), `berlaku_sampai`.
- API:
  - Env off: semua personel aktif bisa login `personel_web` (perilaku lama).
  - Env on: personel di allowlist → login/refresh/request berhasil; personel tidak di
    allowlist → login 403, refresh 403, access token ditolak; login `client=android`/`ios`
    tetap berhasil.
  - Hapus/nonaktifkan allowlist → refresh token web dicabut, request berikutnya 403.
  - `berlaku_sampai` yang sudah lewat → ditolak.
  - RBAC: `admin_sistem` GET/POST/PATCH/DELETE sukses; `admin_polda`/admin satker/
    pimpinan/personel 403; menu hanya tampil untuk superuser.
  - Audit log mencatat mutasi allowlist.
- Dashboard: `bun run check` + `bun run build`; uji UI tambah/cari/hapus allowlist.
- Perangkat lama: uji login + absensi + strong point web personel di iPhone 7/iOS 15
  (Safari), termasuk kamera/liveness dan antrean offline.

## 12. Risiko & hal yang perlu diputuskan

1. **Kesiapan web personel di iOS 15**: Tailwind 4 dan MediaPipe liveness perlu diuji
   nyata; siapkan rencana fallback bila tidak kompatibel.
2. **`client` dapat dipalsukan**: allowlist ini pembatasan operasional/UX, bukan batas
   keamanan keras. Bila butuh jaminan lebih kuat (mis. hanya aplikasi resmi yang boleh
   absen), perlu attestation (Play Integrity/App Attest) di luar lingkup dokumen ini.
3. **Env vs default-deny langsung**: disarankan env `false` dulu agar daftar bisa diisi
   sebelum penegakan; bila langsung dinyalakan, pastikan allowlist sudah lengkap.
4. **Kebijakan masa berlaku**: apakah izin web personel permanen sampai dicabut atau
   perlu `berlaku_sampai` (mis. evaluasi tiap semester). Kolom sudah disiapkan opsional.
5. **Penghapusan/penggantian perangkat**: personel yang sudah punya Android/iOS baru
   sebaiknya dicabut akses web-nya agar kembali fokus ke aplikasi.
