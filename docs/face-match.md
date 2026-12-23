# Face Match — Rencana & Pemasangan Sidecar

Dokumen ini merangkum keputusan arsitektur face match dan panduan memasang
service embedding wajah (sidecar) di VPS staging maupun produksi.

## 1. Keputusan arsitektur

Face match **diputuskan di backend/server**, bukan di client:

- Client Android/iOS/web personel hanya melakukan deteksi wajah, crop 640 px,
  pemeriksaan kualitas, dan active liveness (`kedip_tengok`) seperti yang sudah ada.
- Server menghitung embedding selfie dan membandingkannya dengan embedding foto
  referensi personel (`personel_foto_wajah`).
- Alasan: hasil di client tidak bisa dipercaya (APK/browser bisa dimodifikasi),
  referensi wajah tidak perlu diunduh ke perangkat, dan hasil seragam di semua
  platform.

Model yang dipilih:

| Komponen | Pilihan | Catatan |
|---|---|---|
| Deteksi + landmark | SCRFD-500M (`det_500m.onnx`) | Cepat di CPU; SCRFD-2.5G opsional jika perlu lebih stabil |
| Embedding | ArcFace MobileFaceNet (`w600k_mbf.onnx`), 512-d | Ringan untuk VPS CPU |
| Runtime | ONNX Runtime CPU | Lewat sidecar Python `insightface` |
| Similarity | Cosine similarity embedding ternormalisasi | Ambang awal 0.35–0.50, wajib dikalibrasi dengan data nyata |

> **Lisensi model:** paket pretrained InsightFace (`buffalo_sc`/`buffalo_s`)
> umumnya berlisensi riset/non-komersial. Cek aturan lisensi instansi sebelum
> dipakai di produksi. Alternatif lisensi lebih permisif: SFace (OpenCV Zoo)
> atau GhostFaceNet — tetap verifikasi lisensi bobotnya.

## 2. Arsitektur sidecar

```text
Android / iOS / web personel
        │  selfie_base64 (sudah crop 640 px)
        ▼
Backend Rust (POST /absensi, POST /ph/absensi)
        │  HTTP JSON ke 127.0.0.1:7086/embed
        ▼
Sidecar Python FastAPI + InsightFace (CPU)
        │  SCRFD deteksi + alignment 5-point
        │  ArcFace MobileFaceNet → embedding 512-d
        ▼
Backend Rust
        │  cosine similarity vs embedding referensi
        │  simpan skor & status face match
        ▼
PostgreSQL (embedding referensi, skor absensi)
```

Sidecar **tidak pernah dibuka ke internet**. Ia hanya listen di
`127.0.0.1:7086`; backend Rust di VPS yang sama memanggilnya lewat localhost.

## 3. Pemasangan sidecar (staging & produksi)

Langkah di kedua VPS sama. Jalankan di **staging** dulu untuk uji, lalu ulangi
di **produksi**.

Asumsi: user service backend adalah `absensi` (sesuai `docs/deploy-vps.md`).

### 3.1 Siapkan direktori

```bash
id absensi

sudo mkdir -p /opt/absensi-face /var/lib/absensi-face
sudo chown -R absensi:absensi /opt/absensi-face /var/lib/absensi-face
```

### 3.2 Buat `app.py`

