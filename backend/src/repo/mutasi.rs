use chrono::{DateTime, NaiveDate, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::domain::enums::{AppRole, JenisAkun, JenisMutasi, StatusMutasi};
use crate::error::{AppError, AppResult};

// --------------------------------------------------------------------- model

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MutasiRow {
    pub id: Uuid,
    pub nomor_sk: Option<String>,
    pub tanggal_sk: Option<NaiveDate>,
    pub tanggal_mutasi: NaiveDate,
    pub keterangan: Option<String>,
    pub status: StatusMutasi,
    pub dibuat_oleh: Option<Uuid>,
    pub dibuat_oleh_nama: Option<String>,
    pub dibuat_at: DateTime<Utc>,
    pub diterapkan_at: Option<DateTime<Utc>>,
    pub alasan_gagal: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MutasiListRow {
    pub id: Uuid,
    pub nomor_sk: Option<String>,
    pub tanggal_sk: Option<NaiveDate>,
    pub tanggal_mutasi: NaiveDate,
    pub keterangan: Option<String>,
    pub status: StatusMutasi,
    pub dibuat_oleh: Option<Uuid>,
    pub dibuat_oleh_nama: Option<String>,
    pub dibuat_at: DateTime<Utc>,
    pub diterapkan_at: Option<DateTime<Utc>>,
    pub alasan_gagal: Option<String>,
    pub jumlah_personel: i64,
    pub jumlah_dalam_polda: i64,
    pub jumlah_keluar_polda: i64,
    pub ringkasan_tujuan: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MutasiItemRow {
    pub id: Uuid,
    pub mutasi_id: Uuid,
    pub personel_id: Uuid,
    pub jenis: JenisMutasi,
    pub personel_nama: String,
    pub personel_nrp: String,
    pub personel_pangkat: String,
    pub personel_is_active: bool,
    pub satker_asal_id: Option<Uuid>,
    pub satker_asal_nama: Option<String>,
    pub unit_asal: Option<String>,
    pub jabatan_asal: Option<String>,
    pub atasan_asal_id: Option<Uuid>,
    pub satker_tujuan_id: Option<Uuid>,
    pub satker_tujuan_nama: Option<String>,
    pub instansi_tujuan: Option<String>,
    pub unit_tujuan: Option<String>,
    pub jabatan_tujuan: Option<String>,
    pub atasan_tujuan_id: Option<Uuid>,
    pub atasan_tujuan_nama: Option<String>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct MutasiKeluarRow {
    pub id: Uuid,
    pub mutasi_id: Uuid,
    pub personel_id: Uuid,
    pub nrp: String,
    pub nama: String,
    pub pangkat: String,
    pub satker_asal_id: Option<Uuid>,
    pub satker_asal_nama: Option<String>,
    pub instansi_tujuan: Option<String>,
    pub tanggal_mutasi: NaiveDate,
    pub nomor_sk: Option<String>,
    pub tanggal_sk: Option<NaiveDate>,
    pub keterangan: Option<String>,
    pub diterapkan_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, serde::Serialize, sqlx::FromRow)]
pub struct RiwayatMutasiRow {
    pub mutasi_id: Uuid,
    pub status: StatusMutasi,
    pub tanggal_mutasi: NaiveDate,
    pub nomor_sk: Option<String>,
    pub jenis: JenisMutasi,
    pub satker_asal_nama: Option<String>,
    pub satker_tujuan_nama: Option<String>,
    pub instansi_tujuan: Option<String>,
    pub unit_tujuan: Option<String>,
    pub jabatan_tujuan: Option<String>,
    pub diterapkan_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PersonelMutasiState {
    pub id: Uuid,
    pub nama: String,
    pub nrp: String,
    pub jenis_akun: JenisAkun,
    pub satker_id: Uuid,
    pub satker_nama: String,
    pub unit: Option<String>,
    pub jabatan: String,
    pub atasan_id: Option<Uuid>,
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct SatkerMutasiState {
    pub id: Uuid,
    pub nama: String,
    pub is_active: bool,
    pub deleted_at: Option<DateTime<Utc>>,
}

pub struct MutasiItemBaru<'a> {
    pub id: Uuid,
    pub mutasi_id: Uuid,
    pub personel_id: Uuid,
    pub jenis: JenisMutasi,
    pub satker_asal_id: Option<Uuid>,
    pub unit_asal: Option<&'a str>,
    pub jabatan_asal: Option<&'a str>,
    pub atasan_asal_id: Option<Uuid>,
    pub satker_tujuan_id: Option<Uuid>,
    pub instansi_tujuan: Option<&'a str>,
    pub unit_tujuan: Option<&'a str>,
    pub jabatan_tujuan: Option<&'a str>,
    pub atasan_tujuan_id: Option<Uuid>,
}

// ------------------------------------------------------------------- header

pub async fn insert_header(
    conn: &mut PgConnection,
    id: Uuid,
    nomor_sk: Option<&str>,
    tanggal_sk: Option<NaiveDate>,
    tanggal_mutasi: NaiveDate,
    keterangan: Option<&str>,
    dibuat_oleh: Uuid,
) -> AppResult<()> {
    const SQL: &str = r#"
        INSERT INTO mutasi (id, nomor_sk, tanggal_sk, tanggal_mutasi, keterangan, dibuat_oleh)
        VALUES ($1, $2, $3, $4, $5, $6)
    "#;
    sqlx::query(SQL)
        .bind(id)
        .bind(nomor_sk)
        .bind(tanggal_sk)
        .bind(tanggal_mutasi)
        .bind(keterangan)
        .bind(dibuat_oleh)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn insert_item(conn: &mut PgConnection, data: &MutasiItemBaru<'_>) -> AppResult<()> {
    const SQL: &str = r#"
        INSERT INTO mutasi_personel
            (id, mutasi_id, personel_id, jenis, satker_asal_id, unit_asal, jabatan_asal,
             atasan_asal_id, satker_tujuan_id, instansi_tujuan, unit_tujuan,
             jabatan_tujuan, atasan_tujuan_id)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
    "#;
    sqlx::query(SQL)
        .bind(data.id)
        .bind(data.mutasi_id)
        .bind(data.personel_id)
        .bind(data.jenis)
        .bind(data.satker_asal_id)
        .bind(data.unit_asal)
        .bind(data.jabatan_asal)
        .bind(data.atasan_asal_id)
        .bind(data.satker_tujuan_id)
        .bind(data.instansi_tujuan)
        .bind(data.unit_tujuan)
        .bind(data.jabatan_tujuan)
        .bind(data.atasan_tujuan_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn find(pool: &PgPool, id: Uuid) -> AppResult<Option<MutasiRow>> {
    const SQL: &str = r#"
        SELECT m.id, m.nomor_sk, m.tanggal_sk, m.tanggal_mutasi, m.keterangan, m.status,
               m.dibuat_oleh, d.nama AS dibuat_oleh_nama, m.dibuat_at, m.diterapkan_at,
               m.alasan_gagal
          FROM mutasi m
          LEFT JOIN personel d ON d.id = m.dibuat_oleh
         WHERE m.id = $1
    "#;
    Ok(sqlx::query_as::<_, MutasiRow>(SQL)
        .bind(id)
        .fetch_optional(pool)
        .await?)
}

pub async fn lock_header_tx(conn: &mut PgConnection, id: Uuid) -> AppResult<Option<MutasiRow>> {
    const SQL: &str = r#"
        SELECT m.id, m.nomor_sk, m.tanggal_sk, m.tanggal_mutasi, m.keterangan, m.status,
               m.dibuat_oleh, d.nama AS dibuat_oleh_nama, m.dibuat_at, m.diterapkan_at,
               m.alasan_gagal
          FROM mutasi m
          LEFT JOIN personel d ON d.id = m.dibuat_oleh
         WHERE m.id = $1
           FOR UPDATE OF m SKIP LOCKED
    "#;
    Ok(sqlx::query_as::<_, MutasiRow>(SQL)
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?)
}

pub async fn list(
    pool: &PgPool,
    status: Option<StatusMutasi>,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<MutasiListRow>, i64)> {
    const SELECT: &str = r#"
        SELECT m.id, m.nomor_sk, m.tanggal_sk, m.tanggal_mutasi, m.keterangan, m.status,
               m.dibuat_oleh, d.nama AS dibuat_oleh_nama, m.dibuat_at, m.diterapkan_at,
               m.alasan_gagal,
               (SELECT count(*) FROM mutasi_personel mp WHERE mp.mutasi_id = m.id)
                   AS jumlah_personel,
               (SELECT count(*) FROM mutasi_personel mp
                 WHERE mp.mutasi_id = m.id AND mp.jenis = 'dalam_polda') AS jumlah_dalam_polda,
               (SELECT count(*) FROM mutasi_personel mp
                 WHERE mp.mutasi_id = m.id AND mp.jenis = 'keluar_polda') AS jumlah_keluar_polda,
               COALESCE((
                   SELECT string_agg(DISTINCT COALESCE(st.nama, mp.instansi_tujuan, '-'), ', ')
                     FROM mutasi_personel mp
                     LEFT JOIN satker st ON st.id = mp.satker_tujuan_id
                    WHERE mp.mutasi_id = m.id
               ), '') AS ringkasan_tujuan
          FROM mutasi m
          LEFT JOIN personel d ON d.id = m.dibuat_oleh
         WHERE ($1::mutasi_status IS NULL OR m.status = $1)
         ORDER BY m.dibuat_at DESC, m.id DESC
         LIMIT $2 OFFSET $3
    "#;
    const COUNT: &str = r#"
        SELECT count(*) FROM mutasi m
         WHERE ($1::mutasi_status IS NULL OR m.status = $1)
    "#;

    let rows = sqlx::query_as::<_, MutasiListRow>(SELECT)
        .bind(status)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let total: i64 = sqlx::query_scalar::<_, i64>(COUNT)
        .bind(status)
        .fetch_one(pool)
        .await?;
    Ok((rows, total))
}

const ITEMS_SQL: &str = r#"
    SELECT mp.id, mp.mutasi_id, mp.personel_id, mp.jenis,
           p.nama AS personel_nama, COALESCE(p.nrp, '') AS personel_nrp,
           p.pangkat AS personel_pangkat, p.is_active AS personel_is_active,
           mp.satker_asal_id, sa.nama AS satker_asal_nama, mp.unit_asal,
           mp.jabatan_asal, mp.atasan_asal_id,
           mp.satker_tujuan_id, st.nama AS satker_tujuan_nama, mp.instansi_tujuan,
           mp.unit_tujuan, mp.jabatan_tujuan, mp.atasan_tujuan_id,
           at.nama AS atasan_tujuan_nama
      FROM mutasi_personel mp
      JOIN personel p ON p.id = mp.personel_id
      LEFT JOIN satker sa ON sa.id = mp.satker_asal_id
      LEFT JOIN satker st ON st.id = mp.satker_tujuan_id
      LEFT JOIN personel at ON at.id = mp.atasan_tujuan_id
     WHERE mp.mutasi_id = $1
     ORDER BY p.nama
"#;

pub async fn items(pool: &PgPool, mutasi_id: Uuid) -> AppResult<Vec<MutasiItemRow>> {
    Ok(sqlx::query_as::<_, MutasiItemRow>(ITEMS_SQL)
        .bind(mutasi_id)
        .fetch_all(pool)
        .await?)
}

pub async fn items_tx(conn: &mut PgConnection, mutasi_id: Uuid) -> AppResult<Vec<MutasiItemRow>> {
    Ok(sqlx::query_as::<_, MutasiItemRow>(ITEMS_SQL)
        .bind(mutasi_id)
        .fetch_all(&mut *conn)
        .await?)
}

pub async fn kandidat_terjadwal(pool: &PgPool, tanggal: NaiveDate) -> AppResult<Vec<Uuid>> {
    const SQL: &str = r#"
        SELECT id
          FROM mutasi
         WHERE status = 'terjadwal' AND tanggal_mutasi <= $1
         ORDER BY tanggal_mutasi, dibuat_at, id
         LIMIT 100
    "#;
    Ok(sqlx::query_scalar::<_, Uuid>(SQL)
        .bind(tanggal)
        .fetch_all(pool)
        .await?)
}

pub async fn tandai_diterapkan(conn: &mut PgConnection, id: Uuid) -> AppResult<()> {
    sqlx::query(
        "UPDATE mutasi
            SET status = 'diterapkan', diterapkan_at = now(), alasan_gagal = NULL
          WHERE id = $1 AND status = 'terjadwal'",
    )
    .bind(id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn tandai_gagal(pool: &PgPool, id: Uuid, alasan: &str) -> AppResult<()> {
    sqlx::query(
        "UPDATE mutasi
            SET status = 'gagal', alasan_gagal = $2
          WHERE id = $1 AND status = 'terjadwal'",
    )
    .bind(id)
    .bind(alasan)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn batalkan(pool: &PgPool, id: Uuid) -> AppResult<()> {
    let hasil = sqlx::query(
        "UPDATE mutasi
            SET status = 'dibatalkan'
          WHERE id = $1 AND status = 'terjadwal'",
    )
    .bind(id)
    .execute(pool)
    .await?;

    if hasil.rows_affected() == 0 {
        let status: Option<StatusMutasi> =
            sqlx::query_scalar("SELECT status FROM mutasi WHERE id = $1")
                .bind(id)
                .fetch_optional(pool)
                .await?;
        return match status {
            None => Err(AppError::NotFound("Mutasi tidak ditemukan".into())),
            Some(_) => Err(AppError::Conflict(
                "Hanya mutasi berstatus terjadwal yang dapat dibatalkan".into(),
            )),
        };
    }
    Ok(())
}

// -------------------------------------------------------------- arsip keluar

pub async fn list_keluar(
    pool: &PgPool,
    q: Option<&str>,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<MutasiKeluarRow>, i64)> {
    const SELECT: &str = r#"
        SELECT mp.id, mp.mutasi_id, mp.personel_id, COALESCE(p.nrp, '') AS nrp,
               p.nama, p.pangkat, mp.satker_asal_id, sa.nama AS satker_asal_nama,
               mp.instansi_tujuan, m.tanggal_mutasi, m.nomor_sk, m.tanggal_sk,
               m.keterangan, m.diterapkan_at
          FROM mutasi_personel mp
          JOIN mutasi m ON m.id = mp.mutasi_id
          JOIN personel p ON p.id = mp.personel_id
          LEFT JOIN satker sa ON sa.id = mp.satker_asal_id
         WHERE mp.jenis = 'keluar_polda'
           AND m.status = 'diterapkan'
           AND (
                 $1::text IS NULL
                 OR p.nama ILIKE '%' || $1 || '%'
                 OR COALESCE(p.nrp, '') ILIKE '%' || $1 || '%'
                 OR COALESCE(mp.instansi_tujuan, '') ILIKE '%' || $1 || '%'
               )
         ORDER BY m.tanggal_mutasi DESC, p.nama
         LIMIT $2 OFFSET $3
    "#;
    const COUNT: &str = r#"
        SELECT count(*)
          FROM mutasi_personel mp
          JOIN mutasi m ON m.id = mp.mutasi_id
          JOIN personel p ON p.id = mp.personel_id
         WHERE mp.jenis = 'keluar_polda'
           AND m.status = 'diterapkan'
           AND (
                 $1::text IS NULL
                 OR p.nama ILIKE '%' || $1 || '%'
                 OR COALESCE(p.nrp, '') ILIKE '%' || $1 || '%'
                 OR COALESCE(mp.instansi_tujuan, '') ILIKE '%' || $1 || '%'
               )
    "#;

    let rows = sqlx::query_as::<_, MutasiKeluarRow>(SELECT)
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

pub async fn riwayat_personel(
    pool: &PgPool,
    personel_id: Uuid,
) -> AppResult<Vec<RiwayatMutasiRow>> {
    const SQL: &str = r#"
        SELECT m.id AS mutasi_id, m.status, m.tanggal_mutasi, m.nomor_sk, mp.jenis,
               sa.nama AS satker_asal_nama, st.nama AS satker_tujuan_nama,
               mp.instansi_tujuan, mp.unit_tujuan, mp.jabatan_tujuan, m.diterapkan_at
          FROM mutasi_personel mp
          JOIN mutasi m ON m.id = mp.mutasi_id
          LEFT JOIN satker sa ON sa.id = mp.satker_asal_id
          LEFT JOIN satker st ON st.id = mp.satker_tujuan_id
         WHERE mp.personel_id = $1
         ORDER BY m.tanggal_mutasi DESC, m.dibuat_at DESC
    "#;
    Ok(sqlx::query_as::<_, RiwayatMutasiRow>(SQL)
        .bind(personel_id)
        .fetch_all(pool)
        .await?)
}

// ------------------------------------------------------------------ validasi

pub async fn personel_state(
    conn: &mut PgConnection,
    personel_id: Uuid,
) -> AppResult<Option<PersonelMutasiState>> {
    const SQL: &str = r#"
        SELECT p.id, p.nama, COALESCE(p.nrp, '') AS nrp, p.jenis_akun, p.satker_id,
               s.nama AS satker_nama, p.unit, p.jabatan, p.atasan_id, p.is_active,
               p.deleted_at
          FROM personel p
          JOIN satker s ON s.id = p.satker_id
         WHERE p.id = $1
    "#;
    Ok(sqlx::query_as::<_, PersonelMutasiState>(SQL)
        .bind(personel_id)
        .fetch_optional(&mut *conn)
        .await?)
}

pub async fn satker_state(
    conn: &mut PgConnection,
    satker_id: Uuid,
) -> AppResult<Option<SatkerMutasiState>> {
    const SQL: &str = r#"
        SELECT id, nama, is_active, deleted_at
          FROM satker
         WHERE id = $1
    "#;
    Ok(sqlx::query_as::<_, SatkerMutasiState>(SQL)
        .bind(satker_id)
        .fetch_optional(&mut *conn)
        .await?)
}

pub async fn roles_personel(conn: &mut PgConnection, personel_id: Uuid) -> AppResult<Vec<AppRole>> {
    Ok(
        sqlx::query_scalar::<_, AppRole>("SELECT role FROM personel_role WHERE personel_id = $1")
            .bind(personel_id)
            .fetch_all(&mut *conn)
            .await?,
    )
}

pub async fn ada_terjadwal_untuk_personel(
    conn: &mut PgConnection,
    personel_id: Uuid,
) -> AppResult<bool> {
    const SQL: &str = r#"
        SELECT EXISTS (
            SELECT 1
              FROM mutasi_personel mp
              JOIN mutasi m ON m.id = mp.mutasi_id
             WHERE mp.personel_id = $1
               AND m.status = 'terjadwal'
        )
    "#;
    Ok(sqlx::query_scalar::<_, bool>(SQL)
        .bind(personel_id)
        .fetch_one(&mut *conn)
        .await?)
}

pub async fn ada_terjadwal_lebih_awal(
    conn: &mut PgConnection,
    personel_id: Uuid,
    kecuali_mutasi_id: Uuid,
    tanggal_mutasi: NaiveDate,
    dibuat_at: DateTime<Utc>,
) -> AppResult<bool> {
    const SQL: &str = r#"
        SELECT EXISTS (
            SELECT 1
              FROM mutasi_personel mp
              JOIN mutasi m ON m.id = mp.mutasi_id
             WHERE mp.personel_id = $1
               AND m.status = 'terjadwal'
               AND m.id <> $2
               AND (
                     m.tanggal_mutasi < $3
                     OR (m.tanggal_mutasi = $3 AND m.dibuat_at < $4)
                   )
        )
    "#;
    Ok(sqlx::query_scalar::<_, bool>(SQL)
        .bind(personel_id)
        .bind(kecuali_mutasi_id)
        .bind(tanggal_mutasi)
        .bind(dibuat_at)
        .fetch_one(&mut *conn)
        .await?)
}

// -------------------------------------------------------------------- apply

pub async fn pindahkan_personel(
    conn: &mut PgConnection,
    personel_id: Uuid,
    satker_tujuan_id: Uuid,
    satker_asal_id: Uuid,
    unit_tujuan: Option<&str>,
    jabatan_tujuan: Option<&str>,
    atasan_tujuan_id: Option<Uuid>,
) -> AppResult<()> {
    const SQL: &str = r#"
        UPDATE personel
           SET satker_id = $2,
               unit = COALESCE($3, unit),
               jabatan = COALESCE($4, jabatan),
               atasan_id = CASE
                   WHEN $5::uuid IS NOT NULL THEN $5
                   WHEN atasan_id IS NOT NULL AND EXISTS (
                       SELECT 1 FROM personel a
                        WHERE a.id = personel.atasan_id AND a.satker_id = $6
                   ) THEN NULL
                   ELSE atasan_id
               END
         WHERE id = $1 AND deleted_at IS NULL
    "#;
    sqlx::query(SQL)
        .bind(personel_id)
        .bind(satker_tujuan_id)
        .bind(unit_tujuan)
        .bind(jabatan_tujuan)
        .bind(atasan_tujuan_id)
        .bind(satker_asal_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn nonaktifkan_personel(conn: &mut PgConnection, personel_id: Uuid) -> AppResult<()> {
    sqlx::query(
        "UPDATE personel
            SET is_active = false, atasan_id = NULL
          WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(personel_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn lepas_bawahan_di_satker(
    conn: &mut PgConnection,
    atasan_id: Uuid,
    satker_id: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE personel
            SET atasan_id = NULL
          WHERE atasan_id = $1 AND satker_id = $2 AND deleted_at IS NULL",
    )
    .bind(atasan_id)
    .bind(satker_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn lepas_bawahan_semua(conn: &mut PgConnection, atasan_id: Uuid) -> AppResult<()> {
    sqlx::query(
        "UPDATE personel
            SET atasan_id = NULL
          WHERE atasan_id = $1 AND deleted_at IS NULL",
    )
    .bind(atasan_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn hapus_penempatan_ph(conn: &mut PgConnection, personel_id: Uuid) -> AppResult<()> {
    sqlx::query("DELETE FROM penempatan_ph WHERE personel_id = $1")
        .bind(personel_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn hapus_jadwal_ph_mulai(
    conn: &mut PgConnection,
    personel_id: Uuid,
    tanggal: NaiveDate,
) -> AppResult<()> {
    const SQL: &str = r#"
        DELETE FROM jadwal_ph_personel jp
         USING jadwal_ph j
         WHERE jp.jadwal_ph_id = j.id
           AND jp.personel_id = $1
           AND j.tanggal >= $2
    "#;
    sqlx::query(SQL)
        .bind(personel_id)
        .bind(tanggal)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn hapus_role_scope(
    conn: &mut PgConnection,
    personel_id: Uuid,
    scope_satker_id: Uuid,
) -> AppResult<()> {
    sqlx::query(
        "DELETE FROM personel_role
          WHERE personel_id = $1 AND scope_satker_id = $2",
    )
    .bind(personel_id)
    .bind(scope_satker_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn hapus_semua_role(conn: &mut PgConnection, personel_id: Uuid) -> AppResult<()> {
    sqlx::query("DELETE FROM personel_role WHERE personel_id = $1")
        .bind(personel_id)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub async fn cabut_refresh_token(conn: &mut PgConnection, personel_id: Uuid) -> AppResult<()> {
    sqlx::query(
        "UPDATE refresh_token
            SET revoked_at = now()
          WHERE personel_id = $1 AND revoked_at IS NULL",
    )
    .bind(personel_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}
