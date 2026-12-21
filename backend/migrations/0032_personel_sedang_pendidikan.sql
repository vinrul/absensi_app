-- ============================================================================
-- 0032_personel_sedang_pendidikan.sql
--
-- Penanda admin bahwa personel sedang mengikuti pendidikan. Hanya personel
-- yang ditandai yang dapat memilih status absensi `pendidikan`.
-- ============================================================================

ALTER TABLE personel
    ADD COLUMN IF NOT EXISTS sedang_pendidikan boolean NOT NULL DEFAULT false;