```bash
sudo tee /opt/absensi-face/app.py >/dev/null <<'PY'
import base64
import binascii
import os

import cv2
import numpy as np
from fastapi import FastAPI, HTTPException
from insightface.app import FaceAnalysis
from pydantic import BaseModel

MODEL = os.getenv("FACE_MODEL", "buffalo_sc")
DET_SIZE = int(os.getenv("FACE_DET_SIZE", "640"))
DET_THRESH = float(os.getenv("FACE_DET_THRESH", "0.5"))
MAKS_BYTES = int(os.getenv("FACE_MAX_BYTES", str(10 * 1024 * 1024)))

app = FastAPI(title="SIAP Bali Face Service")
face_app = FaceAnalysis(name=MODEL, providers=["CPUExecutionProvider"])
face_app.prepare(ctx_id=-1, det_size=(DET_SIZE, DET_SIZE), det_thresh=DET_THRESH)


class EmbedRequest(BaseModel):
    image_base64: str


def deteksi_wajah(img):
    """Deteksi wajah; bila gagal, ulangi dengan padding 25% (wajah terlalu
    memenuhi bingkai/close-up sering tidak terdeteksi SCRFD tanpa konteks)."""
    wajah = face_app.get(img)
    if wajah:
        return wajah, 0, 0
    h, w = img.shape[:2]
    dy, dx = h // 4, w // 4
    pad = cv2.copyMakeBorder(
        img, dy, dy, dx, dx, cv2.BORDER_CONSTANT, value=(114, 114, 114)
    )
    return face_app.get(pad), dx, dy


@app.get("/health")
def health():
    return {"status": "ok", "model": MODEL, "det_size": DET_SIZE, "det_thresh": DET_THRESH}


@app.post("/embed")
def embed(req: EmbedRequest):
    teks = req.image_base64.strip()
    if teks.startswith("data:") and "," in teks:
        teks = teks.split(",", 1)[1]
    if not teks:
        raise HTTPException(status_code=422, detail="image_base64 kosong")
    try:
        mentah = base64.b64decode(teks, validate=True)
    except (binascii.Error, ValueError):
        raise HTTPException(status_code=422, detail="base64 tidak valid")
    if len(mentah) > MAKS_BYTES:
        raise HTTPException(status_code=413, detail="gambar terlalu besar")

    img = cv2.imdecode(np.frombuffer(mentah, dtype=np.uint8), cv2.IMREAD_COLOR)
    if img is None:
        raise HTTPException(status_code=422, detail="gambar tidak dapat dibaca")

    wajah, dx, dy = deteksi_wajah(img)
    if not wajah:
        raise HTTPException(status_code=422, detail="wajah tidak terdeteksi")

    def luas(w):
        x1, y1, x2, y2 = w.bbox
        return float((x2 - x1) * (y2 - y1))

    utama = max(wajah, key=luas)
    x1, y1, x2, y2 = [float(v) for v in utama.bbox]
    bbox = [x1 - dx, y1 - dy, x2 - dx, y2 - dy]
    embedding = np.asarray(utama.normed_embedding, dtype=np.float32)
    return {
        "model": MODEL,
        "jumlah_wajah": len(wajah),
        "det_score": float(utama.det_score),
        "bbox": bbox,
        "lebar": int(img.shape[1]),
        "tinggi": int(img.shape[0]),
        "embedding": [float(v) for v in embedding],
    }
PY

sudo chown absensi:absensi /opt/absensi-face/app.py
```

### 3.3 Install venv dan dependensi

```bash
sudo apt-get update
sudo apt-get install -y python3-venv python3-pip python3-dev build-essential libglib2.0-0 libgomp1

sudo -u absensi python3 -m venv /opt/absensi-face/.venv
sudo -u absensi /opt/absensi-face/.venv/bin/pip install --upgrade pip setuptools wheel
sudo -u absensi /opt/absensi-face/.venv/bin/pip install "numpy==2.2.6" "cython==3.0.11"
sudo -u absensi /opt/absensi-face/.venv/bin/pip install \
  "onnxruntime==1.20.1" \
  "opencv-python-headless==4.10.0.84" \
  "fastapi==0.115.6" \
  "uvicorn==0.34.0"
sudo -u absensi /opt/absensi-face/.venv/bin/pip install \
  --no-cache-dir \
  --no-binary=insightface \
  --no-build-isolation \
  "cython==3.0.11" \
  "insightface==0.7.3"
```

Perintah install `insightface` di atas adalah yang sudah terbukti berhasil di
server staging/produksi: build dari source (`--no-binary=insightface`), tanpa
isolasi build (`--no-build-isolation`), dan memakai NumPy yang sama dengan
runtime. Jangan mengganti versi NumPy setelah `insightface` terpasang tanpa
membangun ulang `insightface` — ekstensi Cython-nya harus dikompilasi terhadap
ABI NumPy yang sama. Jika muncul error:

