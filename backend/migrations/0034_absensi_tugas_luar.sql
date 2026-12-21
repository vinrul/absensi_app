-- Check-out Dinas Kantor di luar kantor (tugas luar) dalam satu siklus absensi.
-- Baris pulang Dinas Kantor dengan tugas_luar = true menandai personel
-- meninggalkan kantor untuk tugas luar dan check-out di luar radius.
ALTER TABLE absensi
    ADD COLUMN IF NOT EXISTS tugas_luar boolean NOT NULL DEFAULT false;
