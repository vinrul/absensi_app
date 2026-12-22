-- 0039_push_notifikasi.sql
-- Token perangkat Firebase Cloud Messaging (Android/iOS/web personel) dan
-- log pengiriman pengingat agar penjadwal idempoten.

CREATE TABLE personel_push_token (
    id          uuid PRIMARY KEY,
    personel_id uuid NOT NULL REFERENCES personel (id) ON DELETE CASCADE,
    token       text NOT NULL UNIQUE,
    platform    text NOT NULL CHECK (platform IN ('android', 'ios', 'web')),
    device_id   text,
    is_active   boolean NOT NULL DEFAULT true,
    last_error  text,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX personel_push_token_aktif_idx
    ON personel_push_token (personel_id) WHERE is_active;
CREATE INDEX personel_push_token_personel_idx
    ON personel_push_token (personel_id);

CREATE TRIGGER personel_push_token_touch
    BEFORE UPDATE ON personel_push_token
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Satu baris per pengingat per orang. Unique constraint mencegah notifikasi
-- ganda saat penjadwal berjalan berulang atau beberapa instance server.
CREATE TABLE push_terkirim (
    id              uuid PRIMARY KEY,
    personel_id     uuid NOT NULL REFERENCES personel (id) ON DELETE CASCADE,
    jenis           text NOT NULL,
    acuan           text NOT NULL,
    judul           text NOT NULL,
    body            text NOT NULL,
    jumlah_token    integer NOT NULL DEFAULT 0,
    jumlah_berhasil integer NOT NULL DEFAULT 0,
    status          text NOT NULL DEFAULT 'diproses',
    detail          text,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    UNIQUE (personel_id, jenis, acuan)
);

CREATE INDEX push_terkirim_created_idx ON push_terkirim (created_at DESC);

CREATE TRIGGER push_terkirim_touch
    BEFORE UPDATE ON push_terkirim
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