```text
ValueError: numpy.dtype size changed, may indicate binary incompatibility
```

jalankan ulang:

```bash
sudo -u absensi /opt/absensi-face/.venv/bin/pip uninstall -y insightface
sudo -u absensi /opt/absensi-face/.venv/bin/pip install \
  --no-cache-dir \
  --no-binary=insightface \
  --no-build-isolation \
  "cython==3.0.11" \
  "insightface==0.7.3"
```

Lalu cek kestabilan dependensi:

```bash
sudo -u absensi /opt/absensi-face/.venv/bin/pip check
sudo -u absensi /opt/absensi-face/.venv/bin/pip show numpy insightface | grep -E '^(Name|Version):'
```

### 3.4 Unduh model `buffalo_sc`

Model diunduh otomatis ke `~/.insightface/models/buffalo_sc`; `HOME` diarahkan
ke `/var/lib/absensi-face`:

```bash
sudo -u absensi env HOME=/var/lib/absensi-face \
  /opt/absensi-face/.venv/bin/python - <<'PY'
from insightface.app import FaceAnalysis
app = FaceAnalysis(name="buffalo_sc", providers=["CPUExecutionProvider"])
app.prepare(ctx_id=-1, det_size=(640, 640))
print("model siap")
PY

ls -lh /var/lib/absensi-face/.insightface/models/buffalo_sc
```

Jika VPS tidak dapat mengunduh dari GitHub, unduh `buffalo_sc.zip` dari
InsightFace model zoo (rilis `v0.7`) di mesin lain, lalu salin dan ekstrak ke
`/var/lib/absensi-face/.insightface/models/buffalo_sc`.

### 3.5 Buat service systemd

```bash
sudo tee /etc/systemd/system/absensi-face.service >/dev/null <<'EOF'
[Unit]
Description=SIAP Bali Face Embedding Sidecar
After=network.target

[Service]
User=absensi
Group=absensi
WorkingDirectory=/opt/absensi-face
Environment=HOME=/var/lib/absensi-face
Environment=FACE_MODEL=buffalo_sc
Environment=FACE_DET_THRESH=0.5
ExecStart=/opt/absensi-face/.venv/bin/uvicorn app:app --host 127.0.0.1 --port 7086 --workers 1
Restart=always
RestartSec=3
LimitNOFILE=65535

[Install]
WantedBy=multi-user.target
EOF

sudo systemctl daemon-reload
sudo systemctl enable --now absensi-face
sudo systemctl status absensi-face --no-pager
```

### 3.6 Uji health dan embedding

```bash
curl -s http://127.0.0.1:7086/health
```

Harus menghasilkan:

```json
{"status":"ok","model":"buffalo_sc","det_size":640,"det_thresh":0.5}
```

Uji embedding dengan contoh foto wajah:

```bash
python3 - <<'PY'
import base64, json, urllib.request

path = "/path/ke/foto.jpg"  # ganti dengan foto wajah yang ada di VPS
data = base64.b64encode(open(path, "rb").read()).decode()
req = urllib.request.Request(
    "http://127.0.0.1:7086/embed",
    data=json.dumps({"image_base64": data}).encode(),
    headers={"Content-Type": "application/json"},
)
with urllib.request.urlopen(req, timeout=30) as r:
    hasil = json.loads(r.read())
print("wajah:", hasil["jumlah_wajah"], "skor:", round(hasil["det_score"], 4), "dim:", len(hasil["embedding"]))
PY
```

Hasil yang benar: `dim: 512` dan `wajah >= 1`.

Nilai `FACE_DET_THRESH` (default `0.5`) mengatur ambang deteksi SCRFD. Turunkan
ke `0.35` atau `0.3` hanya jika banyak selfie asli ditolak "wajah tidak
terdeteksi"; untuk foto referensi tetap sebaiknya gunakan ambang tinggi dan
periksa `det_score`. Ambang deteksi ini berbeda dengan ambang cosine similarity
face match.

