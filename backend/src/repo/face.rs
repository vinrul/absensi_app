use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;

/// Kesiapan foto referensi personel untuk face match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FaceStatus {
    /// Belum ada foto wajah sama sekali.
    Belum,
    /// Ada foto, tetapi belum ada embedding siap/ditolak untuk model aktif.
    Menunggu,
    /// Ada foto, semuanya ditolak atau belum ada yang siap.
    Ditolak,
    /// Minimal satu foto memiliki embedding `siap` untuk model aktif.
    Siap,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FaceStatusRow {
    pub personel_id: Uuid,
    pub total_foto: i64,
    pub total_siap: i64,
    pub total_ditolak: i64,
    pub alasan_ditolak: Option<String>,
}

impl FaceStatusRow {
    pub fn status(&self) -> FaceStatus {
        if self.total_siap > 0 {
            FaceStatus::Siap
        } else if self.total_ditolak > 0 {
            FaceStatus::Ditolak
        } else if self.total_foto > 0 {
            FaceStatus::Menunggu
        } else {
            FaceStatus::Belum
        }
    }
}

/// Ringkasan status embedding per personel untuk sekumpulan id.
pub async fn status_per_personel(
    pool: &PgPool,
    personel_ids: &[Uuid],
    model: &str,
) -> AppResult<Vec<FaceStatusRow>> {
    const SQL: &str = r#"
        SELECT fw.personel_id,
               count(*) AS total_foto,
               count(*) FILTER (WHERE e.status = 'siap') AS total_siap,
               count(*) FILTER (WHERE e.status = 'ditolak') AS total_ditolak,
               (array_agg(e.alasan ORDER BY e.updated_at DESC) FILTER (
                   WHERE e.status = 'ditolak' AND e.alasan IS NOT NULL
               ))[1] AS alasan_ditolak
          FROM personel_foto_wajah fw
          LEFT JOIN personel_wajah_embedding e
                 ON e.foto_id = fw.id AND e.model = $2
         WHERE fw.personel_id = ANY($1::uuid[])
         GROUP BY fw.personel_id
    "#;
    Ok(sqlx::query_as::<_, FaceStatusRow>(SQL)
        .bind(personel_ids)
        .bind(model)
        .fetch_all(pool)
        .await?)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FotoDitolakRow {
    pub foto_id: Uuid,
    pub personel_id: Uuid,
    pub nrp: String,
    pub nama: String,
    pub pangkat: String,
    pub jabatan: String,
    pub unit: Option<String>,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub personel_is_active: bool,
    pub foto_path: String,
    pub alasan: Option<String>,
    pub model: String,
    pub jumlah_wajah: i32,
    pub det_score: Option<f64>,
    pub lebar: Option<i32>,
    pub tinggi: Option<i32>,
    pub bbox: Vec<f64>,
    pub pengunggah_nama: Option<String>,
    pub diunggah_at: DateTime<Utc>,
    pub ditolak_at: DateTime<Utc>,
}

/// Daftar foto wajah berstatus `ditolak` untuk model aktif dalam cakupan satker.
pub async fn list_foto_ditolak(
    pool: &PgPool,
    model: &str,
    satker_ids: &[Uuid],
    q: Option<&str>,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<FotoDitolakRow>, i64)> {
    const SELECT: &str = r#"
        SELECT fw.id AS foto_id, fw.personel_id, COALESCE(p.nrp, '') AS nrp,
               p.nama, p.pangkat, p.jabatan, p.unit, p.satker_id,
               s.nama AS satker_nama, p.is_active AS personel_is_active,
               fw.foto_path, e.alasan, e.model, e.jumlah_wajah, e.det_score,
               e.lebar, e.tinggi,
               COALESCE(e.bbox, '{}'::double precision[]) AS bbox,
               c.nama AS pengunggah_nama,
               fw.created_at AS diunggah_at, e.updated_at AS ditolak_at
          FROM personel_foto_wajah fw
          JOIN personel_wajah_embedding e ON e.foto_id = fw.id
          JOIN personel p ON p.id = fw.personel_id
          JOIN satker s ON s.id = p.satker_id
          LEFT JOIN personel c ON c.id = fw.created_by
         WHERE e.status = 'ditolak'
           AND e.model = $1
           AND p.deleted_at IS NULL
           AND p.satker_id = ANY($2::uuid[])
           AND (
                 $3::text IS NULL
                 OR p.nama ILIKE '%' || $3 || '%'
                 OR COALESCE(p.nrp, '') ILIKE '%' || $3 || '%'
                 OR s.nama ILIKE '%' || $3 || '%'
                 OR COALESCE(e.alasan, '') ILIKE '%' || $3 || '%'
               )
         ORDER BY e.updated_at DESC, fw.created_at DESC, fw.id
         LIMIT $4 OFFSET $5
    "#;
    const COUNT: &str = r#"
        SELECT count(*)
          FROM personel_foto_wajah fw
          JOIN personel_wajah_embedding e ON e.foto_id = fw.id
          JOIN personel p ON p.id = fw.personel_id
          JOIN satker s ON s.id = p.satker_id
         WHERE e.status = 'ditolak'
           AND e.model = $1
           AND p.deleted_at IS NULL
           AND p.satker_id = ANY($2::uuid[])
           AND (
                 $3::text IS NULL
                 OR p.nama ILIKE '%' || $3 || '%'
                 OR COALESCE(p.nrp, '') ILIKE '%' || $3 || '%'
                 OR s.nama ILIKE '%' || $3 || '%'
                 OR COALESCE(e.alasan, '') ILIKE '%' || $3 || '%'
               )
    "#;

    let rows = sqlx::query_as::<_, FotoDitolakRow>(SELECT)
        .bind(model)
        .bind(satker_ids)
        .bind(q)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let total: i64 = sqlx::query_scalar::<_, i64>(COUNT)
        .bind(model)
        .bind(satker_ids)
        .bind(q)
        .fetch_one(pool)
        .await?;
    Ok((rows, total))
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct EmbeddingReferensiRow {
    pub id: Uuid,
    pub foto_id: Uuid,
    pub model: String,
    pub embedding: Vec<f64>,
}

pub struct EmbeddingBaru<'a> {
    pub foto_id: Uuid,
    pub personel_id: Uuid,
    pub model: &'a str,
    pub embedding: &'a [f64],
    pub jumlah_wajah: i32,
    pub det_score: f64,
    pub bbox: &'a [f64],
    pub lebar: Option<i32>,
    pub tinggi: Option<i32>,
    pub status: &'a str,
    pub alasan: Option<&'a str>,
}

/// Simpan atau perbarui embedding untuk satu foto referensi dan model.
pub async fn simpan_embedding(pool: &PgPool, data: &EmbeddingBaru<'_>) -> AppResult<()> {
    const SQL: &str = r#"
        INSERT INTO personel_wajah_embedding
            (id, foto_id, personel_id, model, dimensi, embedding, jumlah_wajah,
             det_score, bbox, lebar, tinggi, status, alasan)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
        ON CONFLICT (foto_id, model) DO UPDATE
           SET dimensi = EXCLUDED.dimensi,
               embedding = EXCLUDED.embedding,
               jumlah_wajah = EXCLUDED.jumlah_wajah,
               det_score = EXCLUDED.det_score,
               bbox = EXCLUDED.bbox,
               lebar = EXCLUDED.lebar,
               tinggi = EXCLUDED.tinggi,
               status = EXCLUDED.status,
               alasan = EXCLUDED.alasan,
               updated_at = now()
    "#;
    sqlx::query(SQL)
        .bind(Uuid::now_v7())
        .bind(data.foto_id)
        .bind(data.personel_id)
        .bind(data.model)
        .bind(data.embedding.len() as i32)
        .bind(data.embedding.to_vec())
        .bind(data.jumlah_wajah)
        .bind(data.det_score)
        .bind(data.bbox.to_vec())
        .bind(data.lebar)
        .bind(data.tinggi)
        .bind(data.status)
        .bind(data.alasan)
        .execute(pool)
        .await?;
    Ok(())
}

/// Embedding referensi valid (`status='siap'`) milik personel untuk model tertentu.
pub async fn embedding_siap(
    pool: &PgPool,
    personel_id: Uuid,
    model: &str,
) -> AppResult<Vec<EmbeddingReferensiRow>> {
    const SQL: &str = r#"
        SELECT id, foto_id, model, embedding
          FROM personel_wajah_embedding
         WHERE personel_id = $1
           AND model = $2
           AND status = 'siap'
           AND cardinality(embedding) > 0
         ORDER BY created_at, id
    "#;
    Ok(sqlx::query_as::<_, EmbeddingReferensiRow>(SQL)
        .bind(personel_id)
        .bind(model)
        .fetch_all(pool)
        .await?)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FotoBackfillRow {
    pub id: Uuid,
    pub personel_id: Uuid,
    pub foto_path: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CakupanBackfill {
    /// Foto yang belum punya hasil final (`siap`/`ditolak`), termasuk yang hanya `gagal`.
    Pending,
    /// Hanya foto yang sebelumnya ditolak (mis. setelah menurunkan ambang kualitas).
    Ditolak,
    /// Semua foto, termasuk yang sudah `siap` (mis. setelah ganti model sidecar).
    Semua,
}

/// Foto referensi yang perlu diproses ulang embedding-nya sesuai cakupan.
pub async fn foto_untuk_backfill(
    pool: &PgPool,
    cakupan: CakupanBackfill,
) -> AppResult<Vec<FotoBackfillRow>> {
    const PENDING: &str = r#"
        SELECT fw.id, fw.personel_id, fw.foto_path, fw.created_at
          FROM personel_foto_wajah fw
         WHERE NOT EXISTS (
             SELECT 1 FROM personel_wajah_embedding e
              WHERE e.foto_id = fw.id
                AND e.status IN ('siap', 'ditolak')
         )
         ORDER BY fw.created_at, fw.id
    "#;
    const DITOLAK: &str = r#"
        SELECT fw.id, fw.personel_id, fw.foto_path, fw.created_at
          FROM personel_foto_wajah fw
         WHERE EXISTS (
             SELECT 1 FROM personel_wajah_embedding e
              WHERE e.foto_id = fw.id
                AND e.status = 'ditolak'
         )
         ORDER BY fw.created_at, fw.id
    "#;
    const SEMUA: &str = r#"
        SELECT fw.id, fw.personel_id, fw.foto_path, fw.created_at
          FROM personel_foto_wajah fw
         ORDER BY fw.created_at, fw.id
    "#;
    let sql = match cakupan {
        CakupanBackfill::Pending => PENDING,
        CakupanBackfill::Ditolak => DITOLAK,
        CakupanBackfill::Semua => SEMUA,
    };
    Ok(sqlx::query_as::<_, FotoBackfillRow>(sql)
        .fetch_all(pool)
        .await?)
}

#[cfg(test)]
mod tests {
    use super::{FaceStatus, FaceStatusRow};
    use uuid::Uuid;

    fn status(total_foto: i64, total_siap: i64, total_ditolak: i64) -> FaceStatus {
        FaceStatusRow {
            personel_id: Uuid::now_v7(),
            total_foto,
            total_siap,
            total_ditolak,
            alasan_ditolak: None,
        }
        .status()
    }

    #[test]
    fn status_face_mengutamakan_siap_lalu_ditolak() {
        assert_eq!(status(0, 0, 0), FaceStatus::Belum);
        assert_eq!(status(2, 0, 0), FaceStatus::Menunggu);
        assert_eq!(status(2, 0, 1), FaceStatus::Ditolak);
        assert_eq!(status(3, 1, 2), FaceStatus::Siap);
    }
}
