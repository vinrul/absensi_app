<script lang="ts">
	import { onMount } from 'svelte';
	import 'leaflet/dist/leaflet.css';
	import type { DivIcon, Map as LeafletMap, Marker, TileLayer } from 'leaflet';

	type ModulLeaflet = typeof import('leaflet');
	type ModePeta = 'peta' | 'satelit';
	type TitikPeta = {
		latitude: number;
		longitude: number;
		label: string;
		jenis?: 'masuk' | 'pulang';
	};

	let {
		latitude = 0,
		longitude = 0,
		label = 'Lokasi absensi',
		titik = []
	}: {
		latitude?: number;
		longitude?: number;
		label?: string;
		titik?: TitikPeta[];
	} = $props();

	const URL_PETA = 'https://tile.openstreetmap.org/{z}/{x}/{y}.png';
	const URL_SATELIT =
		'https://server.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer/tile/{z}/{y}/{x}';
	const ATRIBUSI_PETA =
		'&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors';
	const ATRIBUSI_SATELIT =
		'Tiles &copy; Esri &mdash; Source: Esri, i-cubed, USDA, USGS, AEX, GeoEye, Getmapping, Aerogrid, IGN, IGP, UPR-EGP, and the GIS User Community';

	let kontainer = $state<HTMLDivElement | undefined>();
	let peta: LeafletMap | null = null;
	let penanda: Marker[] = [];
	let lapisan: TileLayer | null = null;
	let L: ModulLeaflet | null = null;
	let siap = $state(false);
	let mode = $state<ModePeta>('peta');

	const titikAktif = $derived.by<TitikPeta[]>(() => {
		if (titik.length > 0) {
			return titik.filter(
				(t) => Number.isFinite(t.latitude) && Number.isFinite(t.longitude)
			);
		}
		if (Number.isFinite(latitude) && Number.isFinite(longitude)) {
			return [{ latitude, longitude, label }];
		}
		return [];
	});
	const utama = $derived(titikAktif[0] ?? null);
	const valid = $derived(titikAktif.length > 0 && utama !== null);

	function hampirSama(a: TitikPeta, b: TitikPeta) {
		return Math.abs(a.latitude - b.latitude) < 1e-9 && Math.abs(a.longitude - b.longitude) < 1e-9;
	}

	function ikon(t: TitikPeta, indeks: number): DivIcon {
		const masuk = t.jenis === 'masuk';
		const pulang = t.jenis === 'pulang';
		const warna = masuk ? '#16a34a' : pulang ? '#2563eb' : '#dc2626';
		const huruf = masuk ? 'M' : pulang ? 'P' : '';
		const sama =
			titikAktif.length > 1 && titikAktif.every((lain) => hampirSama(t, lain));
		let anchorX = huruf ? 12 : 10;
		if (sama && titikAktif.length > 1) {
			anchorX = masuk || indeks === 0 ? 24 : 0;
		}
		const html = huruf
			? `<span style="display:flex;align-items:center;justify-content:center;width:24px;height:24px;border-radius:9999px;background:${warna};color:#fff;font-size:11px;font-weight:700;border:2px solid #fff;box-shadow:0 0 0 2px ${warna}">${huruf}</span>`
			: `<span style="display:block;box-sizing:border-box;width:20px;height:20px;border-radius:9999px;background:${warna};border:3px solid #fff;box-shadow:0 0 0 2px ${warna}"></span>`;
		return L!.divIcon({
			className: 'peta-penanda',
			html,
			iconSize: huruf ? [24, 24] : [20, 20],
			iconAnchor: [anchorX, huruf ? 12 : 10]
		});
	}

	function pasangLapisan(baru: ModePeta) {
		if (!L || !peta) return;
		mode = baru;
		if (lapisan) peta.removeLayer(lapisan);
		lapisan = L.tileLayer(baru === 'satelit' ? URL_SATELIT : URL_PETA, {
			maxZoom: 19,
			attribution: baru === 'satelit' ? ATRIBUSI_SATELIT : ATRIBUSI_PETA
		}).addTo(peta);
	}

	onMount(() => {
		if (titikAktif.length === 0) return;
		let dibatalkan = false;
		let pengamat: ResizeObserver | null = null;

		void (async () => {
			const modul = await import('leaflet');
			if (dibatalkan || !kontainer) return;
			L = (modul as unknown as { default?: ModulLeaflet }).default ?? modul;

			const lokasi = titikAktif.map((t) => L!.latLng(t.latitude, t.longitude));
			peta = L.map(kontainer, { zoomControl: true });
			if (lokasi.length === 1) {
				peta.setView(lokasi[0], 17);
			} else {
				peta.fitBounds(L.latLngBounds(lokasi), { padding: [30, 30], maxZoom: 17 });
			}
			pasangLapisan('peta');
			penanda = titikAktif.map((t, indeks) =>
				L!.marker([t.latitude, t.longitude], {
					icon: ikon(t, indeks),
					title: t.label,
					zIndexOffset: t.jenis === 'pulang' ? 10 : 0
				})
					.addTo(peta!)
					.bindPopup(t.label)
			);

			pengamat = new ResizeObserver(() => peta?.invalidateSize());
			pengamat.observe(kontainer);
			siap = true;
			setTimeout(() => peta?.invalidateSize(), 80);
		})();

		return () => {
			dibatalkan = true;
			pengamat?.disconnect();
			peta?.remove();
			peta = null;
			penanda = [];
			lapisan = null;
		};
	});
