<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import type { LokasiTerakhir, Satker } from '#lib/types';
	import Icon from '#lib/components/Icon.svelte';
	import PetaTracking from '#lib/components/PetaTracking.svelte';
	import FilterWilayah from '#lib/components/FilterWilayah.svelte';
	import { labelSemuaSatker, opsiSatkerWilayah, satkerEfektif } from '#lib/satker';
	import { profilAkses } from '#lib/stores/session.svelte';

	let data = $state<LokasiTerakhir[]>([]);
	let satkerList = $state<Satker[]>([]);
	let satkerId = $state('');
	let poldaId = $state('');
	let polresId = $state('');
	let hanyaStrong = $state(false);
	let memuat = $state(true);
	let error = $state<string | null>(null);
	let diperbarui = $state<Date | null>(null);
	let timer: ReturnType<typeof setInterval> | null = null;
	const profil = $derived(profilAkses());
	const satkerFilter = $derived(satkerEfektif(satkerId, polresId, poldaId));
	const opsiSatker = $derived(opsiSatkerWilayah(satkerList, poldaId, polresId));
	const labelSatker = $derived(labelSemuaSatker(satkerList, poldaId, polresId));

	const strongPointAktif = $derived(
		data.filter((row) => row.strong_point_id !== null)
	);
	const diLuarRadius = $derived(
		strongPointAktif.filter((row) => row.dalam_radius === false).length
	);
	const tampil = $derived(hanyaStrong ? strongPointAktif : data);
	const berkoordinat = $derived(
		tampil.filter((row) => row.latitude !== null && row.longitude !== null)
	);
	const terbaru = $derived(
		tampil.reduce<string | null>((akhir, row) => {
			if (!row.captured_at) return akhir;
			if (!akhir || row.captured_at > akhir) return row.captured_at;
			return akhir;
		}, null)
	);
	const urut = $derived(
		[...tampil].sort((a, b) => {
			if (a.captured_at && b.captured_at) return b.captured_at.localeCompare(a.captured_at);
			if (a.captured_at) return -1;
			if (b.captured_at) return 1;
			return a.nama.localeCompare(b.nama);
		})
	);

	function pesan(err: unknown) {
		return err instanceof ApiError ? err.message : 'Terjadi kesalahan';
	}

	function waktuLengkap(nilai: string | null) {
		if (!nilai) return '-';
		return `${new Date(nilai).toLocaleString('id-ID', {
			timeZone: 'Asia/Makassar',
			weekday: 'short',
			day: '2-digit',
			month: 'short',
			year: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		})} WITA`;
	}

	function jamDiperbarui(nilai: Date | null) {
		if (!nilai) return '-';
		return nilai.toLocaleTimeString('id-ID', {
			timeZone: 'Asia/Makassar',
			hour: '2-digit',
			minute: '2-digit',
			second: '2-digit'
		});
	}

	function usia(nilai: string | null) {
		if (!nilai) return 'Belum ada lokasi';
		const menit = Math.max(0, Math.round((Date.now() - new Date(nilai).getTime()) / 60_000));
		if (menit < 1) return 'Baru saja';
		if (menit < 60) return `${menit} menit lalu`;
		const jam = Math.floor(menit / 60);
		if (jam < 24) return `${jam} jam lalu`;
		return `${Math.floor(jam / 24)} hari lalu`;
	}

	function nadaUsia(nilai: string | null) {
		if (!nilai) return 'bg-slate-100 text-slate-600 ring-slate-200';
		const menit = (Date.now() - new Date(nilai).getTime()) / 60_000;
		if (menit <= 120) return 'bg-emerald-50 text-emerald-700 ring-emerald-200';
		if (menit <= 1440) return 'bg-amber-50 text-amber-700 ring-amber-200';
		return 'bg-slate-100 text-slate-600 ring-slate-200';
	}

	async function muat(pertama = false) {
		if (pertama) memuat = true;
		error = null;
		try {
			const params = new URLSearchParams();
			if (satkerFilter) params.set('satker_id', satkerFilter);
			data = await api<LokasiTerakhir[]>(`/lokasi/terakhir?${params}`);
			diperbarui = new Date();
		} catch (err) {
			error = pesan(err);
		} finally {
			memuat = false;
		}
	}

	onMount(async () => {
		try {
			satkerList = await api<Satker[]>('/satker');
		} catch {
			satkerList = [];
		}
		await muat(true);
		timer = setInterval(() => void muat(false), 30_000);
	});

	onDestroy(() => {
		if (timer) clearInterval(timer);
	});