Cek log, port, dan pemakaian memori:

```bash
sudo journalctl -u absensi-face -f
ss -ltnp | grep 7086
ps -o pid,rss,cmd -p $(pgrep -f 'uvicorn app:app')
```

Port harus mendengarkan di `127.0.0.1:7086`, **bukan** `0.0.0.0`. Jangan
menambahkan location nginx ke `/embed`.

### 3.7 Troubleshooting sidecar

**`ValueError: numpy.dtype size changed, may indicate binary incompatibility`**

Ekstensi Cython `insightface` harus dikompilasi terhadap versi NumPy yang sama
dengan runtime. Uninstall lalu build ulang dari source (perintah yang berhasil
di staging/produksi):

```bash
sudo -u absensi /opt/absensi-face/.venv/bin/pip uninstall -y insightface
sudo -u absensi /opt/absensi-face/.venv/bin/pip install \
  --no-cache-dir \
  --no-binary=insightface \
  --no-build-isolation \
  "cython==3.0.11" \
  "insightface==0.7.3"
```

**`can't open/read file` saat tes dengan `cv2.imread` sebagai user `absensi`**

File di `/home/ubuntu/...` biasanya tidak bisa diakses user `absensi` karena
permission direktori home. Salin dulu ke lokasi yang bisa dibaca, mis.
`/tmp/foto.jpg` dengan `chown absensi:absensi`. Ini tidak memengaruhi endpoint
`/embed` karena endpoint menerima base64, bukan path file.

**`422 {"detail":"wajah tidak terdeteksi"}`**

1. Pastikan model dan detektor bekerja dengan wajah standar (`astronaut` dari
   `skimage`):
   ```bash
   sudo -u absensi env HOME=/var/lib/absensi-face \
     /opt/absensi-face/.venv/bin/python - <<'PY'
   import cv2
   from skimage import data
   from insightface.app import FaceAnalysis

   app = FaceAnalysis(name="buffalo_sc", providers=["CPUExecutionProvider"])
   app.prepare(ctx_id=-1, det_size=(640, 640))
   print("models:", list(app.models.keys()))
   img = cv2.cvtColor(data.astronaut(), cv2.COLOR_RGB2BGR)
   faces = app.get(img)
   print("astronaut faces:", len(faces), [round(float(f.det_score), 3) for f in faces])
   PY
   ```
   Hasil benar: `models: ['detection', 'recognition']` dan `astronaut faces: 1`.
2. Jika detektor bekerja tetapi foto tertentu ditolak, cek `det_score` dengan
   ambang rendah:
   ```bash
   sudo -u absensi env HOME=/var/lib/absensi-face \
     /opt/absensi-face/.venv/bin/python - <<'PY'
   import cv2
   from insightface.app import FaceAnalysis

   app = FaceAnalysis(name="buffalo_sc", providers=["CPUExecutionProvider"])
   app.prepare(ctx_id=-1, det_size=(640, 640), det_thresh=0.2)
   img = cv2.imread("/tmp/foto.jpg")
   faces = app.get(img)
   print("jumlah:", len(faces), [round(float(f.det_score), 3) for f in faces])
   PY
   ```
   Jika skor rendah (mis. 0.3–0.45), gambar marginal: gunakan selfie frontal yang
   lebih jelas atau turunkan `FACE_DET_THRESH` (mis. `0.35`/`0.3`) di systemd.
3. **Wajah jelas tetapi terdeteksi 0 pada gambar asli, dan terdeteksi setelah padding**:
   foto terlalu close-up/memenuhi bingkai sehingga SCRFD kekurangan konteks. Pastikan
   `/opt/absensi-face/app.py` memakai versi terbaru yang memiliki fallback
   `deteksi_wajah()` dengan padding 25% (bagian 3.2), lalu restart
   `absensi-face` dan ulangi `backfill_wajah --ditolak`. Contoh hasil uji: foto
   1920×1920 dan 632×632 gagal pada gambar asli, tetapi berhasil dengan skor 0,781
   dan 0,837 setelah padding 25%.