</script>

{#if !valid || !utama}
	<div
		class="flex h-64 items-center justify-center rounded-lg border border-slate-200 bg-slate-50 text-xs text-slate-500"
	>
		Koordinat lokasi tidak valid.
	</div>
{:else}
	<div class="space-y-2">
		<div class="relative isolate z-0">
			<div
				bind:this={kontainer}
				class="relative z-0 h-64 w-full overflow-hidden rounded-lg border border-slate-200 bg-slate-100"
			></div>
			<div
				class="absolute right-2 top-2 z-[1000] flex overflow-hidden rounded-lg border border-slate-200 bg-white shadow"
			>
				<button
					type="button"
					class="px-2.5 py-1 text-xs font-medium transition"
					class:bg-navy-800={mode === 'peta'}
					class:text-white={mode === 'peta'}
					class:text-slate-600={mode !== 'peta'}
					aria-pressed={mode === 'peta'}
					onclick={() => pasangLapisan('peta')}
				>
					Peta
				</button>
				<button
					type="button"
					class="px-2.5 py-1 text-xs font-medium transition"
					class:bg-navy-800={mode === 'satelit'}
					class:text-white={mode === 'satelit'}
					class:text-slate-600={mode !== 'satelit'}
					aria-pressed={mode === 'satelit'}
					onclick={() => pasangLapisan('satelit')}
				>
					Satelit
				</button>
			</div>
			{#if !siap}
				<div
					class="pointer-events-none absolute inset-0 flex items-center justify-center text-xs text-slate-500"
				>
					Memuat peta…
				</div>
			{/if}
		</div>
		<div class="flex flex-wrap items-start justify-between gap-2 text-[11px] text-slate-500">
			<div class="space-y-0.5">
				{#each titikAktif as t}
					<p>
						{#if t.jenis === 'masuk'}
							<span
								class="mr-1 inline-flex h-4 w-4 items-center justify-center rounded-full bg-emerald-600 text-[9px] font-bold text-white"
								>M</span
							>
							Check-in
						{:else if t.jenis === 'pulang'}
							<span
								class="mr-1 inline-flex h-4 w-4 items-center justify-center rounded-full bg-sky-600 text-[9px] font-bold text-white"
								>P</span
							>
							Check-out
						{:else}
							{t.label}
						{/if}
						· {t.latitude.toFixed(6)}, {t.longitude.toFixed(6)}
					</p>
				{/each}
			</div>
			<a
				class="underline hover:text-slate-700"
				href="https://www.openstreetmap.org/?mlat={utama.latitude}&mlon={utama.longitude}#map=17/{utama.latitude}/{utama.longitude}"
				target="_blank"
				rel="noreferrer"
			>
				Buka di OpenStreetMap
			</a>
		</div>
	</div>
{/if}
