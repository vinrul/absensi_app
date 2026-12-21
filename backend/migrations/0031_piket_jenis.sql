-- ============================================================================
-- 0031_piket_jenis.sql
--
-- Sub-jenis untuk status Piket/Shift:
--  * delapan_jam, dua_belas_jam, dua_puluh_empat_jam : piket berdurasi;
--  * bebas : kegiatan piket fleksibel, cukup check-in (tanpa check-out).
--
-- Kolom disimpan pada baris check-in dan check-out agar laporan dapat
-- menghitung kurang/pulang cepat berdasarkan pilihan piket. Baris Piket lama
-- dianggap piket 24 jam (batas check-out 24 jam + 1 jam seperti sebelumnya).
-- ============================================================================

CREATE TYPE piket_jenis AS ENUM (
    'delapan_jam',
    'dua_belas_jam',
    'dua_puluh_empat_jam',
    'bebas'
);

ALTER TABLE absensi ADD COLUMN IF NOT EXISTS piket_jenis piket_jenis;

UPDATE absensi
   SET piket_jenis = 'dua_puluh_empat_jam'
 WHERE status_kehadiran = 'piket'
   AND piket_jenis IS NULL;
