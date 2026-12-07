<script lang="ts">
	import { onMount } from 'svelte';
	import 'leaflet/dist/leaflet.css';
	import type { LayerGroup, Map as LeafletMap, TileLayer } from 'leaflet';
	import type { LokasiTerakhir } from '#lib/types';

	let { lokasi }: { lokasi: LokasiTerakhir[] } = $props();

	type ModulLeaflet = typeof import('leaflet');

	const PUSAT_BALI: [number, number] = [-8.65629, 115.22144];
	const URL_PETA = 'https://tile.openstreetmap.org/{z}/{x}/{y}.png';
	const ATRIBUSI_PETA =
		'&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors';

	let kontainer = $state<HTMLDivElement | undefined>();
	let peta: LeafletMap | null = null;
	let lapisan: TileLayer | null = null;
	let grup: LayerGroup | null = null;
	let L: ModulLeaflet | null = null;
	let siap = $state(false);
	let sudahFit = false;

	const berkoordinat = $derived(
		lokasi.filter(
			(row) =>
				row.latitude !== null &&
				row.longitude !== null &&
				Number.isFinite(row.latitude) &&
				Number.isFinite(row.longitude)
		)
	);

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

	function waktuLengkap(nilai: string | null) {
		if (!nilai) return '-';
		return new Date(nilai).toLocaleString('id-ID', {
			timeZone: 'Asia/Makassar',
			day: '2-digit',
			month: 'short',
			year: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	function warnaMarker(nilai: string | null) {
		if (!nilai) return '#94a3b8';
		const menit = (Date.now() - new Date(nilai).getTime()) / 60_000;
		if (menit <= 120) return '#059669';
		if (menit <= 1440) return '#d97706';
		return '#64748b';
	}

	function popup(row: LokasiTerakhir) {
		const bagian = [
			`<strong>${esc(row.nama)}</strong>`,
			`${esc(row.pangkat)} · ${esc(row.nrp)}`,
			esc(row.satker_nama),
			row.unit ? esc(row.unit) : '',
			`Terakhir: <b>${esc(waktuLengkap(row.captured_at))} WITA</b>`,
			row.akurasi_m !== null ? `Akurasi: ±${Math.round(row.akurasi_m)} m` : ''
		].filter(Boolean);
		if (row.is_mock_suspect) {
			bagian.push('<span style="color:#b45309;font-weight:600">Lokasi tiruan terdeteksi</span>');
		}
		return `<div style="min-width:210px;font-size:12px;line-height:1.55">${bagian.join('<br>')}</div>`;
	}

	function gambarUlang() {
		if (!L || !peta || !grup) return;
		grup.clearLayers();

		const batas: [number, number][] = [];
		for (const row of berkoordinat) {
			const posisi: [number, number] = [row.latitude!, row.longitude!];
			batas.push(posisi);
			L.circleMarker(posisi, {
				radius: 9,
				color: '#ffffff',
				weight: 2,
				fillColor: warnaMarker(row.captured_at),
				fillOpacity: 0.95
			})
				.bindTooltip(`${esc(row.nama)} · ${esc(waktuLengkap(row.captured_at))}`)
				.bindPopup(popup(row))
				.addTo(grup);
		}

		if (batas.length > 0) {
			if (!sudahFit) {
				peta.fitBounds(batas, { padding: [30, 30], maxZoom: 16 });
				sudahFit = true;
			}
		} else if (!sudahFit) {
			peta.setView(PUSAT_BALI, 10);
			sudahFit = true;
		}
	}

	$effect(() => {
		if (!siap) return;
		void lokasi;
		gambarUlang();
	});

	onMount(() => {
		let dibatalkan = false;
		let pengamat: ResizeObserver | null = null;

		void (async () => {
			const modul = await import('leaflet');
			if (dibatalkan || !kontainer) return;
			L = (modul as unknown as { default?: ModulLeaflet }).default ?? modul;

			peta = L.map(kontainer, { zoomControl: true }).setView(PUSAT_BALI, 10);
			lapisan = L.tileLayer(URL_PETA, { maxZoom: 19, attribution: ATRIBUSI_PETA }).addTo(peta);
			lapisan.bringToBack();
			grup = L.layerGroup().addTo(peta);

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
			lapisan = null;
			grup = null;
		};
	});
</script>

<div class="relative">
	<div bind:this={kontainer} class="h-[420px] w-full rounded-xl sm:h-[540px]"></div>

	<div
		class="pointer-events-none absolute bottom-3 left-3 z-[400] rounded-lg bg-white/95 px-3 py-2 text-[11px] text-ink-600 shadow ring-1 ring-black/5"
	>
		<div class="flex items-center gap-2">
			<span class="inline-block size-2.5 rounded-full bg-emerald-600"></span> ≤ 2 jam
			<span class="ml-2 inline-block size-2.5 rounded-full bg-amber-600"></span> ≤ 24 jam
			<span class="ml-2 inline-block size-2.5 rounded-full bg-slate-400"></span> lebih lama
		</div>
	</div>

	{#if berkoordinat.length === 0}
		<div
			class="pointer-events-none absolute inset-0 z-[400] flex items-center justify-center"
		>
			<div class="rounded-xl bg-white/95 px-5 py-4 text-center shadow ring-1 ring-black/5">
				<p class="text-sm font-semibold text-ink-800">Belum ada lokasi terkirim</p>
				<p class="mt-1 text-xs text-ink-500">
					Lokasi muncul setelah aplikasi Android mengirim titik pertama.
				</p>
			</div>
		</div>
	{/if}
</div>
