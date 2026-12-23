-- 0041_mutasi.sql
-- Mutasi personel: dalam Polda (pindah satker) dan keluar Polda (nonaktif).
-- Satu batch/SK dapat berisi banyak personel dengan tujuan berbeda per baris.

CREATE TYPE mutasi_status AS ENUM ('terjadwal', 'diterapkan', 'dibatalkan', 'gagal');
CREATE TYPE mutasi_jenis AS ENUM ('dalam_polda', 'keluar_polda');

CREATE TABLE mutasi (
    id             uuid PRIMARY KEY,
    nomor_sk       text,
    tanggal_sk     date,
    tanggal_mutasi date NOT NULL,
    keterangan     text,
    status         mutasi_status NOT NULL DEFAULT 'terjadwal',
    dibuat_oleh    uuid REFERENCES personel (id) ON DELETE SET NULL,
    dibuat_at      timestamptz NOT NULL DEFAULT now(),
    diterapkan_at  timestamptz,
    alasan_gagal   text,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX mutasi_status_tanggal_idx ON mutasi (status, tanggal_mutasi);
CREATE TRIGGER mutasi_touch BEFORE UPDATE ON mutasi
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE mutasi_personel (
    id               uuid PRIMARY KEY,
    mutasi_id        uuid NOT NULL REFERENCES mutasi (id) ON DELETE CASCADE,
    personel_id      uuid NOT NULL REFERENCES personel (id) ON DELETE RESTRICT,
    jenis            mutasi_jenis NOT NULL,
    satker_asal_id   uuid REFERENCES satker (id) ON DELETE SET NULL,
    unit_asal        text,
    jabatan_asal     text,
    atasan_asal_id   uuid REFERENCES personel (id) ON DELETE SET NULL,
    satker_tujuan_id uuid REFERENCES satker (id) ON DELETE SET NULL,
    instansi_tujuan  text,
    unit_tujuan      text,
    jabatan_tujuan   text,
    atasan_tujuan_id uuid REFERENCES personel (id) ON DELETE SET NULL,
    created_at       timestamptz NOT NULL DEFAULT now(),
    UNIQUE (mutasi_id, personel_id),
    CHECK (
        (jenis = 'dalam_polda' AND satker_tujuan_id IS NOT NULL)
        OR (
            jenis = 'keluar_polda'
            AND instansi_tujuan IS NOT NULL
            AND btrim(instansi_tujuan) <> ''
        )
    )
);

CREATE INDEX mutasi_personel_mutasi_idx ON mutasi_personel (mutasi_id);
CREATE INDEX mutasi_personel_personel_idx ON mutasi_personel (personel_id);
