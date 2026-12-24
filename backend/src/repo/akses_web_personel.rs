use chrono::{DateTime, NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;

#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct AksesWebPersonelRow {
    pub personel_id: Uuid,
    pub nrp: String,
    pub nama: String,
    pub pangkat: String,
    pub jabatan: String,
    pub unit: Option<String>,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub aktif: bool,
    pub keterangan: Option<String>,
    pub berlaku_sampai: Option<NaiveDate>,
    pub ditambahkan_oleh: Option<Uuid>,
    pub ditambahkan_oleh_nama: Option<String>,
    pub ditambahkan_at: DateTime<Utc>,
    pub diubah_at: DateTime<Utc>,
    pub terakhir_login_at: Option<DateTime<Utc>>,
}

pub async fn list(
    pool: &PgPool,
    q: Option<&str>,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<AksesWebPersonelRow>, i64)> {
    const LIST: &str = r#"
        SELECT a.personel_id,
               COALESCE(p.nrp, '') AS nrp,
               p.nama, p.pangkat, p.jabatan, p.unit, p.satker_id,
               s.nama AS satker_nama,
               a.aktif, a.keterangan, a.berlaku_sampai,
               a.ditambahkan_oleh, d.nama AS ditambahkan_oleh_nama,
               a.ditambahkan_at, a.diubah_at,
               p.last_login_at AS terakhir_login_at
          FROM akses_web_personel a
          JOIN personel p ON p.id = a.personel_id
          JOIN satker s ON s.id = p.satker_id
          LEFT JOIN personel d ON d.id = a.ditambahkan_oleh
         WHERE p.deleted_at IS NULL
           AND p.jenis_akun = 'personel'
           AND (
                 $1::text IS NULL
                 OR p.nama ILIKE '%' || $1 || '%'
                 OR COALESCE(p.nrp, '') ILIKE '%' || $1 || '%'
                 OR s.nama ILIKE '%' || $1 || '%'
                 OR COALESCE(a.keterangan, '') ILIKE '%' || $1 || '%'
               )
         ORDER BY a.aktif DESC, p.nama
         LIMIT $2 OFFSET $3
    "#;
    const COUNT: &str = r#"
        SELECT count(*)
          FROM akses_web_personel a
          JOIN personel p ON p.id = a.personel_id
          JOIN satker s ON s.id = p.satker_id
         WHERE p.deleted_at IS NULL
           AND p.jenis_akun = 'personel'
           AND (
                 $1::text IS NULL
                 OR p.nama ILIKE '%' || $1 || '%'
                 OR COALESCE(p.nrp, '') ILIKE '%' || $1 || '%'
                 OR s.nama ILIKE '%' || $1 || '%'
                 OR COALESCE(a.keterangan, '') ILIKE '%' || $1 || '%'
               )
    "#;

    let rows = sqlx::query_as::<_, AksesWebPersonelRow>(LIST)
        .bind(q)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let total: i64 = sqlx::query_scalar::<_, i64>(COUNT)
        .bind(q)
        .fetch_one(pool)
        .await?;
    Ok((rows, total))
}

pub async fn find_row(pool: &PgPool, personel_id: Uuid) -> AppResult<Option<AksesWebPersonelRow>> {
    const SQL: &str = r#"
        SELECT a.personel_id,
               COALESCE(p.nrp, '') AS nrp,
               p.nama, p.pangkat, p.jabatan, p.unit, p.satker_id,
               s.nama AS satker_nama,
               a.aktif, a.keterangan, a.berlaku_sampai,
               a.ditambahkan_oleh, d.nama AS ditambahkan_oleh_nama,
               a.ditambahkan_at, a.diubah_at,
               p.last_login_at AS terakhir_login_at
          FROM akses_web_personel a
          JOIN personel p ON p.id = a.personel_id
          JOIN satker s ON s.id = p.satker_id
          LEFT JOIN personel d ON d.id = a.ditambahkan_oleh
         WHERE a.personel_id = $1
           AND p.deleted_at IS NULL
           AND p.jenis_akun = 'personel'
    "#;
    Ok(sqlx::query_as::<_, AksesWebPersonelRow>(SQL)
        .bind(personel_id)
        .fetch_optional(pool)
        .await?)
}

