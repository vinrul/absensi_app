<script lang="ts">
	import { onMount } from 'svelte';
	import 'leaflet/dist/leaflet.css';
	import type { LayerGroup, Map as LeafletMap, TileLayer } from 'leaflet';
	import type {
		AbsensiHarian,
		RekapPhHarian,
		Satker,
		StatusKehadiran,
		StrongPoint,
		TitikDinas
	} from '#lib/types';
	import { LABEL_STATUS_KEHADIRAN } from '#lib/types';
	import { labelKanal } from '#lib/kanal';
	import {
		htmlFaceMatch,
		htmlPenandaSatker,
		HTML_TOMBOL_DETAIL,
		klikTombolDetailPopup,
		lepasIkonSatker,
		muatIkonSatker,
		UKURAN_IKON_SATKER
	} from '#lib/peta';
	import Icon from './Icon.svelte';

	let {
		absensi,
		titikDinas,
		strongPoint,
		phHarian,
		satker,
		ondetailAbsensi,
		ondetailPh
	}: {
		absensi: AbsensiHarian[];
		titikDinas: TitikDinas[];
		strongPoint: StrongPoint[];
		phHarian: RekapPhHarian[];
		satker: Satker[];
		ondetailAbsensi?: (row: AbsensiHarian) => void;
		ondetailPh?: (row: RekapPhHarian) => void;
	} = $props();

	type ModulLeaflet = typeof import('leaflet');
	type ModePeta = 'peta' | 'satelit';

	const PUSAT_BALI: [number, number] = [-8.65629, 115.22144];
	const URL_PETA = 'https://tile.openstreetmap.org/{z}/{x}/{y}.png';
	const URL_SATELIT =
		'https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}';
	const ATRIBUSI_PETA =
		'&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors';
	const ATRIBUSI_SATELIT =
		'Tiles &copy; Esri &mdash; Source: Esri, i-cubed, USDA, USGS, AEX, GeoEye, Getmapping, Aerogrid, IGN, IGP, UPR-EGP, and the GIS User Community';

	const WARNA: Record<StatusKehadiran, string> = {
		dinas_kantor: '#059669',
		dinas_luar: '#0284c7',
		ph: '#7c3aed',
		piket: '#d97706',
		operasi: '#dc2626',
		pendidikan: '#0d9488',
		lepas_dinas: '#64748b',
		cuti: '#a16207',
		izin: '#b45309',
		sakit: '#be123c',
		tanpa_keterangan: '#475569',
		libur_nasional: '#94a3b8'
	};

	let kontainer = $state<HTMLDivElement | undefined>();
	let peta: LeafletMap | null = null;
	let lapisan: TileLayer | null = null;
	let grupAbsensi: LayerGroup | null = null;
	let grupPh: LayerGroup | null = null;
	let grupOperasi: LayerGroup | null = null;
	let grupDinas: LayerGroup | null = null;
	let grupStrong: LayerGroup | null = null;
	let L: ModulLeaflet | null = null;
	let siap = $state(false);
	let mode = $state<ModePeta>('peta');
	let jenisPeta = $state<'absensi' | 'strong' | 'operasi'>('absensi');
	let tampil = $state({ absensi: true, ph: true, operasi: true, dinas: true, strong: true });
	let ikonUrl = new Map<string, string>();
	let tokenIkon = 0;
	let kartuPeta = $state<HTMLDivElement | undefined>();
	let layarPenuh = $state(false);
	let memuatTile = $state(false);
	let tilePernahDimuat = $state(false);
	let tileGagal = $state(false);

	const absensiBerkoordinat = $derived(
		absensi.filter(
			(row) =>
				!row.ph_hadir && row.masuk_latitude !== null && row.masuk_longitude !== null
		)
	);
	const phBerkoordinat = $derived(
		phHarian.filter(
			(row) => row.masuk_latitude !== null && row.masuk_longitude !== null
		)
	);
	const operasiBerkoordinat = $derived(
		absensi.filter(
			(row) =>
				!row.ph_hadir &&
				(row.status_masuk === 'operasi' || row.status_pulang === 'operasi') &&
				row.masuk_latitude !== null &&
				row.masuk_longitude !== null
		)
	);
	const dinasAktif = $derived(titikDinas.filter((row) => row.is_active));
	const strongAktif = $derived(strongPoint.filter((row) => row.is_active));
	const satkerMap = $derived(new Map(satker.map((row) => [row.id, row.nama])));

	function namaSatker(satkerId: string) {
		return satkerMap.get(satkerId) ?? '-';
	}

	function esc(nilai: string) {
		return nilai.replace(
			/[&<>"']/g,
			(karakter) =>
				({
					'&': '&amp;',
					'<': '&lt;',
					'>': '&gt;',
					'"': '&quot;',
					"'": '&#39;'
				})[karakter] ?? karakter
		);
	}

	function statusAbsensi(row: AbsensiHarian): StatusKehadiran | null {
		return row.status_masuk ?? row.status_pulang;
	}

	function labelStatusAbsensi(row: AbsensiHarian): string {
		const status = statusAbsensi(row);
		if (row.alih_dari === 'dinas_kantor' && status === 'dinas_luar') return 'DK → DL';
		return status ? LABEL_STATUS_KEHADIRAN[status] : '-';
	}

	function warnaStatus(status: StatusKehadiran | null) {
		return status ? WARNA[status] : '#64748b';
	}

	function labelSesi(sesi: string | null) {
		if (sesi === 'pagi') return 'Pagi';
		if (sesi === 'sore') return 'Sore';
		return 'Sesi';
	}

	function popupAbsensi(row: AbsensiHarian) {
		const status = statusAbsensi(row);
		const bagian = [
			`<strong>${esc(row.personel_nama)}</strong>`,
			`${esc(row.personel_pangkat)} · ${esc(row.personel_nrp)}`,
			`Satker: <b>${esc(namaSatker(row.satker_id))}</b>`,
			...(row.unit ? [`Unit: ${esc(row.unit)}`] : []),
			`Status: <b>${esc(labelStatusAbsensi(row))}</b>`,
			`Masuk: <b>${esc(row.masuk_jam ?? '-')}</b> · Pulang: <b>${esc(row.pulang_jam ?? '-')}</b>`
		];
		if (row.masuk_kanal || row.pulang_kanal) {
			const masuk = labelKanal(row.masuk_kanal) || '-';
			const pulang = labelKanal(row.pulang_kanal) || '-';
			bagian.push(`Kanal: Masuk <b>${esc(masuk)}</b> · Pulang <b>${esc(pulang)}</b>`);
		}
		if (row.menit_telat > 0) bagian.push(`Telat: <b>${row.menit_telat} menit</b>`);
		if (row.menit_pulang_cepat > 0) {
			bagian.push(`Pulang cepat: <b>${row.menit_pulang_cepat} menit</b>`);
		}
		if (row.ph_hadir) bagian.push('Check-in strong point');
		if (row.perlu_verifikasi) {
			bagian.push('<span style="color:#b45309;font-weight:600">Menunggu verifikasi</span>');
		}
		bagian.push(htmlFaceMatch(row.face_match_skor, row.face_match_lulus));
		bagian.push(HTML_TOMBOL_DETAIL);
		return `<div style="min-width:210px;font-size:12px;line-height:1.55">${bagian.join('<br>')}</div>`;
	}

	function popupPh(row: RekapPhHarian) {
		const bagian = [
			`<strong>${esc(row.nama)}</strong>`,
			`${esc(row.pangkat)} · ${esc(row.nrp)}`,
			`Satker: <b>${esc(namaSatker(row.satker_id))}</b>`,
			...(row.unit ? [`Unit: ${esc(row.unit)}`] : []),
			`Sesi: <b>${labelSesi(row.sesi)} ${esc(row.jam_mulai)}–${esc(row.jam_selesai)}</b>`,
			`Titik: ${esc(row.strong_point_nama)}`,
			`Check-in: <b>${esc(row.masuk_jam ?? '-')}</b> · Check-out: <b>${esc(row.pulang_jam ?? '-')}</b>`
		];
		if (row.masuk_kanal || row.pulang_kanal) {
			const masuk = labelKanal(row.masuk_kanal) || '-';
			const pulang = labelKanal(row.pulang_kanal) || '-';
			bagian.push(`Kanal: Masuk <b>${esc(masuk)}</b> · Pulang <b>${esc(pulang)}</b>`);
		}
		if (row.pulang_jam === null) {
			bagian.push('<span style="color:#b45309;font-weight:600">TC · belum check-out</span>');
		}
		if (row.menit_telat > 0) bagian.push(`Telat: <b>${row.menit_telat} menit</b>`);
		if (row.menit_pulang_cepat > 0) {
			bagian.push(`Pulang cepat: <b>${row.menit_pulang_cepat} menit</b>`);
		}
		bagian.push(htmlFaceMatch(row.face_match_skor, row.face_match_lulus));
		bagian.push(HTML_TOMBOL_DETAIL);
		return `<div style="min-width:210px;font-size:12px;line-height:1.55">${bagian.join('<br>')}</div>`;
	}

	function tambahPenandaAbsensi(grup: LayerGroup, row: AbsensiHarian) {
		if (!L || row.masuk_latitude === null || row.masuk_longitude === null) return;
		const posisi: [number, number] = [row.masuk_latitude, row.masuk_longitude];
		const status = statusAbsensi(row);
		const ikon = ikonUrl.get(row.satker_id);
		const saatKlikDetail = klikTombolDetailPopup(() => {
			peta?.closePopup();
			ondetailAbsensi?.(row);
		});
		if (ikon) {
			L.marker(posisi, {
				icon: L.divIcon({
					className: '',
					html: htmlPenandaSatker(ikon, warnaStatus(status)),
					iconSize: [UKURAN_IKON_SATKER, UKURAN_IKON_SATKER],
					iconAnchor: [UKURAN_IKON_SATKER / 2, UKURAN_IKON_SATKER / 2],
					popupAnchor: [0, -UKURAN_IKON_SATKER / 2]
				})
			})
				.bindTooltip(`${esc(row.personel_nama)} · ${labelStatusAbsensi(row)}`)
				.bindPopup(popupAbsensi(row))
				.on('popupopen', saatKlikDetail)
				.addTo(grup);
			return;
		}
		L.circleMarker(posisi, {
			radius: 7,
			color: '#ffffff',
			weight: 1.5,
			fillColor: warnaStatus(status),
			fillOpacity: 0.95
		})
			.bindTooltip(`${esc(row.personel_nama)} · ${labelStatusAbsensi(row)}`)
			.bindPopup(popupAbsensi(row))
			.on('popupopen', saatKlikDetail)
			.addTo(grup);
	}

	async function alihkanLayarPenuh() {
		if (!kartuPeta) return;
		try {
			if (document.fullscreenElement === kartuPeta) {
				await document.exitFullscreen();
			} else {
				await kartuPeta.requestFullscreen();
			}
		} catch {
			// Peramban menolak mode layar penuh (mis. iframe tanpa izin);
			// peta tetap dapat dipakai seperti biasa.
		}
	}

	function pasangLapisan(baru: ModePeta) {
		if (!L || !peta) return;
		mode = baru;
		if (lapisan) peta.removeLayer(lapisan);
		tilePernahDimuat = false;
		tileGagal = false;
		memuatTile = true;
		const lapisanBaru = L.tileLayer(baru === 'satelit' ? URL_SATELIT : URL_PETA, {
			maxZoom: 19,
			attribution: baru === 'satelit' ? ATRIBUSI_SATELIT : ATRIBUSI_PETA
		});
		lapisanBaru.on('tileload', () => {
			tilePernahDimuat = true;
			tileGagal = false;
		});
		lapisanBaru.on('loading', () => {
			memuatTile = true;
		});
		lapisanBaru.on('tileerror', () => {
			if (!tilePernahDimuat) tileGagal = true;
		});
		lapisanBaru.on('load', () => {
			memuatTile = false;
		});
		lapisanBaru.addTo(peta);
		lapisanBaru.bringToBack();
		lapisan = lapisanBaru;
	}

	function terapkanVisibilitas() {
		if (!peta) return;
		const atur = (grup: LayerGroup | null, aktif: boolean) => {
			if (!grup) return;
			if (aktif) {
				if (!peta!.hasLayer(grup)) grup.addTo(peta!);
			} else if (peta!.hasLayer(grup)) {
				peta!.removeLayer(grup);
			}
		};
		atur(grupAbsensi, jenisPeta === 'absensi' && tampil.absensi);
		atur(grupPh, jenisPeta === 'strong' && tampil.ph);
		atur(grupOperasi, jenisPeta === 'operasi' && tampil.operasi);
		atur(grupDinas, jenisPeta === 'absensi' && tampil.dinas);
		atur(grupStrong, jenisPeta === 'strong' && tampil.strong);
	}

	function gambarUlang() {
		if (!L || !peta || !grupAbsensi || !grupPh || !grupOperasi || !grupDinas || !grupStrong) {
			return;
		}
		grupAbsensi.clearLayers();
		grupPh.clearLayers();
		grupOperasi.clearLayers();
		grupDinas.clearLayers();
		grupStrong.clearLayers();

		for (const titik of dinasAktif) {
			const posisi: [number, number] = [titik.latitude, titik.longitude];
			L.circle(posisi, {
				radius: Math.max(10, titik.radius_m),
				color: '#1d4ed8',
				weight: 1.5,
				dashArray: '5 4',
				fillColor: '#3b82f6',
				fillOpacity: 0.08
			}).addTo(grupDinas);
			L.circleMarker(posisi, {
				radius: 6,
				color: '#1d4ed8',
				weight: 2,
				fillColor: '#bfdbfe',
				fillOpacity: 1
			})
				.bindTooltip(`Titik dinas · ${esc(titik.nama)}`)
				.bindPopup(
					`<div style="min-width:180px;font-size:12px;line-height:1.5">
						<strong>${esc(titik.nama)}</strong><br>
						Titik dinas ${titik.jenis === 'luar' ? 'luar' : 'kantor'}<br>
						Radius: <b>${titik.radius_m} m</b>
					</div>`
				)
				.addTo(grupDinas);
		}

		for (const titik of strongAktif) {
			const posisi: [number, number] = [titik.latitude, titik.longitude];
			L.circle(posisi, {
				radius: Math.max(10, titik.radius_m),
				color: '#b45309',
				weight: 1.5,
				dashArray: '5 4',
				fillColor: '#f59e0b',
				fillOpacity: 0.08
			}).addTo(grupStrong);
			L.circleMarker(posisi, {
				radius: 7,
				color: '#b45309',
				weight: 2,
				fillColor: '#fde68a',
				fillOpacity: 1
			})
				.bindTooltip(`Titik strong point · ${esc(titik.nama)}`)
				.bindPopup(
					`<div style="min-width:180px;font-size:12px;line-height:1.5">
						<strong>${esc(titik.nama)}</strong><br>
						Titik strong point<br>
						${titik.alamat ? `${esc(titik.alamat)}<br>` : ''}
						Radius: <b>${titik.radius_m} m</b>
					</div>`
				)
				.addTo(grupStrong);
		}

		for (const row of absensiBerkoordinat) tambahPenandaAbsensi(grupAbsensi, row);
		for (const row of operasiBerkoordinat) tambahPenandaAbsensi(grupOperasi, row);

		for (const row of phBerkoordinat) {
			if (row.masuk_latitude === null || row.masuk_longitude === null) continue;
			const posisi: [number, number] = [row.masuk_latitude, row.masuk_longitude];
			const lengkap = row.pulang_jam !== null;
			const ikon = ikonUrl.get(row.satker_id);
			const warna = lengkap ? '#059669' : '#d97706';
			const saatKlikDetail = klikTombolDetailPopup(() => {
				peta?.closePopup();
				ondetailPh?.(row);
			});
			if (ikon) {
				L.marker(posisi, {
					icon: L.divIcon({
						className: '',
						html: htmlPenandaSatker(ikon, warna),
						iconSize: [UKURAN_IKON_SATKER, UKURAN_IKON_SATKER],
						iconAnchor: [UKURAN_IKON_SATKER / 2, UKURAN_IKON_SATKER / 2],
						popupAnchor: [0, -UKURAN_IKON_SATKER / 2]
					})
				})
					.bindTooltip(`${esc(row.nama)} · ${lengkap ? 'Lengkap' : 'TC'}`)
					.bindPopup(popupPh(row))
					.on('popupopen', saatKlikDetail)
					.addTo(grupPh);
				continue;
			}
			L.circleMarker(posisi, {
				radius: 7,
				color: '#ffffff',
				weight: 1.5,
				fillColor: lengkap ? '#059669' : '#d97706',
				fillOpacity: 0.95
			})
				.bindTooltip(`${esc(row.nama)} · ${lengkap ? 'Lengkap' : 'TC'}`)
				.bindPopup(popupPh(row))
				.on('popupopen', saatKlikDetail)
				.addTo(grupPh);
		}

		const batas: [number, number][] =
			jenisPeta === 'absensi'
				? [
						...absensiBerkoordinat.map(
							(row) => [row.masuk_latitude!, row.masuk_longitude!] as [number, number]
						),
						...dinasAktif.map((row) => [row.latitude, row.longitude] as [number, number])
					]
				: jenisPeta === 'operasi'
					? operasiBerkoordinat.map(
							(row) => [row.masuk_latitude!, row.masuk_longitude!] as [number, number]
						)
					: [
							...phBerkoordinat.map(
								(row) =>
									[row.masuk_latitude!, row.masuk_longitude!] as [number, number]
							),
							...strongAktif.map(
								(row) => [row.latitude, row.longitude] as [number, number]
							)
						];

		if (batas.length > 0) {
			peta.fitBounds(batas, { padding: [30, 30], maxZoom: 16 });
		} else {
			peta.setView(PUSAT_BALI, 10);
		}

		terapkanVisibilitas();
	}

	async function muatUlangIkon() {
		const token = ++tokenIkon;
		const baru = await muatIkonSatker(satker);
		if (token !== tokenIkon) {
			lepasIkonSatker(baru);
			return;
		}
		lepasIkonSatker(ikonUrl);
		ikonUrl = baru;
		gambarUlang();
	}

	$effect(() => {
		if (!siap) return;
		void jenisPeta;
		gambarUlang();
	});

	$effect(() => {
		if (!siap) return;
		void absensi;
		void phHarian;
		void titikDinas;
		void strongPoint;
		gambarUlang();
	});

	$effect(() => {
		if (!siap) return;
		void satker;
		void muatUlangIkon();
	});

	$effect(() => {
		if (!siap) return;
		void tampil.absensi;
		void tampil.ph;
		void tampil.operasi;
		void tampil.dinas;
		void tampil.strong;
		terapkanVisibilitas();
	});

	onMount(() => {
		let dibatalkan = false;
		let pengamat: ResizeObserver | null = null;

		const pantauLayarPenuh = () => {
			layarPenuh = document.fullscreenElement === kartuPeta;
			// Segarkan ukuran setelah transisi layout fullscreen selesai.
			requestAnimationFrame(() => {
				peta?.invalidateSize(false);
				setTimeout(() => peta?.invalidateSize(false), 300);
			});
		};
		document.addEventListener('fullscreenchange', pantauLayarPenuh);

		void (async () => {
			const modul = await import('leaflet');
			if (dibatalkan || !kontainer) return;
			L = (modul as unknown as { default?: ModulLeaflet }).default ?? modul;

			peta = L.map(kontainer, { zoomControl: true }).setView(PUSAT_BALI, 10);
			pasangLapisan('peta');
			grupDinas = L.layerGroup().addTo(peta);
			grupStrong = L.layerGroup().addTo(peta);
			grupAbsensi = L.layerGroup().addTo(peta);
			grupPh = L.layerGroup().addTo(peta);
			grupOperasi = L.layerGroup().addTo(peta);

			pengamat = new ResizeObserver(() => peta?.invalidateSize());
			pengamat.observe(kontainer);
			siap = true;
			setTimeout(() => peta?.invalidateSize(), 80);
		})();

		return () => {
			dibatalkan = true;
			document.removeEventListener('fullscreenchange', pantauLayarPenuh);
			tokenIkon += 1;
			lepasIkonSatker(ikonUrl);
			pengamat?.disconnect();
			peta?.remove();
			peta = null;
			lapisan = null;
			grupAbsensi = null;
			grupPh = null;
			grupOperasi = null;
			grupDinas = null;
			grupStrong = null;
		};
	});
</script>

<div
	bind:this={kartuPeta}
	class="card space-y-3 p-4"
	class:flex={layarPenuh}
	class:flex-col={layarPenuh}
	class:h-full={layarPenuh}
	class:w-full={layarPenuh}
	class:rounded-none={layarPenuh}
	class:border-0={layarPenuh}
>
	<div class="flex flex-wrap items-center justify-between gap-3">
		<div>
			<div class="inline-flex overflow-hidden rounded-lg border border-slate-200 bg-white shadow-sm">
				<button
					type="button"
					class="px-3 py-1.5 text-xs font-medium transition"
					class:bg-navy-800={jenisPeta === 'absensi'}
					class:text-white={jenisPeta === 'absensi'}
					class:text-slate-600={jenisPeta !== 'absensi'}
					aria-pressed={jenisPeta === 'absensi'}
					onclick={() => (jenisPeta = 'absensi')}
				>
					Peta Absensi
				</button>
				<button
					type="button"
					class="border-l border-slate-200 px-3 py-1.5 text-xs font-medium transition"
					class:bg-navy-800={jenisPeta === 'strong'}
					class:text-white={jenisPeta === 'strong'}
					class:text-slate-600={jenisPeta !== 'strong'}
					aria-pressed={jenisPeta === 'strong'}
					onclick={() => (jenisPeta = 'strong')}
				>
					Peta Strong Point
				</button>
				<button
					type="button"
					class="border-l border-slate-200 px-3 py-1.5 text-xs font-medium transition"
					class:bg-navy-800={jenisPeta === 'operasi'}
					class:text-white={jenisPeta === 'operasi'}
					class:text-slate-600={jenisPeta !== 'operasi'}
					aria-pressed={jenisPeta === 'operasi'}
					onclick={() => (jenisPeta = 'operasi')}
				>
					Peta Operasi
				</button>
			</div>
			<p class="mt-2 text-[11px] text-slate-500">
				{#if jenisPeta === 'absensi'}
					{absensiBerkoordinat.length} absensi berkoordinat ·
					{dinasAktif.length} titik dinas
				{:else if jenisPeta === 'operasi'}
					{operasiBerkoordinat.length} absensi operasi berkoordinat
				{:else}
					{phBerkoordinat.length} check-in strong point ·
					{strongAktif.length} titik strong point
				{/if}
			</p>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			<div class="flex overflow-hidden rounded-lg border border-slate-200 bg-white shadow-sm">
				<button
					type="button"
					class="px-2.5 py-1 text-xs font-medium transition"
					class:bg-navy-800={mode === 'peta'}
					class:text-white={mode === 'peta'}
					class:text-slate-600={mode !== 'peta'}
					aria-pressed={mode === 'peta'}
					onclick={() => pasangLapisan('peta')}
				>
					Jalan
				</button>
				<button
					type="button"
					class="border-l border-slate-200 px-2.5 py-1 text-xs font-medium transition"
					class:bg-navy-800={mode === 'satelit'}
					class:text-white={mode === 'satelit'}
					class:text-slate-600={mode !== 'satelit'}
					aria-pressed={mode === 'satelit'}
					onclick={() => pasangLapisan('satelit')}
				>
					Satelit
				</button>
			</div>
			<button
				type="button"
				class="inline-flex items-center gap-1.5 rounded-lg border border-slate-200 bg-white px-2.5 py-1 text-xs font-medium text-slate-600 shadow-sm transition hover:bg-slate-50"
				title={layarPenuh ? 'Keluar layar penuh (Esc)' : 'Tampilkan peta layar penuh'}
				aria-label={layarPenuh ? 'Keluar layar penuh' : 'Tampilkan peta layar penuh'}
				aria-pressed={layarPenuh}
				onclick={() => void alihkanLayarPenuh()}
			>
				<Icon name={layarPenuh ? 'minimize' : 'maximize'} size={14} />
				{layarPenuh ? 'Keluar' : 'Layar Penuh'}
			</button>
		</div>
	</div>

	<div
		class="relative isolate z-0 flex flex-col {layarPenuh
			? 'min-h-0 flex-1'
			: 'h-[420px] sm:h-[560px]'}"
	>
		<!-- Kelas kontainer peta harus statis agar Svelte tidak menimpa className milik Leaflet (.leaflet-container). -->
		<div
			bind:this={kontainer}
			class="relative z-0 min-h-0 w-full flex-1 overflow-hidden rounded-xl border border-slate-200 bg-slate-100"
		></div>
		{#if !siap}
			<div
				class="pointer-events-none absolute inset-0 flex items-center justify-center text-xs text-slate-500"
			>
				Memuat peta…
			</div>
		{:else if memuatTile && (!tilePernahDimuat || layarPenuh)}
			<div class="pointer-events-none absolute inset-x-0 top-3 flex justify-center">
				<span class="rounded-full bg-white/90 px-3 py-1 text-xs font-medium text-slate-600 shadow-sm">
					Memuat tile peta…
				</span>
			</div>
		{:else if tileGagal && !tilePernahDimuat}
			<div class="pointer-events-none absolute inset-x-0 top-3 flex justify-center px-4">
				<span
					class="rounded-full bg-rose-50 px-3 py-1 text-center text-xs font-medium text-rose-700 shadow-sm ring-1 ring-rose-200"
				>
					Tile peta gagal dimuat — periksa koneksi internet atau coba basemap Satelit
				</span>
			</div>
		{/if}
	</div>

	<div class="flex flex-wrap items-center gap-x-4 gap-y-2 text-[11px] text-slate-600">
		{#if jenisPeta === 'absensi'}
			<label class="flex cursor-pointer items-center gap-1.5">
				<input type="checkbox" class="size-3.5 accent-navy-800" bind:checked={tampil.absensi} />
				<span class="inline-block h-2.5 w-2.5 rounded-full bg-emerald-600"></span> Absensi
			</label>
			<label class="flex cursor-pointer items-center gap-1.5">
				<input type="checkbox" class="size-3.5 accent-navy-800" bind:checked={tampil.dinas} />
				<span class="inline-block h-2.5 w-2.5 rounded-full bg-blue-600"></span> Titik dinas
			</label>
		{:else if jenisPeta === 'operasi'}
			<label class="flex cursor-pointer items-center gap-1.5">
				<input type="checkbox" class="size-3.5 accent-navy-800" bind:checked={tampil.operasi} />
				<span class="inline-block h-2.5 w-2.5 rounded-full bg-red-600"></span> Absensi operasi
			</label>
		{:else}
			<label class="flex cursor-pointer items-center gap-1.5">
				<input type="checkbox" class="size-3.5 accent-navy-800" bind:checked={tampil.ph} />
				<span class="inline-block h-2.5 w-2.5 rounded-full bg-amber-500"></span> Check-in strong point
			</label>
			<label class="flex cursor-pointer items-center gap-1.5">
				<input type="checkbox" class="size-3.5 accent-navy-800" bind:checked={tampil.strong} />
				<span class="inline-block h-2.5 w-2.5 rounded-full bg-amber-600"></span> Titik strong point
			</label>
		{/if}
		<span class="text-slate-400">
			Ikon marker mengikuti foto satker; satker tanpa foto memakai marker bawaan. Klik marker
			untuk detail; popup menampilkan face match dan tombol Detail absensi.
		</span>
	</div>
</div>
