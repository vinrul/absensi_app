-- ============================================================================
-- 0024_default_radius_20.sql
--
-- Default radius titik dinas dan strong point menjadi 20 meter.
-- Baris yang sudah ada tidak diubah; admin global/Polda tetap dapat
-- menyesuaikan radius setiap titik menjadi lebih besar atau lebih kecil.
-- ============================================================================

ALTER TABLE titik_dinas
    ALTER COLUMN radius_m SET DEFAULT 20;

ALTER TABLE strong_point
    ALTER COLUMN radius_m SET DEFAULT 20;
