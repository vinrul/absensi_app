-- ============================================================================
-- 0028_jadwal_ph_sesuai_penempatan.sql
--
-- Jadwal yang disusun dari tab Penempatan Anggota tidak mengikat satu titik.
-- Personel memilih titik terdekat di antara titik penempatannya saat check-in.
-- Kolom strong_point_id tetap dipakai sebagai titik utama/placeholder agar
-- skema dan tampilan jadwal lama tetap kompatibel.
-- ============================================================================

ALTER TABLE jadwal_ph
    ADD COLUMN IF NOT EXISTS sesuai_penempatan boolean NOT NULL DEFAULT false;
