-- Beberapa entri audit contoh agar halaman Audit Log terisi saat dipaparkan.
INSERT INTO audit_log (id, actor_id, aksi, entitas, entitas_id, before_data, after_data, ip, user_agent, created_at)
VALUES
	(gen_random_uuid(), 'ae6c10d0-0b13-554c-b976-a05d8a18f0cc',
	 'PATCH /satker/011ffcf9-36d2-515d-98b0-dbdf3db74a76', 'satker',
	 '011ffcf9-36d2-515d-98b0-dbdf3db74a76',
	 '{"jam_pulang":"15:30"}'::jsonb, '{"jam_pulang":"16:00"}'::jsonb,
	 '127.0.0.1', 'Mozilla/5.0 (paparan)', TIMESTAMPTZ '2026-12-04 00:55:00+00'),
	(gen_random_uuid(), 'ae6c10d0-0b13-554c-b976-a05d8a18f0cc',
	 'POST /personel', 'personel', NULL,
	 NULL, '{"nrp":"85140115","nama":"Personel Baru"}'::jsonb,
	 '127.0.0.1', 'Mozilla/5.0 (paparan)', TIMESTAMPTZ '2026-12-04 01:02:00+00'),
	(gen_random_uuid(), 'ae6c10d0-0b13-554c-b976-a05d8a18f0cc',
	 'PATCH /ph/jadwal/0a8f2f5e-6f3a-4b7e-9a3e-2f1c6b9d8e01', 'jadwal_ph',
	 '0a8f2f5e-6f3a-4b7e-9a3e-2f1c6b9d8e01',
	 '{"jam_mulai":"07:00"}'::jsonb, '{"jam_mulai":"07:30"}'::jsonb,
	 '127.0.0.1', 'Mozilla/5.0 (paparan)', TIMESTAMPTZ '2026-12-04 01:10:00+00'),
	(gen_random_uuid(), 'ae6c10d0-0b13-554c-b976-a05d8a18f0cc',
	 'PATCH /titik-dinas/2b9c7d4a-1e5f-4c3a-8b6d-7a2e9f0c1d34', 'titik_dinas',
	 '2b9c7d4a-1e5f-4c3a-8b6d-7a2e9f0c1d34',
	 '{"radius_m":150}'::jsonb, '{"radius_m":100}'::jsonb,
	 '127.0.0.1', 'Mozilla/5.0 (paparan)', TIMESTAMPTZ '2026-12-04 01:18:00+00');
