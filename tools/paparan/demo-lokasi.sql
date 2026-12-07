-- Data demo lokasi terakhir untuk tangkapan layar paparan.
WITH titik AS (
	SELECT * FROM (VALUES
		(1, -8.6563::numeric, 115.2214::numeric),
		(2, -8.7210::numeric, 115.1682::numeric),
		(3, -8.7906::numeric, 115.1645::numeric),
		(4, -8.5069::numeric, 115.2625::numeric),
		(5, -8.1121::numeric, 115.0882::numeric),
		(6, -8.5393::numeric, 115.1253::numeric),
		(7, -8.5349::numeric, 115.4032::numeric),
		(8, -8.5435::numeric, 115.3257::numeric),
		(9, -8.4544::numeric, 115.3541::numeric),
		(10, -8.3560::numeric, 114.6163::numeric),
		(11, -8.7950::numeric, 115.2280::numeric),
		(12, -8.6905::numeric, 115.2622::numeric)
	) AS v(rn, lat, lng)
),
pilihan AS (
	SELECT id, satker_id, row_number() OVER (ORDER BY nrp) AS rn
	FROM personel
	WHERE jenis_akun = 'personel' AND is_active AND deleted_at IS NULL
	ORDER BY nrp
	LIMIT 24
)
INSERT INTO lokasi_personel
	(id, personel_id, satker_id, captured_at, diterima_at, latitude, longitude, akurasi_m, is_mock_suspect)
SELECT
	gen_random_uuid(),
	p.id,
	p.satker_id,
	TIMESTAMPTZ '2026-12-04 00:30:00+00' + (p.rn * INTERVAL '1 minute'),
	TIMESTAMPTZ '2026-12-04 00:30:00+00' + (p.rn * INTERVAL '1 minute'),
	t.lat,
	t.lng,
	5 + (p.rn % 4),
	false
FROM pilihan p
JOIN titik t ON t.rn = ((p.rn - 1) % 12) + 1;
