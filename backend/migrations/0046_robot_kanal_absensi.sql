-- ============================================================================
-- 0046_robot_kanal_absensi.sql
--
-- Kanal absensi yang dicatat Robot Absensi dapat diatur per anggota
-- (`android` atau `ios`) agar laporan dashboard menampilkan kanal perangkat
-- seperti absensi biasa, bukan kanal `robot`.
-- ============================================================================

ALTER TABLE robot_personel
    ADD COLUMN IF NOT EXISTS kanal_absensi text NOT NULL DEFAULT 'android';

ALTER TABLE robot_personel
    DROP CONSTRAINT IF EXISTS robot_personel_kanal_absensi_check;

ALTER TABLE robot_personel
    ADD CONSTRAINT robot_personel_kanal_absensi_check
    CHECK (kanal_absensi IN ('android', 'ios'));
