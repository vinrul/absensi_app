//! CLI backfill embedding wajah dari `personel_foto_wajah` yang sudah ada.
//!
//! Contoh:
//!   cargo run --bin backfill_wajah
//!   cargo run --bin backfill_wajah -- --dry-run
//!   cargo run --bin backfill_wajah -- --batas 100
//!   cargo run --bin backfill_wajah -- --ditolak
//!   cargo run --bin backfill_wajah -- --ulang
//!
//! Syarat: sidecar face match berjalan di `APP__FACE_SERVICE_URL` dan migrasi
//! `0040_face_match.sql` sudah diterapkan. Foto yang kualitasnya rendah ditandai
//! `ditolak` dan perlu diunggah ulang oleh admin/personel.

use std::process::ExitCode;
use std::time::Duration;

use kinerja_api::config::Settings;
use kinerja_api::repo::face::{self, CakupanBackfill};
use kinerja_api::service::face::{self as layanan_face, FaceClient, FaceError, HasilEmbed};
use sqlx::postgres::PgPoolOptions;

struct Opsi {
    cakupan: CakupanBackfill,
    dry_run: bool,
    batas: Option<usize>,
}

fn main() -> ExitCode {
    match jalankan() {
        Ok(()) => ExitCode::SUCCESS,
        Err(pesan) => {
            eprintln!("Gagal: {pesan}");
            ExitCode::FAILURE
        }
    }
}

fn jalankan() -> Result<(), String> {
    dotenvy::dotenv().ok();
    let opsi = parse_args()?;
    let settings = Settings::from_env()?;
    let runtime = tokio::runtime::Runtime::new()
        .map_err(|err| format!("gagal memulai runtime async: {err}"))?;
    runtime.block_on(proses(&settings, &opsi))
}

async fn proses(settings: &Settings, opsi: &Opsi) -> Result<(), String> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(10))
        .connect(&settings.database_url)
        .await
        .map_err(|err| format!("gagal terhubung ke database: {err}"))?;

    let semua = face::foto_untuk_backfill(&pool, opsi.cakupan)
        .await
        .map_err(|err| format!("gagal membaca daftar foto wajah: {err}"))?;
    let dipilih: Vec<_> = match opsi.batas {
        Some(batas) => semua.into_iter().take(batas).collect(),
        None => semua,
    };
    let label_cakupan = match opsi.cakupan {
        CakupanBackfill::Pending => "belum diproses",
        CakupanBackfill::Ditolak => "ditolak (coba ulang)",
        CakupanBackfill::Semua => "semua (--ulang)",
    };

    println!(
        "Ditemukan {} foto untuk diproses [{}] (model={}, ambang_det={}, min_px={}, threshold={})",
        dipilih.len(),
        label_cakupan,
        settings.face_model,
        settings.face_min_det_score,
        settings.face_min_face_px,
        settings.face_match_threshold
    );

    if opsi.dry_run {
        for row in dipilih.iter().take(20) {
            println!(
                "  {} personel={} foto={}",
                row.id, row.personel_id, row.foto_path
            );
        }
        if dipilih.len() > 20 {
            println!("  ... dan {} foto lainnya", dipilih.len() - 20);
        }
        println!("Mode --dry-run: tidak ada perubahan database.");
        return Ok(());
    }

    let client = FaceClient::dari_settings(settings);
    let mut siap = 0usize;
    let mut ditolak = 0usize;
    let mut gagal_baca = 0usize;

    for (indeks, row) in dipilih.iter().enumerate() {
        let path = settings.upload_dir.join(&row.foto_path);
        let bytes = match tokio::fs::read(&path).await {
            Ok(bytes) => bytes,
            Err(err) => {
                eprintln!(
                    "Lewati {} personel={}: berkas {} tidak terbaca ({err})",
                    row.id,
                    row.personel_id,
                    path.display()
                );
                gagal_baca += 1;
                continue;
            }
        };

        match client.embed_bytes(&bytes).await {
            Ok(mut hasil) => {
                if hasil.model.trim().is_empty() {
                    hasil.model = settings.face_model.clone();
                }
                match layanan_face::periksa_kualitas_referensi(settings, &hasil) {
                    Ok(()) => {
                        layanan_face::simpan_embedding(
                            &pool,
                            row.personel_id,
                            row.id,
                            &hasil,
                            "siap",
                            None,
                        )
                        .await
                        .map_err(|err| format!("gagal menyimpan embedding {}: {err:?}", row.id))?;
                        siap += 1;
                    }
                    Err(alasan) => {
                        layanan_face::simpan_embedding(
                            &pool,
                            row.personel_id,
                            row.id,
                            &hasil,
                            "ditolak",
                            Some(&alasan),
                        )
                        .await
                        .map_err(|err| format!("gagal menyimpan penolakan {}: {err:?}", row.id))?;
                        ditolak += 1;
                        println!(
                            "  ditolak {} personel={}: {alasan}",
                            row.id, row.personel_id
                        );
                    }
                }
            }
            Err(FaceError::TidakValid(alasan)) => {
                let gagal = HasilEmbed {
                    model: settings.face_model.clone(),
                    jumlah_wajah: 0,
                    det_score: 0.0,
                    bbox: Vec::new(),
                    lebar: None,
                    tinggi: None,
                    embedding: Vec::new(),
                };
                layanan_face::simpan_embedding(
                    &pool,
                    row.personel_id,
                    row.id,
                    &gagal,
                    "ditolak",
                    Some(&alasan),
                )
                .await
                .map_err(|err| format!("gagal menyimpan penolakan {}: {err:?}", row.id))?;
                ditolak += 1;
                println!(
                    "  ditolak {} personel={}: {alasan}",
                    row.id, row.personel_id
                );
            }
            Err(FaceError::TidakTersedia(alasan)) => {
                return Err(format!(
                    "face service tidak tersedia saat memproses {}: {alasan}. Periksa absensi-face.service lalu jalankan ulang.",
                    row.id
                ));
            }
        }

        if (indeks + 1) % 100 == 0 {
            println!(
                "Progres {}/{}: siap={siap} ditolak={ditolak} gagal_baca={gagal_baca}",
                indeks + 1,
                dipilih.len()
            );
        }
    }

    println!(
        "Selesai: total={} siap={siap} ditolak={ditolak} gagal_baca={gagal_baca}",
        dipilih.len()
    );
    Ok(())
}