</script>

<div class="space-y-4">
	<div class="flex flex-wrap items-end justify-between gap-3">
		<div>
			<h1 class="text-xl font-bold text-ink-900">Tracking Personel</h1>
			<p class="text-sm text-ink-500">
				Lokasi terakhir anggota. Anggota yang sedang strong point mengirim lokasi tiap ±30 detik
				dan ditandai hijau/merah sesuai status radius.
			</p>
		</div>
		<div class="flex flex-wrap items-end gap-2">
			<label class="mb-1 inline-flex items-center gap-2 text-sm text-ink-700">
				<input
					type="checkbox"
					bind:checked={hanyaStrong}
					class="size-4 rounded border-slate-300"
				/>
				Hanya strong point aktif
			</label>
			<FilterWilayah
				satkerList={satkerList}
				bind:poldaId={poldaId}
				bind:polresId={polresId}
				idPrefix="tracking"
				onchange={() => {
					satkerId = '';
					void muat(true);
				}}
			/>
			<div class="min-w-52">
				<label class="label" for="satker">Satuan Kerja</label>
				<select id="satker" class="input" bind:value={satkerId} onchange={() => muat(true)}>
					<option value="">{labelSatker}</option>
					{#each opsiSatker as s (s.id)}
						<option value={s.id}>{s.nama}</option>
					{/each}
				</select>
			</div>
			<button class="btn btn-ghost border border-slate-300" onclick={() => muat(true)}>
				<Icon name="refresh" size={16} />
				Muat ulang
			</button>
		</div>
	</div>

	<div class="grid grid-cols-2 gap-3 lg:grid-cols-5">
		<div class="card p-4">
			<p class="text-xs font-medium text-ink-500">Total Anggota</p>
			<p class="mt-1 text-2xl font-bold text-ink-900">{data.length}</p>
		</div>
		<div class="card p-4">
			<p class="text-xs font-medium text-ink-500">Strong Point Aktif</p>
			<p class="mt-1 text-2xl font-bold text-teal-700">{strongPointAktif.length}</p>
		</div>
		<div class="card p-4">
			<p class="text-xs font-medium text-ink-500">Di Luar Radius</p>
			<p
				class="mt-1 text-2xl font-bold {diLuarRadius > 0
					? 'text-rose-700'
					: 'text-slate-500'}"
			>
				{diLuarRadius}
			</p>
		</div>
		<div class="card p-4">
			<p class="text-xs font-medium text-ink-500">Sudah Kirim Lokasi</p>
			<p class="mt-1 text-2xl font-bold text-emerald-700">{berkoordinat.length}</p>
		</div>
		<div class="card p-4">
			<p class="text-xs font-medium text-ink-500">Lokasi Terbaru</p>
			<p class="mt-1 text-sm font-semibold text-ink-900">{waktuLengkap(terbaru)}</p>
			<p class="mt-1 text-[11px] text-ink-400">
				Diperbarui {jamDiperbarui(diperbarui)} WITA · otomatis tiap 30 detik
			</p>
		</div>
	</div>

	{#if error}
		<div class="card border border-rose-200 bg-rose-50 p-4 text-sm text-rose-700">
			{error}
		</div>
	{/if}

	<div class="card p-4">
		<div class="mb-3 flex flex-wrap items-center justify-between gap-2">
			<div>
				<p class="judul-bagian">Peta Lokasi Terakhir</p>
				<p class="teks-kecil">
					Klik penanda untuk melihat nama, waktu, dan akurasi lokasi.
				</p>
			</div>
			{#if memuat}
				<span class="text-xs text-ink-400">Memuat…</span>
			{/if}
		</div>
		{#key `${satkerFilter}-${hanyaStrong}`}
			<PetaTracking lokasi={tampil} />
		{/key}
	</div>

	{#if profil !== 'peta'}
	<div class="card overflow-hidden">
		<div class="border-b border-slate-100 p-4">
			<p class="judul-bagian">Lokasi Terakhir Anggota</p>
			<p class="teks-kecil">
				Diurutkan dari lokasi terbaru. Anggota yang belum pernah mengirim lokasi tetap tampil.
			</p>
		</div>
		<div class="overflow-x-auto">
			<table class="table-admin">
				<thead>
					<tr>
						<th>Personel</th>
						<th>Satker / Unit</th>
						<th>Koordinat</th>
						<th>Akurasi</th>
						<th>Strong Point</th>
						<th>Tanggal & Jam Lokasi</th>
						<th>Status</th>
					</tr>
				</thead>
				<tbody>
					{#each urut as row (row.personel_id)}
						<tr>
							<td>
								<p class="font-semibold text-ink-900">{row.nama}</p>
								<p class="text-xs text-ink-500">{row.pangkat} · {row.nrp}</p>
							</td>
							<td>
								<p class="text-sm text-ink-800">{row.satker_nama}</p>
								<p class="text-xs text-ink-500">{row.unit ?? '-'}</p>
							</td>
							<td class="font-mono text-xs text-ink-700">
								{#if row.latitude !== null && row.longitude !== null}
									{row.latitude.toFixed(6)}, {row.longitude.toFixed(6)}
								{:else}
									-
								{/if}
							</td>
							<td class="text-xs text-ink-700">
								{row.akurasi_m !== null ? `± ${Math.round(row.akurasi_m)} m` : '-'}
							</td>
							<td class="text-xs text-ink-700">
								{#if row.strong_point_id}
									<p class="font-semibold text-ink-900">
										{row.strong_point_nama ?? 'Strong point'}
									</p>
									<p class="text-[11px] text-ink-500">
										{row.jarak_m !== null
											? `${Math.round(row.jarak_m)} m dari titik`
											: 'Lokasi belum ada'}
									</p>
									<span
										class="mt-1 inline-flex rounded-full px-2 py-0.5 text-[10px] font-semibold ring-1 ring-inset {row.dalam_radius ===
										null
											? 'bg-slate-100 text-slate-600 ring-slate-200'
											: row.dalam_radius
												? 'bg-emerald-50 text-emerald-700 ring-emerald-200'
												: 'bg-rose-50 text-rose-700 ring-rose-200'}"
									>
										{row.dalam_radius === null
											? 'Menunggu lokasi'
											: row.dalam_radius
												? 'Di dalam radius'
												: 'Di luar radius'}
									</span>
								{:else}
									<span class="text-ink-400">-</span>
								{/if}
							</td>
							<td class="text-xs text-ink-700">
								<p>{waktuLengkap(row.captured_at)}</p>
								<p class="text-[11px] text-ink-400">{usia(row.captured_at)}</p>
							</td>
							<td>
								<div class="flex flex-wrap gap-1">
									<span
										class="inline-flex rounded-full px-2 py-0.5 text-[10px] font-semibold ring-1 ring-inset {nadaUsia(
											row.captured_at
										)}"
									>
										{row.captured_at ? usia(row.captured_at) : 'Belum ada'}
									</span>
									{#if row.is_mock_suspect}
										<span
											class="inline-flex rounded-full bg-amber-50 px-2 py-0.5 text-[10px] font-semibold text-amber-700 ring-1 ring-inset ring-amber-200"
											title="Lokasi tiruan terdeteksi"
										>
											Mock
										</span>
									{/if}
								</div>
							</td>
						</tr>
					{:else}
						<tr>
							<td colspan="7" class="py-8 text-center text-sm text-ink-500">
								{hanyaStrong
									? 'Tidak ada anggota strong point aktif pada cakupan ini.'
									: 'Belum ada data personel pada cakupan ini.'}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
</div>
	{/if}
</div>
