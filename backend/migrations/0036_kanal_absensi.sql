-- Kanal klien yang dipakai saat absensi (web/android/personel_web/ios) untuk
-- kebutuhan audit di dashboard admin. Data lama dibiarkan NULL.
ALTER TABLE refresh_token
    ADD COLUMN IF NOT EXISTS kanal text;

ALTER TABLE refresh_token
    DROP CONSTRAINT IF EXISTS refresh_token_kanal_check;
ALTER TABLE refresh_token
    ADD CONSTRAINT refresh_token_kanal_check
    CHECK (kanal IS NULL OR kanal IN ('web', 'android', 'personel_web', 'ios'));

ALTER TABLE absensi
    ADD COLUMN IF NOT EXISTS kanal text;

ALTER TABLE absensi
    DROP CONSTRAINT IF EXISTS absensi_kanal_check;
ALTER TABLE absensi
    ADD CONSTRAINT absensi_kanal_check
    CHECK (kanal IS NULL OR kanal IN ('web', 'android', 'personel_web', 'ios'));

ALTER TABLE absensi_ph
    ADD COLUMN IF NOT EXISTS kanal text;

ALTER TABLE absensi_ph
    DROP CONSTRAINT IF EXISTS absensi_ph_kanal_check;
ALTER TABLE absensi_ph
    ADD CONSTRAINT absensi_ph_kanal_check
    CHECK (kanal IS NULL OR kanal IN ('web', 'android', 'personel_web', 'ios'));
