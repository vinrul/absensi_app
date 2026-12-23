<script lang="ts">
	import { onMount } from 'svelte';
	import 'leaflet/dist/leaflet.css';
	import type { LayerGroup, Map as LeafletMap, Marker, TileLayer } from 'leaflet';
	import type {
		AbsensiMatriksHari,
		AbsensiMatriksPersonel,
		Satker,
		StatusKehadiran,
		StrongPoint,
		TitikDinas
	} from '#lib/types';
	import FaceMatchBadge from '#lib/components/FaceMatchBadge.svelte';
	import {
		bandingPangkat,
		htmlFaceMatch,
		htmlPenandaSatker,
		HTML_TOMBOL_DETAIL,
		klikTombolDetailPopup,
		lepasIkonSatker,
		muatIkonSatker,
		UKURAN_IKON_SATKER,
		UKURAN_MARKER_ANGKA
	} from '#lib/peta';

	let {
		data,
		tanggal,
		titikDinas,
		strongPoint,
		satker,
		ondetail
	}: {
		data: AbsensiMatriksPersonel[];
		tanggal: string;
		titikDinas: TitikDinas[];
		strongPoint: StrongPoint[];
		satker: Satker[];
		ondetail?: (orang: AbsensiMatriksPersonel, hari: AbsensiMatriksHari) => void;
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

	const LABEL_PENDEK: Record<StatusKehadiran, string> = {
		dinas_kantor: 'DK',
		dinas_luar: 'DL',
		ph: 'PH',
		piket: 'Piket',
		operasi: 'Ops',
		pendidikan: 'Pend',
		lepas_dinas: 'LD',
		cuti: 'Cuti',
		izin: 'Izin',
		sakit: 'Sakit',
		tanpa_keterangan: 'TK',
		libur_nasional: 'Libur'
	};

	const LABEL_PANJANG: Record<StatusKehadiran, string> = {
		dinas_kantor: 'Dinas Kantor',
		dinas_luar: 'Dinas Luar',
		ph: 'Strong Point / PH',
		piket: 'Piket/Shift',
		operasi: 'Operasi/Pam',
		pendidikan: 'Pendidikan',
		lepas_dinas: 'Lepas Dinas',
		cuti: 'Cuti',
		izin: 'Izin',
		sakit: 'Sakit',
		tanpa_keterangan: 'Tanpa Keterangan',
		libur_nasional: 'Libur Nasional'
	};

	let kontainer = $state<HTMLDivElement | undefined>();
	let peta: LeafletMap | null = null;
	let lapisan: TileLayer | null = null;
	let grupPersonel: LayerGroup | null = null;
	let grupDinas: LayerGroup | null = null;
	let grupStrong: LayerGroup | null = null;
	let L: ModulLeaflet | null = null;
	let siap = $state(false);
	let mode = $state<ModePeta>('peta');
	let ikonUrl = new Map<string, string>();
	let tokenIkon = 0;
	const penanda = new Map<number, Marker>();

	const daftarPeta = $derived.by(() => {
		const hasil: { orang: AbsensiMatriksPersonel; hari: AbsensiMatriksHari }[] = [];
		for (const orang of data) {
			const hari = orang.hari[tanggal];
			if (hari?.masuk_latitude != null && hari.masuk_longitude != null) {
				hasil.push({ orang, hari });
			}
		}
		return hasil.sort((a, b) => bandingPangkat(a.orang, b.orang));
	});

	const jumlahPersonel = $derived(daftarPeta.length);
	const satkerMap = $derived(new Map(satker.map((row) => [row.id, row.nama])));

	function statusEfektif(hari: AbsensiMatriksHari): StatusKehadiran | null {
		const status = hari.status ?? hari.status_masuk ?? hari.status_pulang;
		if (hari.ph_absen && (status === null || status === 'dinas_kantor')) return 'ph';
		return status;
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

	function warnaStatus(status: StatusKehadiran | null) {
		return status ? WARNA[status] : '#64748b';
	}

	function labelSesi(nama: string | null) {
		if (nama === 'pagi') return 'Pagi';
		if (nama === 'sore') return 'Sore';
		return 'Sesi';
	}

	function popupPersonel(orang: AbsensiMatriksPersonel, hari: AbsensiMatriksHari) {
		const status = statusEfektif(hari);
		const bagian = [
			`<strong>${esc(orang.nama)}</strong>`,
			`${esc(orang.pangkat)} · ${esc(orang.nrp)}`,
			`Satker: <b>${esc(orang.satker_nama || satkerMap.get(orang.satker_id) || '-')}</b>`,
			...(orang.unit ? [`Unit: ${esc(orang.unit)}`] : []),
			`Status: <b>${esc(
				hari.alih_dari === 'dinas_kantor' && status === 'dinas_luar'
					? 'DK → DL'
					: status
						? LABEL_PANJANG[status]
						: '-'
			)}</b>`,
			`Check-in: <b>${esc(hari.masuk_jam ?? '-')}</b>`
		];
		if (hari.tc) {
			bagian.push('<span style="color:#be123c;font-weight:600">TC · belum check-out</span>');
		}
		for (const sesi of hari.sesi_strong) {
			bagian.push(
				`${labelSesi(sesi.sesi)} ${esc(sesi.jam_mulai)}–${esc(sesi.jam_selesai)}: ` +
					`${esc(sesi.masuk_jam ?? '-')}–${esc(sesi.pulang_jam ?? '-')}`
			);
		}
		bagian.push(htmlFaceMatch(hari.face_match_skor, hari.face_match_lulus));
		bagian.push(HTML_TOMBOL_DETAIL);
		return `<div style="min-width:210px;font-size:12px;line-height:1.55">${bagian.join('<br>')}</div>`;
	}

	function pasangLapisan(baru: ModePeta) {
		if (!L || !peta) return;
		mode = baru;
		if (lapisan) peta.removeLayer(lapisan);
		lapisan = L.tileLayer(baru === 'satelit' ? URL_SATELIT : URL_PETA, {
			maxZoom: 19,
			attribution: baru === 'satelit' ? ATRIBUSI_SATELIT : ATRIBUSI_PETA
		}).addTo(peta);
		if (lapisan) lapisan.bringToBack();
	}

	function gambarUlang() {
		if (!L || !peta || !grupPersonel || !grupDinas || !grupStrong) return;
		grupPersonel.clearLayers();
		grupDinas.clearLayers();
		grupStrong.clearLayers();
		penanda.clear();

		const batas: [number, number][] = [];

		for (const titik of titikDinas) {
			if (!titik.is_active) continue;
			const posisi: [number, number] = [titik.latitude, titik.longitude];
			batas.push(posisi);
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

		for (const titik of strongPoint) {
			if (!titik.is_active) continue;
			const posisi: [number, number] = [titik.latitude, titik.longitude];
			batas.push(posisi);
			L.circle(posisi, {
				radius: Math.max(10, titik.radius_m),
				color: '#b45309',
				weight: 1.5,
				dashArray: '5 4',
				fillColor: '#f59e0b',
				fillOpacity: 0.08
			}).addTo(grupStrong);
			L.circleMarker(posisi, {
				radius: 6,
				color: '#b45309',
				weight: 2,
				fillColor: '#fde68a',
				fillOpacity: 1
			})
				.bindTooltip(`Strong point · ${esc(titik.nama)}`)
				.bindPopup(
					`<div style="min-width:180px;font-size:12px;line-height:1.5">
						<strong>${esc(titik.nama)}</strong><br>
						Strong point<br>
						${titik.alamat ? `${esc(titik.alamat)}<br>` : ''}
						Radius: <b>${titik.radius_m} m</b>
					</div>`
				)
				.addTo(grupStrong);
		}

		for (const [indeks, item] of daftarPeta.entries()) {
			const { orang, hari } = item;
			const lat = hari.masuk_latitude;
			const lng = hari.masuk_longitude;
			if (lat == null || lng == null) continue;
			const status = statusEfektif(hari);
			const posisi: [number, number] = [lat, lng];
			batas.push(posisi);
			const nomor = indeks + 1;
			const ikon = ikonUrl.get(orang.satker_id);
			const ukuran = ikon ? UKURAN_IKON_SATKER : UKURAN_MARKER_ANGKA;
			const marker = L.marker(posisi, {
				icon: L.divIcon({
					className: '',
					html: htmlPenandaSatker(ikon, warnaStatus(status), nomor),
					iconSize: [ukuran, ukuran],
					iconAnchor: [ukuran / 2, ukuran / 2],
					popupAnchor: [0, -ukuran / 2]
				})
			})
				.bindTooltip(`${nomor}. ${esc(orang.nama)} · ${status ? LABEL_PENDEK[status] : '-'}`)
				.bindPopup(popupPersonel(orang, hari))
				.on(
					'popupopen',
					klikTombolDetailPopup(() => {
						peta?.closePopup();
						ondetail?.(orang, hari);
					})
				)
				.addTo(grupPersonel);
			penanda.set(nomor, marker);
		}

		if (batas.length > 0) {
			peta.fitBounds(batas, { padding: [30, 30], maxZoom: 16 });
		} else {
			peta.setView(PUSAT_BALI, 10);
		}
	}

	function fokus(nomor: number) {
		const marker = penanda.get(nomor);
		if (!marker || !peta) return;
		peta.setView(marker.getLatLng(), Math.max(peta.getZoom(), 15));
		marker.openPopup();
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
		void data;
		void tanggal;
		void titikDinas;
		void strongPoint;
		gambarUlang();
	});

	$effect(() => {
		if (!siap) return;
		void satker;
		void muatUlangIkon();
	});

	onMount(() => {
		let dibatalkan = false;
		let pengamat: ResizeObserver | null = null;

		void (async () => {
			const modul = await import('leaflet');
			if (dibatalkan || !kontainer) return;
			L = (modul as unknown as { default?: ModulLeaflet }).default ?? modul;

			peta = L.map(kontainer, { zoomControl: true }).setView(PUSAT_BALI, 10);
			pasangLapisan('peta');
			grupDinas = L.layerGroup().addTo(peta);
			grupStrong = L.layerGroup().addTo(peta);
			grupPersonel = L.layerGroup().addTo(peta);

			pengamat = new ResizeObserver(() => peta?.invalidateSize());
			pengamat.observe(kontainer);
			siap = true;
			setTimeout(() => peta?.invalidateSize(), 80);
		})();

		return () => {
			dibatalkan = true;
			tokenIkon += 1;
			lepasIkonSatker(ikonUrl);
			pengamat?.disconnect();
			peta?.remove();
			peta = null;
			lapisan = null;
			grupPersonel = null;
			grupDinas = null;
			grupStrong = null;
		};
	});
</script>

<div class="grid gap-3 lg:grid-cols-[290px_minmax(0,1fr)]">
	<div class="card flex min-h-0 flex-col overflow-hidden">
		<div class="border-b border-slate-200 px-3 py-2">
			<h3 class="text-xs font-semibold text-slate-700">Personel di Peta</h3>
			<p class="text-[10px] text-slate-500">
				{daftarPeta.length} berkoordinat · urut pangkat tertinggi
			</p>
		</div>
		<div class="max-h-[560px] divide-y divide-slate-100 overflow-y-auto">
			{#each daftarPeta as item, i (item.orang.personel_id)}
				{@const status = statusEfektif(item.hari)}
				<div class="flex items-start gap-2 px-3 py-2 transition hover:bg-slate-50">
					<button
						type="button"
						class="flex min-w-0 flex-1 items-start gap-2 text-left"
						onclick={() => fokus(i + 1)}
					>
						<span
							class="mt-0.5 inline-flex size-6 shrink-0 items-center justify-center rounded-full bg-navy-800 text-[10px] font-semibold text-white"
						>
							{i + 1}
						</span>
						<span class="min-w-0 flex-1">
							<span class="block truncate text-xs font-medium text-slate-800">
								{item.orang.nama}
							</span>
							<span class="block text-[10px] text-slate-500">
								{item.orang.pangkat} · {item.orang.nrp}
							</span>
							<span class="mt-1 block">
								<FaceMatchBadge
									skor={item.hari.face_match_skor}
									lulus={item.hari.face_match_lulus}
									ringkas
									tampilKosong
								/>
							</span>
						</span>
						<span
							class="mt-0.5 rounded-full px-1.5 py-0.5 text-[9px] font-semibold text-white"
							style="background:{warnaStatus(status)}"
						>
							{status ? LABEL_PENDEK[status] : '-'}
						</span>
					</button>
					{#if ondetail}
						<button
							type="button"
							class="mt-0.5 shrink-0 rounded-md border border-slate-300 px-1.5 py-1 text-[10px] font-medium text-navy-700 transition hover:bg-slate-100"
							title="Buka detail absensi"
							onclick={() => ondetail?.(item.orang, item.hari)}
						>
							Detail
						</button>
					{/if}
				</div>
			{:else}
				<p class="px-3 py-6 text-center text-xs text-slate-500">
					Tidak ada personel dengan koordinat check-in.
				</p>
			{/each}
		</div>
	</div>

	<div class="space-y-3">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<div>
			<h3 class="text-sm font-semibold text-slate-700">Peta Rekap Harian</h3>
			<p class="text-[11px] text-slate-500">
				{jumlahPersonel} personel dengan koordinat check-in · {titikDinas.filter((t) => t.is_active)
					.length} titik dinas · {strongPoint.filter((s) => s.is_active).length} strong point
			</p>
		</div>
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
	</div>

	<div class="relative isolate z-0">
		<div
			bind:this={kontainer}
			class="relative z-0 h-[420px] w-full overflow-hidden rounded-xl border border-slate-200 bg-slate-100 sm:h-[560px]"
		></div>
		{#if !siap}
			<div
				class="pointer-events-none absolute inset-0 flex items-center justify-center text-xs text-slate-500"
			>
				Memuat peta…
			</div>
		{/if}
	</div>

	<div class="flex flex-wrap gap-x-4 gap-y-1.5 text-[11px] text-slate-600">
		<span class="flex items-center gap-1">
			<span class="inline-block h-2.5 w-2.5 rounded-full bg-emerald-600"></span> DK
		</span>
		<span class="flex items-center gap-1">
			<span class="inline-block h-2.5 w-2.5 rounded-full bg-sky-600"></span> DL
		</span>
		<span class="flex items-center gap-1">
			<span class="inline-block h-2.5 w-2.5 rounded-full bg-violet-600"></span> PH
		</span>
		<span class="flex items-center gap-1">
			<span class="inline-block h-2.5 w-2.5 rounded-full bg-amber-600"></span> Piket
		</span>
		<span class="flex items-center gap-1">
			<span class="inline-block h-2.5 w-2.5 rounded-full bg-red-600"></span> Ops
		</span>
		<span class="flex items-center gap-1">
			<span class="inline-block h-2.5 w-2.5 rounded-full bg-yellow-700"></span> Cuti
		</span>
		<span class="flex items-center gap-1">
			<span class="inline-block h-2.5 w-2.5 rounded-full bg-orange-700"></span> Izin
		</span>
		<span class="flex items-center gap-1">
			<span class="inline-block h-2.5 w-2.5 rounded-full bg-rose-700"></span> Sakit
		</span>
		<span class="flex items-center gap-1">
			<span class="inline-block h-2.5 w-2.5 rounded-full bg-slate-600"></span> TK
		</span>
		<span class="flex items-center gap-1">
			<span class="inline-block h-2.5 w-2.5 rounded-full border-2 border-blue-700 bg-blue-200"></span>
			Titik dinas
		</span>
		<span class="flex items-center gap-1">
			<span
				class="inline-block h-2.5 w-2.5 rounded-full border-2 border-amber-700 bg-amber-200"
			></span>
			Strong point
		</span>
		<span class="text-slate-400">
			Lingkaran putus-putus = radius titik · FM = face match · tombol Detail membuka rincian
			absensi
		</span>
	</div>

	{#if jumlahPersonel === 0}
		<p class="rounded-lg border border-dashed border-slate-300 p-3 text-xs text-slate-500">
			Belum ada personel dengan koordinat check-in pada tanggal ini. Titik dinas dan strong point
			tetap ditampilkan.
		</p>
	{/if}
	</div>
</div>
