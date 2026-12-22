-- ============================================================================
-- 0038_absensi_ph_liveness.sql
--
-- Metadata active liveness (kedip + tengok) untuk selfie Strong Point:
--  * liveness_passed    : true lulus tantangan, false gagal/fallback unggah
--                         tanpa liveness, NULL untuk klien lama;
--  * liveness_challenge : nama tantangan, mis. "kedip_tengok" atau "unggah_file";
--  * liveness_skor      : skor keyakinan 0..1.
--
-- Nilai false menandai absensi_ph `perlu_verifikasi` agar dapat diperiksa atasan.
-- ============================================================================

ALTER TABLE absensi_ph
    ADD COLUMN IF NOT EXISTS liveness_passed boolean,
    ADD COLUMN IF NOT EXISTS liveness_challenge text,
    ADD COLUMN IF NOT EXISTS liveness_skor numeric(4, 3);
