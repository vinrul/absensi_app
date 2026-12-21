<script lang="ts">
	import { onMount } from 'svelte';
	import { api, apiBlob, ApiError } from '#lib/api/client';
	import type { Operasi, RekapOperasiResponse } from '#lib/types';
	import Combobox from '#lib/components/Combobox.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import RekapOperasiHasil from '#lib/components/RekapOperasiHasil.svelte';

	function tanggalHariIni() {
		const bagian = new Intl.DateTimeFormat('en-CA', {
			timeZone: 'Asia/Makassar',
			year: 'numeric',
			month: '2-digit',
			day: '2-digit'
		}).formatToParts(new Date());
		const ambil = (jenis: string) => bagian.find((item) => item.type === jenis)?.value ?? '';
		return `${ambil('year')}-${ambil('month')}-${ambil('day')}`;
	}

	function labelRentang(op: Operasi) {
		const fmt = (tanggal: string) =>
			new Date(`${tanggal}T00:00:00`).toLocaleDateString('id-ID', {
				day: '2-digit',
				month: 'short',
				year: 'numeric'
			});
		return `${fmt(op.tanggal_mulai)} – ${fmt(op.tanggal_selesai)}`;
	}

	function tanggalDalamRentang(op: Operasi, tanggal: string) {
		if (tanggal < op.tanggal_mulai) return op.tanggal_mulai;
		if (tanggal > op.tanggal_selesai) return op.tanggal_selesai;
		return tanggal;
	}

	function pesan(err: unknown) {
		return err instanceof ApiError ? err.message : 'Terjadi kesalahan';
	}

	let operasiList = $state<Operasi[]>([]);
	let operasiId = $state('');
	let tanggal = $state(tanggalHariIni());
	let hasil = $state<RekapOperasiResponse | null>(null);
	let memuat = $state(false);
	let mengekspor = $state(false);
	let error = $state<string | null>(null);

	const opsiOperasi = $derived(
		operasiList.map((row) => ({
			value: row.id,
			label: row.nama,
			keterangan: labelRentang(row)
		}))
	);

	async function muat() {
		if (!operasiId) {
			hasil = null;
			return;
		}
		memuat = true;
		error = null;
		try {
			const params = new URLSearchParams({ operasi_id: operasiId, tanggal });
			hasil = await api<RekapOperasiResponse>(`/operasi/rekap-harian?${params}`);
		} catch (err) {
			error = pesan(err);
		} finally {
			memuat = false;
		}
	}

	function pilihOperasi(nilai: string) {
		operasiId = nilai;
		const op = operasiList.find((row) => row.id === nilai);
		if (op) tanggal = tanggalDalamRentang(op, tanggal);
		void muat();
	}

	function ubahTanggal() {
		void muat();
	}

	async function eksporPdf() {
		if (!operasiId) return;
		mengekspor = true;
		error = null;
		try {
			const params = new URLSearchParams({ operasi_id: operasiId, tanggal });
			const blob = await apiBlob(`/operasi/rekap-harian/ekspor?${params}`);
			const url = URL.createObjectURL(blob);
			const tautan = document.createElement('a');
			tautan.href = url;
			tautan.download = `rekap-operasi-harian-${tanggal}.pdf`;
			tautan.click();
			URL.revokeObjectURL(url);
		} catch (err) {
			error = pesan(err);
		} finally {
			mengekspor = false;
		}
	}

	onMount(async () => {
		try {
			operasiList = await api<Operasi[]>('/operasi');
		} catch (err) {
			error = pesan(err);
			operasiList = [];
		}
		const dipilih = operasiList.find((row) => row.aktif_hari_ini) ?? operasiList[0] ?? null;
		if (dipilih) {
			operasiId = dipilih.id;
			tanggal = tanggalDalamRentang(dipilih, tanggal);
			await muat();
		}
	});
</script>

<svelte:head><title>Rekap Harian Operasi — SIAP Bali</title></svelte:head>

<div class="space-y-4">
	<div class="card flex flex-wrap items-end justify-between gap-3 p-4 no-print">
		<div>
			<h1 class="text-lg font-bold text-slate-800">Rekap Harian Operasi</h1>
			<p class="mt-1 text-xs text-slate-500">
				Personel yang melakukan absensi berstatus Operasi pada tanggal terpilih, dibandingkan
				dengan titik operasi terdekat (jarak dan status radius).
			</p>
		</div>
		<div class="flex flex-wrap gap-2">
			<button
				class="btn btn-ghost border border-slate-300"
				disabled={mengekspor || !operasiId}
				onclick={eksporPdf}
			>
				<Icon name="download" size={16} />
				{mengekspor ? 'Menyiapkan PDF…' : 'Export PDF'}
			</button>
		</div>
	</div>

	<div class="card flex flex-wrap items-end gap-3 p-4 no-print">
		<div class="min-w-72 flex-1">
			<label class="label" for="operasi-harian">Operasi</label>
			<Combobox
				id="operasi-harian"
				value={operasiId}
				options={opsiOperasi}
				placeholder="Pilih operasi"
				labelKosong={null}
				onchange={pilihOperasi}
			/>
		</div>
		<div class="min-w-44">
			<label class="label" for="tanggal-harian">Tanggal</label>
			<input
				id="tanggal-harian"
				type="date"
				class="input"
				bind:value={tanggal}
				onchange={ubahTanggal}
			/>
		</div>
		<button
			class="btn btn-ghost border border-slate-300"
			disabled={!operasiId}
			onclick={() => muat()}
		>
			<Icon name="refresh" size={16} /> Muat ulang
		</button>
	</div>

	{#if error}
		<p class="rounded-lg bg-rose-50 px-4 py-2 text-sm text-rose-700 ring-1 ring-rose-200">
			{error}
		</p>
	{/if}

	{#if operasiList.length === 0 && !error}
		<div class="card p-8 text-center text-sm text-slate-500">
			Belum ada operasi. Tambahkan operasi terlebih dahulu melalui menu Operasi → Daftar
			Operasi.
		</div>
	{:else}
		<RekapOperasiHasil {hasil} {memuat} />
	{/if}
</div>
