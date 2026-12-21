<script lang="ts">
	import { onMount } from 'svelte';
	import { api, apiBlob, ApiError } from '#lib/api/client';
	import type { Operasi, RekapOperasiResponse } from '#lib/types';
	import Combobox from '#lib/components/Combobox.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import RekapOperasiHasil from '#lib/components/RekapOperasiHasil.svelte';

	function labelRentang(op: Operasi) {
		const fmt = (tanggal: string) =>
			new Date(`${tanggal}T00:00:00`).toLocaleDateString('id-ID', {
				day: '2-digit',
				month: 'short',
				year: 'numeric'
			});
		return `${fmt(op.tanggal_mulai)} – ${fmt(op.tanggal_selesai)}`;
	}

	function pesan(err: unknown) {
		return err instanceof ApiError ? err.message : 'Terjadi kesalahan';
	}

	let operasiList = $state<Operasi[]>([]);
	let operasiId = $state('');
	let dari = $state('');
	let sampai = $state('');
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
		if (!dari || !sampai) {
			error = 'Isi tanggal mulai dan tanggal selesai.';
			return;
		}
		if (sampai < dari) {
			error = 'Tanggal selesai tidak boleh sebelum tanggal mulai.';
			hasil = null;
			return;
		}
		memuat = true;
		error = null;
		try {
			const params = new URLSearchParams({ operasi_id: operasiId, dari, sampai });
			hasil = await api<RekapOperasiResponse>(`/operasi/rekap?${params}`);
		} catch (err) {
			error = pesan(err);
		} finally {
			memuat = false;
		}
	}

	function pilihOperasi(nilai: string) {
		operasiId = nilai;
		const op = operasiList.find((row) => row.id === nilai);
		if (op) {
			dari = op.tanggal_mulai;
			sampai = op.tanggal_selesai;
		}
		void muat();
	}

	async function eksporPdf() {
		if (!operasiId || !dari || !sampai) return;
		mengekspor = true;
		error = null;
		try {
			const params = new URLSearchParams({ operasi_id: operasiId, dari, sampai });
			const blob = await apiBlob(`/operasi/rekap/ekspor?${params}`);
			const url = URL.createObjectURL(blob);
			const tautan = document.createElement('a');
			tautan.href = url;
			tautan.download = `rekap-operasi-${dari}-${sampai}.pdf`;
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
			dari = dipilih.tanggal_mulai;
			sampai = dipilih.tanggal_selesai;
			await muat();
		}
	});
</script>

<svelte:head><title>Rekap Operasi — SIAP Bali</title></svelte:head>

<div class="space-y-4">
	<div class="card flex flex-wrap items-end justify-between gap-3 p-4 no-print">
		<div>
			<h1 class="text-lg font-bold text-slate-800">Rekap Operasi</h1>
			<p class="mt-1 text-xs text-slate-500">
				Rekap absensi berstatus Operasi pada rentang tanggal operasi, lengkap dengan jam
				check-in/check-out, durasi, serta jarak ke titik operasi terdekat.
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
			<label class="label" for="operasi-rekap">Operasi</label>
			<Combobox
				id="operasi-rekap"
				value={operasiId}
				options={opsiOperasi}
				placeholder="Pilih operasi"
				labelKosong={null}
				onchange={pilihOperasi}
			/>
		</div>
		<div class="min-w-40">
			<label class="label" for="rekap-dari">Dari Tanggal</label>
			<input id="rekap-dari" type="date" class="input" bind:value={dari} onchange={muat} />
		</div>
		<div class="min-w-40">
			<label class="label" for="rekap-sampai">Sampai Tanggal</label>
			<input id="rekap-sampai" type="date" class="input" bind:value={sampai} onchange={muat} />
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
