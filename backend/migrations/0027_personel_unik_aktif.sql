-- ============================================================================
-- 0027_personel_unik_aktif.sql
--
-- NRP dan username hanya unik untuk personel yang belum dihapus. Dengan begitu
-- NRP/username dapat dipakai ulang setelah data personel dihapus (soft delete),
-- konsisten dengan query aplikasi yang selalu memfilter deleted_at IS NULL.
-- ============================================================================

DROP INDEX IF EXISTS personel_nrp_unik;
CREATE UNIQUE INDEX personel_nrp_unik
    ON personel (nrp)
    WHERE nrp IS NOT NULL AND deleted_at IS NULL;

DROP INDEX IF EXISTS personel_username_unik;
CREATE UNIQUE INDEX personel_username_unik
    ON personel (lower(username))
    WHERE username IS NOT NULL AND deleted_at IS NULL;
