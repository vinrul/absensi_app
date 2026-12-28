-- ============================================================================
-- 0045_robot_absensi.sql
--
-- Aplikasi Robot Absensi (terpisah dari dashboard dan web personel):
--  * kanal login/absensi baru `robot`;
--  * daftar personel yang dikelola robot beserta rentang jam dinas kantor;
--  * foto wajah referensi khusus robot (sudah dipotong pas wajah);
--  * jadwal status selain dinas kantor (PH, operasi, izin, cuti, sakit);
--  * rencana aksi harian yang dijalankan penjadwal latar belakang.
-- ============================================================================

-- Kanal `robot` pada sesi login dan baris absensi (audit).
ALTER TABLE refresh_token DROP CONSTRAINT IF EXISTS refresh_token_kanal_check;
ALTER TABLE refresh_token
    ADD CONSTRAINT refresh_token_kanal_check
    CHECK (kanal IS NULL OR kanal IN ('web', 'android', 'personel_web', 'ios', 'robot'));

ALTER TABLE absensi DROP CONSTRAINT IF EXISTS absensi_kanal_check;
ALTER TABLE absensi
    ADD CONSTRAINT absensi_kanal_check
    CHECK (kanal IS NULL OR kanal IN ('web', 'android', 'personel_web', 'ios', 'robot'));

ALTER TABLE absensi_ph DROP CONSTRAINT IF EXISTS absensi_ph_kanal_check;
ALTER TABLE absensi_ph
    ADD CONSTRAINT absensi_ph_kanal_check
    CHECK (kanal IS NULL OR kanal IN ('web', 'android', 'personel_web', 'ios', 'robot'));

-- ---------------------------------------------------------------- personel robot
CREATE TABLE IF NOT EXISTS robot_personel (
    personel_id         uuid PRIMARY KEY REFERENCES personel (id) ON DELETE CASCADE,
    aktif               boolean NOT NULL DEFAULT true,
    jam_masuk_mulai     time NOT NULL DEFAULT '07:00',
    jam_masuk_selesai   time NOT NULL DEFAULT '07:30',
    jam_pulang_mulai    time NOT NULL DEFAULT '16:00',
    jam_pulang_selesai  time NOT NULL DEFAULT '16:30',
    dibuat_oleh         uuid REFERENCES personel (id) ON DELETE SET NULL,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT robot_personel_jam_masuk_check
        CHECK (jam_masuk_selesai >= jam_masuk_mulai),
    CONSTRAINT robot_personel_jam_pulang_check
        CHECK (jam_pulang_selesai >= jam_pulang_mulai)
);

CREATE TRIGGER robot_personel_touch
    BEFORE UPDATE ON robot_personel
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ------------------------------------------------------- foto wajah referensi robot
CREATE TABLE IF NOT EXISTS robot_foto_wajah (
    id           uuid PRIMARY KEY,
    personel_id  uuid NOT NULL REFERENCES robot_personel (personel_id) ON DELETE CASCADE,
    foto_path    text NOT NULL,
    nama_berkas  text,
    dibuat_oleh  uuid REFERENCES personel (id) ON DELETE SET NULL,
    created_at   timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS robot_foto_wajah_personel_idx
    ON robot_foto_wajah (personel_id, created_at, id);

-- ------------------------------------------------------------- jadwal status robot
CREATE TABLE IF NOT EXISTS robot_jadwal (
    id                uuid PRIMARY KEY,
    personel_id       uuid NOT NULL REFERENCES robot_personel (personel_id) ON DELETE CASCADE,
    tanggal           date NOT NULL,
    status            status_kehadiran NOT NULL,
    jam_mulai         time,
    jam_selesai       time,
    strong_point_id   uuid REFERENCES strong_point (id) ON DELETE SET NULL,
    titik_operasi_id  uuid REFERENCES titik_operasi (id) ON DELETE SET NULL,
    latitude          numeric(10, 7),
    longitude         numeric(10, 7),
    jadwal_ph_id      uuid REFERENCES jadwal_ph (id) ON DELETE SET NULL,
    catatan           text,
    dibuat_oleh       uuid REFERENCES personel (id) ON DELETE SET NULL,
    created_at        timestamptz NOT NULL DEFAULT now(),
    updated_at        timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT robot_jadwal_status_check
        CHECK (status IN ('ph', 'operasi', 'izin', 'cuti', 'sakit'))
);

CREATE INDEX IF NOT EXISTS robot_jadwal_personel_tanggal_idx
    ON robot_jadwal (personel_id, tanggal);

CREATE TRIGGER robot_jadwal_touch
    BEFORE UPDATE ON robot_jadwal
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- ------------------------------------------------------ rencana / log aksi robot
CREATE TABLE IF NOT EXISTS robot_aksi (
    id              uuid PRIMARY KEY,
    personel_id     uuid NOT NULL REFERENCES robot_personel (personel_id) ON DELETE CASCADE,
    tanggal         date NOT NULL,
    sesi_key        text NOT NULL,
    jadwal_id       uuid REFERENCES robot_jadwal (id) ON DELETE CASCADE,
    sumber          text NOT NULL CHECK (sumber IN ('dinas_kantor', 'jadwal')),
    status          status_kehadiran NOT NULL,
    jenis           absensi_jenis NOT NULL,
    rencana_at      timestamptz NOT NULL,
    dijalankan_at   timestamptz,
    hasil           text NOT NULL DEFAULT 'menunggu'
                    CHECK (hasil IN ('menunggu', 'berjalan', 'berhasil', 'gagal', 'dilewati')),
    pesan           text,
    absensi_id      uuid,
    absensi_ph_id   uuid,
    data            jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    UNIQUE (personel_id, tanggal, sesi_key)
);

CREATE INDEX IF NOT EXISTS robot_aksi_jadwal_idx
    ON robot_aksi (tanggal, rencana_at);

CREATE INDEX IF NOT EXISTS robot_aksi_menunggu_idx
    ON robot_aksi (rencana_at)
    WHERE hasil IN ('menunggu', 'berjalan');

CREATE TRIGGER robot_aksi_touch
    BEFORE UPDATE ON robot_aksi
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
