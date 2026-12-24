-- 0043_akses_web_personel.sql
-- Allowlist personel yang boleh login ke kanal web personel (`client=personel_web`).

CREATE TABLE IF NOT EXISTS akses_web_personel (
    personel_id      uuid PRIMARY KEY REFERENCES personel (id) ON DELETE CASCADE,
    aktif            boolean NOT NULL DEFAULT true,
    keterangan       text,
    berlaku_sampai   date,
    ditambahkan_oleh uuid REFERENCES personel (id) ON DELETE SET NULL,
    ditambahkan_at   timestamptz NOT NULL DEFAULT now(),
    diubah_at        timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS akses_web_personel_aktif_idx
    ON akses_web_personel (aktif)
    WHERE aktif;
