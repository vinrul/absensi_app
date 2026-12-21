-- ============================================================================
-- 0030_status_pendidikan_lepas_dinas.sql
--
-- Dua status kehadiran baru:
--  * pendidikan   : personel yang ditandai admin sedang mengikuti pendidikan;
--  * lepas_dinas : hari libur/jatah istirahat setelah piket, dicatat sebagai
--                   hadir (bukan TA) dan cukup check-in + selfie.
--
-- Nilai enum ditambahkan pada migrasi tersendiri (jebakan PostgreSQL:
-- ALTER TYPE ... ADD VALUE tidak boleh satu transaksi dengan pemakaiannya).
-- ============================================================================

ALTER TYPE status_kehadiran ADD VALUE IF NOT EXISTS 'pendidikan';
ALTER TYPE status_kehadiran ADD VALUE IF NOT EXISTS 'lepas_dinas';
