-- Pilihan lanjutan setelah check-out strong point pagi:
--  * absensi_ph.lanjut_status = dinas_kantor | dinas_luar (NULL = selesai);
--  * baris lanjutan pada absensi (status dinas_kantor/dinas_luar) dibuat
--    otomatis dengan lanjut_dari_ph = true sehingga check-out di akhir hari
--    memakai alur Dinas Kantor / Dinas Luar yang sudah ada.
ALTER TABLE absensi_ph
    ADD COLUMN IF NOT EXISTS lanjut_status status_kehadiran;

ALTER TABLE absensi_ph
    DROP CONSTRAINT IF EXISTS absensi_ph_lanjut_status_check;
ALTER TABLE absensi_ph
    ADD CONSTRAINT absensi_ph_lanjut_status_check
    CHECK (
        lanjut_status IS NULL
        OR lanjut_status IN ('dinas_kantor', 'dinas_luar')
    );

ALTER TABLE absensi
    ADD COLUMN IF NOT EXISTS lanjut_dari_ph boolean NOT NULL DEFAULT false;

CREATE INDEX IF NOT EXISTS absensi_lanjut_ph_idx
    ON absensi (personel_id, tanggal)
    WHERE lanjut_dari_ph;
