<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import { adalahAdminGlobal } from '#lib/stores/session.svelte';
	import type { PengaturanJamBuka } from '#lib/types';
	import Icon from '#lib/components/Icon.svelte';

	const MAKS_MENIT = 240;

	let menitAbsensi = $state(30);
	let menitStrong = $state(30);
	let aturan = $state<PengaturanJamBuka | null>(null);
	let memuat = $state(true);
	let menyimpan = $state(false);
	let error = $state<string | null>(null);
	let info = $state<string | null>(null);

	const superuser = $derived(adalahAdminGlobal());

	function kurangiMenit(jam: string, menit: number) {
		const [h, m] = jam.split(':').map(Number);
		const total = (((h * 60 + m - menit) % 1440) + 1440) % 1440;
		return `${String(Math.floor(total / 60)).padStart(2, '0')}:${String(total % 60).padStart(2, '0')}`;
	}

	const contohAbsensi = $derived(`07:30 → ${kurangiMenit('07:30', menitAbsensi)}`);
	const contohStrongPagi = $derived(`07:00 → ${kurangiMenit('07:00', menitStrong)}`);
	const contohStrongSore = $derived(`16:00 → ${kurangiMenit('16:00', menitStrong)}`);
	const terakhirDiubah = $derived.by(() => {
		if (!aturan?.diperbarui_pada) return null;
		const waktu = new Date(aturan.diperbarui_pada).toLocaleString('id-ID', {
			timeZone: 'Asia/Makassar',
			dateStyle: 'medium',
			timeStyle: 'short'
		});
		return `${aturan.diperbarui_oleh_nama ?? 'Superuser'} · ${waktu} WITA`;
	});

	function pesan(err: unknown) {
		return err instanceof ApiError ? err.message : 'Terjadi kesalahan';
	}

	async function muat() {
		memuat = true;
		error = null;
		if (!adalahAdminGlobal()) {
			error = 'Halaman ini hanya dapat diakses oleh superuser (admin sistem).';
			memuat = false;
			return;
		}
		try {
			const data = await api<PengaturanJamBuka>('/pengaturan/jam-buka');
			aturan = data;
			menitAbsensi = data.menit_buka_absensi;
			menitStrong = data.menit_buka_strong_point;
		} catch (err) {
			error = pesan(err);
		} finally {
			memuat = false;
		}
	}

	async function simpan() {
		error = null;
		info = null;
		const absensi = Number(menitAbsensi);
		const strong = Number(menitStrong);
		if (!Number.isInteger(absensi) || absensi < 0 || absensi > MAKS_MENIT) {
			error = `Menit buka absensi harus bilangan bulat 0–${MAKS_MENIT}.`;
			return;
		}
		if (!Number.isInteger(strong) || strong < 0 || strong > MAKS_MENIT) {
			error = `Menit buka strong point harus bilangan bulat 0–${MAKS_MENIT}.`;
			return;
		}
		menyimpan = true;
		try {
			const data = await api<PengaturanJamBuka>('/pengaturan/jam-buka', {
				method: 'PUT',
				body: { menit_buka_absensi: absensi, menit_buka_strong_point: strong }
			});
			aturan = data;
			menitAbsensi = data.menit_buka_absensi;
			menitStrong = data.menit_buka_strong_point;
			info = 'Pengaturan jam buka berhasil disimpan.';
		} catch (err) {
			error = pesan(err);
		} finally {
			menyimpan = false;
		}
	}

	onMount(muat);
</script>

<svelte:head><title>Jam Buka Absensi &amp; Strong Point — SIAP Bali</title></svelte:head>

<div class="space-y-4">
	<div class="card flex items-start gap-3 p-4">
		<div class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-navy-100 text-navy-800">
			<Icon name="clock" size={20} />
		</div>
		<div>
			<h1 class="text-sm font-semibold text-slate-800">Pengaturan Jam Buka</h1>
			<p class="mt-1 text-xs leading-relaxed text-slate-500">
				Atur kapan absensi Dinas Kantor dan check-in strong point mulai dibuka. Kedua
				pengaturan terpisah dan hanya dapat diubah oleh <strong>superuser</strong> (admin
				sistem). Waktu mengikuti zona WITA.
			</p>
		</div>
	</div>

	{#if info}
		<p class="rounded-lg bg-emerald-50 px-4 py-2 text-sm text-emerald-700 ring-1 ring-emerald-200">
			{info}
		</p>
	{/if}
	{#if error}
		<p class="rounded-lg bg-rose-50 px-4 py-2 text-sm text-rose-700 ring-1 ring-rose-200">
			{error}
		</p>
	{/if}

	{#if memuat}
		<p class="card p-4 text-sm text-slate-500">Memuat pengaturan…</p>
	{:else if superuser}
		<div class="grid gap-4 lg:grid-cols-2">
			<section class="card space-y-3 p-4">
				<div>
					<h2 class="text-sm font-semibold text-slate-700">Jam Buka Absensi</h2>
					<p class="mt-1 text-xs text-slate-500">
						Absensi <strong>Dinas Kantor</strong> dibuka sekian menit sebelum jam masuk
						satker. Jam masuk tetap diatur per satker di menu <strong>Satker &amp; Jam Kerja</strong>.
					</p>
				</div>
				<div>
					<label class="label" for="menit-absensi">Menit sebelum jam masuk</label>
					<input
						id="menit-absensi"
						type="number"
						class="input w-32"
						min="0"
						max={MAKS_MENIT}
						step="1"
						bind:value={menitAbsensi}
					/>
				</div>
				<p class="rounded-lg bg-slate-50 px-3 py-2 text-xs text-slate-600 ring-1 ring-slate-100">
					Contoh: jam masuk {contohAbsensi} WITA.
				</p>
			</section>

			<section class="card space-y-3 p-4">
				<div>
					<h2 class="text-sm font-semibold text-slate-700">Jam Buka Strong Point</h2>
					<p class="mt-1 text-xs text-slate-500">
						Check-in <strong>strong point</strong> dibuka sekian menit sebelum jam mulai
						sesi (pagi/sore). Jam mulai tetap diatur pada jadwal strong point.
					</p>
				</div>
				<div>
					<label class="label" for="menit-strong">Menit sebelum sesi dimulai</label>
					<input
						id="menit-strong"
						type="number"
						class="input w-32"
						min="0"
						max={MAKS_MENIT}
						step="1"
						bind:value={menitStrong}
					/>
				</div>
				<p class="rounded-lg bg-slate-50 px-3 py-2 text-xs text-slate-600 ring-1 ring-slate-100">
					Contoh: sesi pagi {contohStrongPagi} WITA · sesi sore {contohStrongSore} WITA.
				</p>
			</section>
		</div>

		<div class="card flex flex-wrap items-center justify-between gap-3 p-4">
			<p class="text-xs text-slate-500">
				{#if terakhirDiubah}
					Terakhir diubah oleh {terakhirDiubah}.
				{:else}
					Belum pernah diubah; nilai bawaan 30 menit untuk keduanya.
				{/if}
			</p>
			<button class="btn btn-primary" disabled={menyimpan} onclick={simpan}>
				<Icon name="check" size={16} />
				{menyimpan ? 'Menyimpan…' : 'Simpan Pengaturan'}
			</button>
		</div>
	{/if}
</div>