4. Jika `astronaut faces: 0` atau folder model tidak lengkap, unduh ulang model
   seperti langkah 3.4.

## 4. Operasional & tuning

- Mulai dengan `--workers 1`. Naikkan ke 2 hanya jika vCPU ≥ 2 dan hasil
  benchmark menunjukkan antrean.
- Perkiraan beban: 11 ribu personel, ±20–30 ribu selfie/hari; puncak pagi
  07.00–08.00 WIB/WITA bisa beberapa request per detik. Benchmark `/embed`
  di VPS staging sebelum produksi.
- Cara ganti model: ubah `Environment=FACE_MODEL=...` di systemd, unduh model
  baru dengan `FaceAnalysis(name="...")`, lalu restart `absensi-face`.
- Sidecar tidak menyimpan data; foto dan embedding hanya ada di memori proses
  dan diteruskan kembali ke backend.

## 5. Integrasi backend (sudah diimplementasikan)

Face match diputuskan server, memakai sidecar di atas. Implementasi backend:

- Migrasi `backend/migrations/0040_face_match.sql`:
  - tabel `personel_wajah_embedding` (`foto_id` FK `personel_foto_wajah` ON DELETE CASCADE,
    `personel_id`, `model`, `dimensi`, `embedding double precision[]`, `jumlah_wajah`,
    `det_score`, `bbox`, `lebar`, `tinggi`, `status` `siap`/`ditolak`/`gagal`, `alasan`,
    unik `(foto_id, model)`);
  - kolom `face_match_skor`, `face_match_lulus`, `face_match_model`, `face_match_foto_id`
    di `absensi` dan `absensi_ph`.
- `backend/src/service/face.rs`: klien HTTP ke sidecar (`/embed`, timeout 30 detik),
  validasi kualitas foto referensi, cosine similarity, kebijakan `off`/`flag`/`reject`.
- `backend/src/routes/foto_wajah.rs`: saat kebijakan aktif (`flag`/`reject`), setiap unggahan
  foto referensi (self-service maupun admin) divalidasi ke sidecar: **tepat satu wajah**,
  `det_score >= APP__FACE_MATCH_MIN_DET_SCORE`, dan sisi bbox wajah minimal
  `APP__FACE_MATCH_MIN_FACE_PX`. Foto tidak valid ditolak HTTP 422; sidecar mati HTTP 503.
  Jika satu berkas gagal, seluruh unggahan dibatalkan (berkas dan baris DB di-rollback).
  Embedding valid disimpan berstatus `siap`.
- `POST /absensi` dan `POST /ph/absensi`: selfie di-embed lewat sidecar, dibandingkan dengan
  semua embedding `siap` milik personel untuk model yang sama, diambil skor cosine tertinggi,
  lalu `face_match_*` disimpan di `absensi`/`absensi_ph` (baris cermin PH juga). Field yang sama
  dikembalikan di `AbsensiDto`, `AbsensiListDto`, dan `AbsensiPhDto`. Menghapus foto wajah ikut
  menghapus embedding lewat FK cascade.

### 5.1 Konfigurasi environment backend

Tambahkan ke `/etc/absensi/absensi.env` (staging dan produksi):

```bash
APP__FACE_MATCH_POLICY=off            # off | flag | reject
APP__FACE_SERVICE_URL=http://127.0.0.1:7086
APP__FACE_MODEL=buffalo_sc            # samakan dengan FACE_MODEL sidecar
APP__FACE_MATCH_THRESHOLD=0.45        # ambang cosine similarity lulus
APP__FACE_MATCH_MIN_DET_SCORE=0.5     # minimal det_score foto referensi
APP__FACE_MATCH_MIN_FACE_PX=80        # minimal sisi bbox wajah (piksel)
```

Arti kebijakan:

