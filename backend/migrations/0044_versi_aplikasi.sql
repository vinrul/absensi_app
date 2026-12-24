-- 0044_versi_aplikasi.sql
-- Kebijakan versi minimum aplikasi Android/iOS per platform & kanal distribusi.
-- Seed mengikuti versi yang sudah tersedia saat rilis jembatan (Android 7/1.5.0,
-- iOS 3/1.0.2). Superuser memperbarui lewat dashboard Pengaturan → Versi Aplikasi.

CREATE TABLE IF NOT EXISTS versi_aplikasi (
    id                  uuid PRIMARY KEY,
    platform            text NOT NULL CHECK (platform IN ('android', 'ios')),
    channel             text NOT NULL CHECK (channel IN ('play', 'apk', 'appstore')),
    min_version_code    integer NOT NULL CHECK (min_version_code >= 1),
    min_version_name    text NOT NULL,
    latest_version_code integer NOT NULL CHECK (latest_version_code >= 1),
    latest_version_name text NOT NULL,
    store_url           text,
    apk_url             text,
    apk_sha256          text,
    apk_size_bytes      bigint,
    catatan_rilis       text,
    aktif               boolean NOT NULL DEFAULT true,
    diubah_oleh         uuid REFERENCES personel (id) ON DELETE SET NULL,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    UNIQUE (platform, channel),
    CHECK (min_version_code <= latest_version_code),
    CHECK (platform <> 'ios' OR channel = 'appstore'),
    CHECK (platform <> 'android' OR channel IN ('play', 'apk')),
    CHECK (channel <> 'apk' OR (apk_url IS NOT NULL AND apk_url <> ''))
);

CREATE TRIGGER versi_aplikasi_touch BEFORE UPDATE ON versi_aplikasi
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

INSERT INTO versi_aplikasi
    (id, platform, channel, min_version_code, min_version_name,
     latest_version_code, latest_version_name, store_url, apk_url)
VALUES
    ('00000000-0000-4000-8000-000000000041', 'android', 'play', 7, '1.5.0', 7, '1.5.0',
     'https://play.google.com/store/apps/details?id=id.jagradewata.siapbali', NULL),
    ('00000000-0000-4000-8000-000000000042', 'android', 'apk', 7, '1.5.0', 7, '1.5.0',
     NULL, 'https://absensi.jagradewata.id/download/siap-bali-1.5.0.apk'),
    ('00000000-0000-4000-8000-000000000043', 'ios', 'appstore', 3, '1.0.2', 3, '1.0.2',
     'https://apps.apple.com/id/app/id6846654876', NULL)
ON CONFLICT (platform, channel) DO NOTHING;

-- Identitas versi klien disimpan pada sesi refresh agar pengecekan tetap bisa
-- dilakukan saat refresh token meskipun header versi tidak dikirim.
ALTER TABLE refresh_token
    ADD COLUMN IF NOT EXISTS app_platform text;
ALTER TABLE refresh_token
    ADD COLUMN IF NOT EXISTS app_channel text;
ALTER TABLE refresh_token
    ADD COLUMN IF NOT EXISTS app_version_code integer;

ALTER TABLE refresh_token
    DROP CONSTRAINT IF EXISTS refresh_token_app_platform_check;
ALTER TABLE refresh_token
    ADD CONSTRAINT refresh_token_app_platform_check
    CHECK (app_platform IS NULL OR app_platform IN ('android', 'ios'));

ALTER TABLE refresh_token
    DROP CONSTRAINT IF EXISTS refresh_token_app_channel_check;
ALTER TABLE refresh_token
    ADD CONSTRAINT refresh_token_app_channel_check
    CHECK (app_channel IS NULL OR app_channel IN ('play', 'apk', 'appstore'));
