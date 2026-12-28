-- ============================================================================
-- 0047_robot_jadwal_dinas_luar.sql
--
-- Menambahkan status `dinas_luar` pada jadwal Robot Absensi. Jadwal dinas
-- luar memiliki jam check-in/check-out dan koordinat lokasi seperti Operasi,
-- sehingga robot dapat mencatat absensi Dinas Luar di luar radius kantor.
-- ============================================================================

ALTER TABLE robot_jadwal
    DROP CONSTRAINT IF EXISTS robot_jadwal_status_check;

ALTER TABLE robot_jadwal
    ADD CONSTRAINT robot_jadwal_status_check
    CHECK (status IN ('ph', 'operasi', 'dinas_luar', 'izin', 'cuti', 'sakit'));
