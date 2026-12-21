-- ============================================================================
-- 0033_absensi_liveness.sql
--
-- Metadata active liveness (deteksi gerakan wajah langsung di perangkat kamera)
-- untuk selfie absensi:
--  * liveness_passed    : true lulus tantangan, false gagal/fallback tanpa
--                         liveness, NULL untuk klien lama yang belum mengirim;
--  * liveness_challenge : nama tantangan, mis. "kedip_tengok";
--  * liveness_skor      : skor keyakinan 0..1.
--
-- Nilai false menandai absensi `perlu_verifikasi` agar dapat diperiksa atasan.
-- ============================================================================

ALTER TABLE absensi
    ADD COLUMN IF NOT EXISTS liveness_passed boolean,
    ADD COLUMN IF NOT EXISTS liveness_challenge text,
    ADD COLUMN IF NOT EXISTS liveness_skor numeric(4, 3);
