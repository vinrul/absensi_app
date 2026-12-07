# Paparan SIAP Bali

Dek presentasi 16:9 tentang alur aplikasi SIAP Bali, dari login personel hingga
rekap dan laporan pimpinan. Seluruh tangkapan layar diambil dari aplikasi yang
berjalan pada database demo.

## Isi

| Berkas | Keterangan |
|---|---|
| `index.html` | Dek presentasi mandiri (tanpa internet). Buka di browser. |
| `SIAP-Bali-Paparan.pdf` | Versi PDF, 17 halaman 16:9. |
| `SIAP-Bali-Paparan.pptx` | Versi PowerPoint yang dapat diedit: teks, bentuk, tabel, dan gambar native. |
| `img/` | Tangkapan layar dashboard, ponsel Android, dan logo. |
| `tracking-demo.mp4` | Video demo tracking 32 detik (tautan pada slide 13). |
| `narasi.md` | Poin bicara per slide untuk pemapar. |

## Versi PowerPoint & Canva

- **PowerPoint/LibreOffice:** buka `SIAP-Bali-Paparan.pptx`. Semua slide disusun dari
text box, bentuk, tabel, dan gambar asli — bukan gambar hasil render — sehingga
bisa langsung diubah.
- **Canva:** buat desain baru → **Import file** → unggah `SIAP-Bali-Paparan.pptx`.
Canva mengubah setiap slide menjadi desain yang bisa diedit. Setelah impor,
periksa tabel pada slide 4 dan penempatan teks panjang; font *Segoe UI* dapat
diganti dengan font Canva yang tersedia.
- **Generator:** seluruh isi PPTX dihasilkan oleh `tools/paparan/pptx.mjs`.
Untuk mengubah materi secara massal:

```powershell
cd tools/paparan
bun install
bun run pptx        # menghasilkan docs/paparan/SIAP-Bali-Paparan.pptx
```

## Cara membuka

- Langsung: klik dua kali `index.html`.
- Navigasi: `←` / `→`, spasi, atau tombol di kanan bawah. `Home` / `End` untuk
  lompat ke awal/akhir.
- PDF: `Ctrl+P` di browser, atau gunakan berkas PDF yang sudah tersedia.

## Memperbarui

Tangkapan layar dibuat dengan Chrome headless dan DevTools Protocol:

```powershell
# 1. Jalankan database, API, dan dashboard (lihat docs/HANDOFF.md §2)
# 2. Samakan jam server dengan data demo (opsional, agar dashboard berisi)
cd backend; .\target\debug\fake.exe 04-12-2026 09:30
# 3. Ambil tangkapan layar (butuh dashboard di http://localhost:5173)
cd ..; bun tools/paparan/screenshot.mjs
#    Hanya sebagian: bun tools/paparan/screenshot.mjs dashboard tracking
# 4. Cetak PDF (latar belakang ikut tercetak)
cd ..; bun tools/paparan/pdf.mjs
```

Skrip memakai akun seed `superuser` / `Superuser#2026` dan database demo
`kinerja_paparan`. Data tambahan untuk paparan (24 lokasi tracking dan 4 entri
audit) dibuat oleh `tools/paparan/demo-lokasi.sql` dan `demo-audit.sql`; data
itu hanya ada di database paparan, bukan database pengembangan utama.