fn parse_args() -> Result<Opsi, String> {
    let mut ulang = false;
    let mut ditolak = false;
    let mut dry_run = false;
    let mut batas = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--ulang" => ulang = true,
            "--ditolak" => ditolak = true,
            "--dry-run" => dry_run = true,
            "--batas" => {
                let nilai = args
                    .next()
                    .ok_or_else(|| "--batas memerlukan jumlah foto".to_string())?;
                let jumlah: usize = nilai
                    .parse()
                    .map_err(|_| format!("--batas '{nilai}' bukan angka"))?;
                if jumlah == 0 {
                    return Err("--batas minimal 1".into());
                }
                batas = Some(jumlah);
            }
            "-h" | "--help" => {
                cetak_bantuan();
                std::process::exit(0);
            }
            lain => return Err(format!("argumen tidak dikenal: {lain} (lihat --help)")),
        }
    }
    if ulang && ditolak {
        return Err("--ulang dan --ditolak tidak dapat dipakai bersamaan".into());
    }
    let cakupan = if ulang {
        CakupanBackfill::Semua
    } else if ditolak {
        CakupanBackfill::Ditolak
    } else {
        CakupanBackfill::Pending
    };
    Ok(Opsi {
        cakupan,
        dry_run,
        batas,
    })
}

fn cetak_bantuan() {
    println!(
        "Penggunaan:\n  \
         cargo run --bin backfill_wajah -- [--dry-run] [--batas N] [--ditolak | --ulang]\n\n\
         Tanpa opsi cakupan: hanya foto yang belum pernah diproses (tanpa status siap/ditolak).\n\n\
         Opsi:\n  \
         --dry-run   Tampilkan daftar foto tanpa memanggil sidecar/menulis database\n  \
         --batas N   Proses maksimal N foto (aman diulang untuk antrean besar)\n  \
         --ditolak   Proses ulang hanya foto yang sebelumnya ditolak\n  \
         --ulang     Proses ulang semua foto termasuk yang sudah berstatus siap\n\n\
         Syarat: APP__DATABASE_URL, APP__FACE_SERVICE_URL (sidecar /embed), dan migrasi 0040."
    );
}
