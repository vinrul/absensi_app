use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;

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
