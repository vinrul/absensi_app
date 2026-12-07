-- ============================================================================
-- 0021_lokasi_personel.sql
--
-- Titik lokasi personel yang dikirim berkala oleh aplikasi Android (1 jam).
-- Hanya menyimpan titik terakhir per personel untuk halaman tracking; riwayat
-- tetap tersimpan agar dapat diaudit dalam batas retensi.
-- ============================================================================

CREATE TABLE IF NOT EXISTS lokasi_personel (
    id              uuid PRIMARY KEY,
    personel_id     uuid NOT NULL REFERENCES personel (id) ON DELETE CASCADE,
    satker_id       uuid NOT NULL REFERENCES satker (id) ON DELETE CASCADE,
    captured_at     timestamptz NOT NULL,
    diterima_at     timestamptz NOT NULL DEFAULT now(),
    latitude        numeric(10, 7) NOT NULL,
    longitude       numeric(10, 7) NOT NULL,
    akurasi_m       numeric(7, 1),
    is_mock_suspect boolean NOT NULL DEFAULT false
);

CREATE INDEX IF NOT EXISTS lokasi_personel_personel_waktu_idx
    ON lokasi_personel (personel_id, captured_at DESC);

CREATE INDEX IF NOT EXISTS lokasi_personel_satker_waktu_idx
    ON lokasi_personel (satker_id, captured_at DESC);
