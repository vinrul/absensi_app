-- ============================================================================
-- 0029_pengaturan_jam_buka.sql
--
-- Pengaturan global jendela buka absensi kantor dan strong point.
-- Masing-masing menyimpan berapa menit sebelum jam masuk satker / jam mulai
-- sesi strong point check-in dibuka. Default 30 menit agar perilaku lama
-- tetap sama. Hanya admin_sistem (superuser) yang dapat mengubahnya lewat
-- dashboard; baris tunggal dijaga oleh CHECK (id = 1).
-- ============================================================================

CREATE TABLE IF NOT EXISTS pengaturan_absensi (
    id SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    menit_buka_absensi INTEGER NOT NULL DEFAULT 30
        CHECK (menit_buka_absensi BETWEEN 0 AND 240),
    menit_buka_strong_point INTEGER NOT NULL DEFAULT 30
        CHECK (menit_buka_strong_point BETWEEN 0 AND 240),
    diperbarui_oleh UUID REFERENCES personel(id) ON DELETE SET NULL,
    diperbarui_pada TIMESTAMPTZ
);

INSERT INTO pengaturan_absensi (id)
VALUES (1)
ON CONFLICT (id) DO NOTHING;