| Nilai | Unggah foto referensi | Verifikasi selfie |
|---|---|---|
| `off` (default) | Tidak memanggil sidecar (perilaku lama) | Dilewati; kolom `face_match_*` kosong |
| `flag` | Wajib lolos sidecar; embedding disimpan `siap` | Skor dihitung & disimpan; tidak cocok/ragu/kualitas rendah/tanpa referensi/sidecar mati → `perlu_verifikasi=true`, absensi tetap tersimpan |
| `reject` | Wajib lolos sidecar; embedding disimpan `siap` | Wajah tidak valid, tidak cocok, atau belum punya referensi → HTTP 422; sidecar mati → HTTP 503 |

Catatan `flag`: bila selfie gagal dideteksi, `face_match_lulus=false` dan
`perlu_verifikasi=true`. Bila tidak ada embedding referensi `siap` atau sidecar tidak
tersedia, `face_match_lulus=null` dan `perlu_verifikasi=true`. Ambang `flag` aman untuk
mulai; jangan langsung memakai `reject` sebelum data referensi bersih dan ambang
dikalibrasi.

### 5.2 Backfill embedding foto referensi yang sudah ada

Foto yang diunggah sebelum integrasi (termasuk foto produksi berukuran selain 640 px)
tidak perlu di-resize/crop manual: sidecar InsightFace menangani resize/letterbox dan
alignment 112×112 sendiri. Yang perlu dilakukan hanya menghitung embedding dengan CLI
`backfill_wajah`:

```bash
# build & pasang biner (dari mesin pengembang / Linux)
cargo build --release --bin backfill_wajah
scp backend/target/release/backfill_wajah user@vps:/tmp/
sudo install -m 755 -o absensi -g absensi /tmp/backfill_wajah /opt/absensi/backfill_wajah

# di VPS: lihat berapa foto yang akan diproses
sudo -u absensi bash -c 'set -a; . /etc/absensi/absensi.env; set +a; /opt/absensi/backfill_wajah --dry-run'

# uji sebagian dulu (staging disarankan), lalu sisanya
sudo -u absensi bash -c 'set -a; . /etc/absensi/absensi.env; set +a; /opt/absensi/backfill_wajah --batas 50'
sudo -u absensi bash -c 'set -a; . /etc/absensi/absensi.env; set +a; /opt/absensi/backfill_wajah'
```

Opsi CLI:

- `--dry-run` — tampilkan daftar foto tanpa memanggil sidecar/menulis DB.
- `--batas N` — proses maksimal N foto.
- `--ditolak` — proses ulang hanya foto yang sebelumnya berstatus `ditolak` (mis. setelah
  menurunkan `APP__FACE_MATCH_MIN_DET_SCORE` atau `FACE_DET_THRESH`).
- `--ulang` — proses ulang semua foto termasuk yang sudah `siap` (mis. setelah ganti model
  sidecar; perlu `APP__FACE_MODEL` yang sesuai). Jangan dicampur dengan `--ditolak`.

Tanpa opsi cakupan, CLI hanya memproses foto yang **belum pernah diproses** (belum punya
embedding `siap`/`ditolak`, termasuk yang hanya berstatus `gagal`). Foto `ditolak` tidak
diulang otomatis sehingga pemakaian `--batas` selalu maju ke foto berikutnya.

Perilaku backfill:

- Foto tanpa wajah (`422` sidecar) atau kualitas rendah (jumlah wajah ≠ 1, `det_score`
  rendah, wajah < `APP__FACE_MATCH_MIN_FACE_PX`) disimpan berstatus `ditolak` beserta
  `alasan`; foto **tidak dihapus** dan tetap perlu unggah ulang bila ingin dipakai.
- Bila sidecar tidak tersedia, CLI berhenti dengan galat (exit code ≠ 0) agar bisa diulang
  setelah service diperbaiki; tidak ada status `gagal` yang ditulis.
- Berkas hilang dari disk dilewati dan dilaporkan (`gagal_baca`).
- Idempoten: unik `(foto_id, model)` + upsert. Setiap foto langsung disimpan setelah
  diproses, jadi CLI aman dihentikan (Ctrl+C) dan dijalankan ulang — antrean dilanjutkan
  dari foto yang belum diproses.
