-- Titik apel global: boleh dipakai semua satker. Apel dihitung sebagai
-- Dinas Kantor; titik apel hanya menggantikan check-in, bukan status baru.
CREATE TABLE titik_apel (
    id uuid PRIMARY KEY,
    nama text NOT NULL,
    latitude numeric(10, 7) NOT NULL,
    longitude numeric(10, 7) NOT NULL,
    radius_m integer NOT NULL DEFAULT 20,
    is_active boolean NOT NULL DEFAULT true,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    deleted_at timestamptz
);

CREATE TRIGGER titik_apel_touch
    BEFORE UPDATE ON titik_apel
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE absensi
    ADD COLUMN titik_apel_id uuid REFERENCES titik_apel(id) ON DELETE SET NULL;

CREATE INDEX absensi_titik_apel_idx ON absensi (titik_apel_id);
