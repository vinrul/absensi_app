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

	function warnaMarker(row: LokasiTerakhir) {
		if (row.strong_point_id) {
			return row.dalam_radius === false ? '#dc2626' : '#0f766e';
		}
		const nilai = row.captured_at;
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
			`Satker: <b>${esc(row.satker_nama)}</b>`,
			row.unit ? `Unit: ${esc(row.unit)}` : '',
			`Terakhir: <b>${esc(waktuLengkap(row.captured_at))} WITA</b>`,
			row.akurasi_m !== null ? `Akurasi: ±${Math.round(row.akurasi_m)} m` : ''
		].filter(Boolean);
		if (row.is_mock_suspect) {
			bagian.push('<span style="color:#b45309;font-weight:600">Lokasi tiruan terdeteksi</span>');
		}
		if (row.strong_point_id) {
			bagian.push(
				`<span style="color:#0f766e;font-weight:600">Strong point: ${esc(row.strong_point_nama ?? '-')}</span>`
			);
			if (row.jarak_m !== null) {
				bagian.push(
					`Jarak: ${Math.round(row.jarak_m)} m (radius ${row.radius_m ?? '-'} m)`
				);
			}
			bagian.push(
				row.dalam_radius === false
					? '<span style="color:#b91c1c;font-weight:600">Di luar radius</span>'
					: '<span style="color:#047857;font-weight:600">Di dalam radius</span>'
			);
		}
		return `<div style="min-width:210px;font-size:12px;line-height:1.55">${bagian.join('<br>')}</div>`;
	}

	function gambarUlang() {
		if (!L || !peta || !grup) return;
		grup.clearLayers();

		const batas: [number, number][] = [];
		const titikStrong = new Map<
			string,
			{ lat: number; lng: number; radius: number; nama: string }
		>();
		for (const row of berkoordinat) {
			const posisi: [number, number] = [row.latitude!, row.longitude!];
			batas.push(posisi);
			if (
				row.strong_point_id &&
				row.strong_point_latitude !== null &&
				row.strong_point_longitude !== null
			) {
				titikStrong.set(row.strong_point_id, {
					lat: row.strong_point_latitude,
					lng: row.strong_point_longitude,
					radius: row.radius_m ?? 20,
					nama: row.strong_point_nama ?? 'Strong point'
				});
			}
			L.circleMarker(posisi, {
				radius: 9,
				color: '#ffffff',
				weight: 2,
				fillColor: warnaMarker(row),
				fillOpacity: 0.95
			})
				.bindTooltip(
					`${esc(row.nama)}${
						row.strong_point_id
							? ` · ${row.dalam_radius === false ? 'di luar radius' : 'strong point'}`
							: ''
					} · ${esc(waktuLengkap(row.captured_at))}`
				)
				.bindPopup(popup(row))
				.addTo(grup);
		}

		for (const titik of titikStrong.values()) {
			L.circle([titik.lat, titik.lng], {
				radius: titik.radius,
				color: '#0f766e',
				weight: 1,
				dashArray: '4 4',
				fillColor: '#0f766e',
				fillOpacity: 0.06
			})
				.bindTooltip(`${esc(titik.nama)} · radius ${titik.radius} m`)
				.addTo(grup);
			batas.push([titik.lat, titik.lng]);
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
		<div class="flex flex-wrap items-center gap-2">
			<span class="inline-block size-2.5 rounded-full bg-emerald-600"></span> ≤ 2 jam
			<span class="ml-2 inline-block size-2.5 rounded-full bg-amber-600"></span> ≤ 24 jam
			<span class="ml-2 inline-block size-2.5 rounded-full bg-slate-400"></span> lebih lama
			<span class="ml-2 inline-block size-2.5 rounded-full bg-teal-700"></span> dalam radius
			<span class="ml-2 inline-block size-2.5 rounded-full bg-red-600"></span> di luar radius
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
