-- ============================================================================
-- 0025_personel_foto_wajah.sql
--
-- Menyimpan banyak foto wajah per personel untuk kebutuhan pencocokan wajah
-- (face classification) pada tahap berikutnya. Foto profil tunggal pada
-- `personel.foto_path` tetap dipakai untuk avatar.
-- ============================================================================

CREATE TABLE IF NOT EXISTS personel_foto_wajah (
    id          uuid PRIMARY KEY,
    personel_id uuid NOT NULL REFERENCES personel (id) ON DELETE CASCADE,
    foto_path   text NOT NULL,
    created_by  uuid REFERENCES personel (id) ON DELETE SET NULL,
    created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS personel_foto_wajah_personel_idx
    ON personel_foto_wajah (personel_id, created_at DESC);