- Bila `APP__FACE_MATCH_POLICY=off`, CLI tetap bisa dijalankan untuk menyiapkan embedding
  sebelum kebijakan diaktifkan.

Cek hasil di database:

```sql
SELECT status, count(*) FROM personel_wajah_embedding GROUP BY status ORDER BY status;
SELECT count(*) FROM personel_foto_wajah;
```

#### Volume besar (10.000+ foto)

CLI tidak memiliki batas jumlah foto dan memuat daftar foto ke memori (10.000 baris hanya
±1–2 MB). Namun pemrosesan berjalan **berurutan** karena sidecar berjalan di CPU; perkiraan
kasar puluhan–ratusan milidetik per foto tergantung vCPU, sehingga 10.000 foto bisa memakan
puluhan menit. Langkah aman untuk produksi:

1. Ukur kecepatan nyata pada 50 foto pertama dengan `time`:
   ```bash
   sudo -u absensi bash -c 'set -a; . /etc/absensi/absensi.env; set +a; time /opt/absensi/backfill_wajah --batas 50'
   ```
2. Untuk antrean besar, jalankan dalam sesi yang tidak ikut mati saat SSH putus (`tmux`,
   `screen`, atau `nohup`) dan catat log, mis.:
   ```bash
   sudo -u absensi bash -c 'set -a; . /etc/absensi/absensi.env; set +a; \
     nohup /opt/absensi/backfill_wajah --batas 5000 > /var/log/absensi/backfill-wajah.log 2>&1 &'
   ```
   Ulangi perintah sampai selesai; atau jalankan tanpa `--batas` dalam `tmux`. Progres
   dicetak tiap 100 foto dan ringkasan di akhir (`siap`, `ditolak`, `gagal_baca`).
3. Biarkan di luar jam sibuk (mis. malam hari) agar CPU tidak berebut dengan selfie absensi
   pagi. Pantau `journalctl -u absensi-face -f` dan pastikan sidecar HEALTH tetap ok.
4. 10.000 embedding 512-d (float64) membutuhkan ±40 MB di tabel `personel_wajah_embedding`;
   pastikan disk/DB cukup, tetapi tidak perlu menaikkan batas koneksi atau mengubah API.
5. Jangan memakai `--ulang` untuk 10.000+ foto kecuali model sidecar berubah. Untuk sekadar
   mencoba ulang foto `ditolak` setelah tuning ambang, gunakan `--ditolak` (bisa digabung
   `--batas`).

### 5.3 Urutan aktivasi di VPS

1. Pastikan sidecar berjalan: `curl -s http://127.0.0.1:7086/health`.
2. Pasang biner API baru (`absensi-api` menjalankan migrasi `0040` saat start) lalu restart:
   `sudo systemctl restart absensi-api`; cek log `migrasi database selesai`.
3. Set `APP__FACE_*` di `/etc/absensi/absensi.env`. Staging: mulai dengan
   `APP__FACE_MATCH_POLICY=flag`. Produksi: boleh `off` dulu sambil backfill, atau `flag`
   bila siap memantau `perlu_verifikasi`.
4. Restart `absensi-api` setelah mengubah env.
5. Jalankan backfill (`--dry-run`, `--batas 50`, lalu penuh).
6. Uji satu selfie absensi/strong point; periksa kolom `face_match_*` di `absensi` /
   `absensi_ph` dan field yang sama di respons API.
7. Setelah beberapa hari, tinjau distribusi skor sebelum menaikkan kebijakan ke `reject`:

```sql
SELECT face_match_lulus, count(*), min(face_match_skor), avg(face_match_skor), max(face_match_skor)
FROM absensi WHERE face_match_skor IS NOT NULL GROUP BY face_match_lulus;
```

8. Beritahu admin/personel untuk mengunggah ulang foto berstatus `ditolak` (atau seluruh
   foto bila personel belum memiliki embedding `siap`).

Liveness (`kedip_tengok`) tetap dipertahankan; face match tidak mencegah serangan foto
layar tanpa anti-spoof.
