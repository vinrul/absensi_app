-- 0040_face_match.sql
-- Embedding wajah referensi (dari personel_foto_wajah) dan hasil face match
-- pada absensi harian serta absensi strong point.

CREATE TABLE IF NOT EXISTS personel_wajah_embedding (
    id           uuid PRIMARY KEY,
    foto_id      uuid NOT NULL REFERENCES personel_foto_wajah (id) ON DELETE CASCADE,
    personel_id  uuid NOT NULL REFERENCES personel (id) ON DELETE CASCADE,
    model        text NOT NULL,
    dimensi      integer NOT NULL,
    embedding    double precision[] NOT NULL DEFAULT '{}',
    jumlah_wajah integer NOT NULL DEFAULT 0,
    det_score    double precision,
    bbox         double precision[],
    lebar        integer,
    tinggi       integer,
    status       text NOT NULL DEFAULT 'siap'
                 CHECK (status IN ('siap', 'ditolak', 'gagal')),
    alasan       text,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    UNIQUE (foto_id, model)
);

CREATE INDEX IF NOT EXISTS personel_wajah_embedding_siap_idx
    ON personel_wajah_embedding (personel_id, model)
    WHERE status = 'siap';
CREATE INDEX IF NOT EXISTS personel_wajah_embedding_personel_idx
    ON personel_wajah_embedding (personel_id);

CREATE TRIGGER personel_wajah_embedding_touch
    BEFORE UPDATE ON personel_wajah_embedding
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

ALTER TABLE absensi
    ADD COLUMN IF NOT EXISTS face_match_skor double precision,
    ADD COLUMN IF NOT EXISTS face_match_lulus boolean,
    ADD COLUMN IF NOT EXISTS face_match_model text,
    ADD COLUMN IF NOT EXISTS face_match_foto_id uuid
        REFERENCES personel_foto_wajah (id) ON DELETE SET NULL;

ALTER TABLE absensi_ph
    ADD COLUMN IF NOT EXISTS face_match_skor double precision,
    ADD COLUMN IF NOT EXISTS face_match_lulus boolean,
    ADD COLUMN IF NOT EXISTS face_match_model text,
    ADD COLUMN IF NOT EXISTS face_match_foto_id uuid
        REFERENCES personel_foto_wajah (id) ON DELETE SET NULL;
