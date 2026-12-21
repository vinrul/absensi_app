-- ============================================================================
-- 0037_operasi.sql
--
-- Modul Operasi:
--  * `operasi` menyimpan nama dan rentang tanggal pelaksanaan operasi;
--  * `titik_operasi` menyimpan titik lokasi (radius) milik satu operasi.
-- Rekap operasi membandingkan absensi berstatus `operasi` dengan titik operasi
-- terdekat pada operasi yang dipilih.
-- ============================================================================

CREATE TABLE IF NOT EXISTS operasi (
    id              uuid PRIMARY KEY,
    nama            text NOT NULL,
    tanggal_mulai   date NOT NULL,
    tanggal_selesai date NOT NULL,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    deleted_at      timestamptz,
    CONSTRAINT operasi_rentang_sah CHECK (tanggal_selesai >= tanggal_mulai)
);

CREATE TRIGGER operasi_touch
    BEFORE UPDATE ON operasi
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE INDEX IF NOT EXISTS operasi_tanggal_idx
    ON operasi (tanggal_mulai, tanggal_selesai)
    WHERE deleted_at IS NULL;

CREATE TABLE IF NOT EXISTS titik_operasi (
    id          uuid PRIMARY KEY,
    operasi_id  uuid NOT NULL REFERENCES operasi (id) ON DELETE CASCADE,
    nama        text NOT NULL,
    alamat      text,
    latitude    numeric(10, 7) NOT NULL,
    longitude   numeric(10, 7) NOT NULL,
    radius_m    integer NOT NULL DEFAULT 20,
    is_active   boolean NOT NULL DEFAULT true,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    deleted_at  timestamptz
);

CREATE TRIGGER titik_operasi_touch
    BEFORE UPDATE ON titik_operasi
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE INDEX IF NOT EXISTS titik_operasi_operasi_idx
    ON titik_operasi (operasi_id)
    WHERE deleted_at IS NULL;