/// Apakah personel boleh login/refresh/memakai kanal web personel.
pub async fn boleh_login(pool: &PgPool, personel_id: Uuid, hari_ini: NaiveDate) -> AppResult<bool> {
    const SQL: &str = r#"
        SELECT EXISTS (
            SELECT 1
              FROM akses_web_personel a
              JOIN personel p ON p.id = a.personel_id
             WHERE a.personel_id = $1
               AND a.aktif
               AND (a.berlaku_sampai IS NULL OR a.berlaku_sampai >= $2)
               AND p.deleted_at IS NULL
               AND p.is_active
               AND p.jenis_akun = 'personel'
        )
    "#;
    Ok(sqlx::query_scalar::<_, bool>(SQL)
        .bind(personel_id)
        .bind(hari_ini)
        .fetch_one(pool)
        .await?)
}

pub async fn sudah_terdaftar(pool: &PgPool, personel_id: Uuid) -> AppResult<bool> {
    Ok(sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM akses_web_personel WHERE personel_id = $1)",
    )
    .bind(personel_id)
    .fetch_one(pool)
    .await?)
}

pub async fn tambah(
    pool: &PgPool,
    personel_id: Uuid,
    keterangan: Option<&str>,
    berlaku_sampai: Option<NaiveDate>,
    ditambahkan_oleh: Uuid,
) -> AppResult<()> {
    const SQL: &str = r#"
        INSERT INTO akses_web_personel
            (personel_id, aktif, keterangan, berlaku_sampai, ditambahkan_oleh,
             ditambahkan_at, diubah_at)
        VALUES ($1, true, $2, $3, $4, now(), now())
        ON CONFLICT (personel_id) DO UPDATE
           SET aktif = true,
               keterangan = COALESCE(EXCLUDED.keterangan, akses_web_personel.keterangan),
               berlaku_sampai = EXCLUDED.berlaku_sampai,
               diubah_at = now()
    "#;
    sqlx::query(SQL)
        .bind(personel_id)
        .bind(keterangan)
        .bind(berlaku_sampai)
        .bind(ditambahkan_oleh)
        .execute(pool)
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn ubah(
    pool: &PgPool,
    personel_id: Uuid,
    aktif: Option<bool>,
    ubah_keterangan: bool,
    keterangan: Option<&str>,
    hapus_berlaku_sampai: bool,
    berlaku_sampai: Option<NaiveDate>,
) -> AppResult<bool> {
    const SQL: &str = r#"
        UPDATE akses_web_personel
           SET aktif = COALESCE($2, aktif),
               keterangan = CASE WHEN $3::boolean THEN $4 ELSE keterangan END,
               berlaku_sampai = CASE
                   WHEN $5::boolean THEN NULL
                   ELSE COALESCE($6, berlaku_sampai)
               END,
               diubah_at = now()
         WHERE personel_id = $1
    "#;
    let hasil = sqlx::query(SQL)
        .bind(personel_id)
        .bind(aktif)
        .bind(ubah_keterangan)
        .bind(keterangan)
        .bind(hapus_berlaku_sampai)
        .bind(berlaku_sampai)
        .execute(pool)
        .await?;
    Ok(hasil.rows_affected() > 0)
}

/// Cabut semua refresh token kanal web personel milik personel.
pub async fn cabut_refresh_web(pool: &PgPool, personel_id: Uuid) -> AppResult<()> {
    sqlx::query(
        "UPDATE refresh_token
            SET revoked_at = now()
          WHERE personel_id = $1
            AND kanal = 'personel_web'
            AND revoked_at IS NULL",
    )
    .bind(personel_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Hapus entri allowlist dan cabut refresh token web personel dalam satu transaksi.
pub async fn hapus(pool: &PgPool, personel_id: Uuid) -> AppResult<bool> {
    let mut tx = pool.begin().await?;
    let hasil = sqlx::query("DELETE FROM akses_web_personel WHERE personel_id = $1")
        .bind(personel_id)
        .execute(&mut *tx)
        .await?;
    if hasil.rows_affected() > 0 {
        sqlx::query(
            "UPDATE refresh_token
                SET revoked_at = now()
              WHERE personel_id = $1
                AND kanal = 'personel_web'
                AND revoked_at IS NULL",
        )
        .bind(personel_id)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(hasil.rows_affected() > 0)
}
