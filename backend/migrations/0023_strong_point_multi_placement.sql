-- ============================================================================
-- 0023_strong_point_multi_placement.sql
--
-- Satu anggota kini boleh ditempatkan pada beberapa titik strong point.
-- Constraint lama (satu anggota = satu titik) diganti dengan keunikan
-- pasangan anggota + titik agar penempatan ganda pada titik yang sama tetap
-- ditolak.
-- ============================================================================

ALTER TABLE penempatan_ph
    DROP CONSTRAINT IF EXISTS penempatan_ph_personel_key;

CREATE UNIQUE INDEX IF NOT EXISTS penempatan_ph_unik
    ON penempatan_ph (personel_id, strong_point_id);

CREATE INDEX IF NOT EXISTS penempatan_ph_titik_idx
    ON penempatan_ph (strong_point_id);
