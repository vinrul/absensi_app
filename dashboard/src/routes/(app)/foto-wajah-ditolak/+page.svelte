<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { api, apiBlobUrl, ApiError } from '#lib/api/client';
	import type { FotoWajahDitolak, ListResponse, Satker } from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import FilterWilayah from '#lib/components/FilterWilayah.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import { labelSemuaSatker, opsiSatkerWilayah, satkerEfektif } from '#lib/satker';

	let data = $state<FotoWajahDitolak[]>([]);
	let meta = $state({ page: 1, per_page: 25, total: 0 });
	let satkerList = $state<Satker[]>([]);
	let cari = $state('');
	let filterSatker = $state('');
	let poldaId = $state('');
	let polresId = $state('');
	let memuat = $state(true);
	let error = $state<string | null>(null);
	let info = $state<string | null>(null);
	let urlFoto = $state<Record<string, string>>({});
	let tokenFoto = 0;
	let menghapus = $state<string | null>(null);

	const satkerFilter = $derived(satkerEfektif(filterSatker, polresId, poldaId));
	const opsiFilterSatker = $derived(opsiSatkerWilayah(satkerList, poldaId, polresId));
	const labelFilterSatker = $derived(labelSemuaSatker(satkerList, poldaId, polresId));

	function pesan(err: unknown): string {
		if (err instanceof ApiError) return err.message;
		if (err instanceof Error) return err.message;
		return 'Terjadi kesalahan';
	}

	function waktu(nilai: string | null): string {
		if (!nilai) return '—';
		const tanggal = new Date(nilai);
		if (Number.isNaN(tanggal.getTime())) return nilai;
		return tanggal.toLocaleString('id-ID', {
			day: '2-digit',
			month: 'short',
			year: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	function skorDeteksi(row: FotoWajahDitolak): string {
		return row.det_score === null || row.det_score === undefined
			? '—'
			: row.det_score.toFixed(2);
	}

	function dimensi(row: FotoWajahDitolak): string {
		return row.lebar && row.tinggi ? `${row.lebar}×${row.tinggi} px` : '—';
	}

	function ukuranWajah(row: FotoWajahDitolak): string {
		if (row.bbox.length < 4) return '—';
		const [x1, y1, x2, y2] = row.bbox;
		const sisi = Math.min(Math.abs(x2 - x1), Math.abs(y2 - y1));
		return Number.isFinite(sisi) ? `${Math.round(sisi)} px` : '—';
	}

	function bersihkanUrl() {
		tokenFoto += 1;
		for (const url of Object.values(urlFoto)) URL.revokeObjectURL(url);
		urlFoto = {};
	}

	async function muatFoto(rows: FotoWajahDitolak[]) {
		const token = ++tokenFoto;
		const hasil: Record<string, string> = {};
		await Promise.all(
			rows.map(async (row) => {
				try {
					hasil[row.foto_id] = await apiBlobUrl(row.foto_url);
				} catch {
					// Foto gagal dimuat; kartu tetap tampil dengan placeholder.
				}
			})
		);
		if (token !== tokenFoto) {
			for (const url of Object.values(hasil)) URL.revokeObjectURL(url);
			return;
		}
		urlFoto = hasil;
	}

	async function muat(page = meta.page) {
		memuat = true;
		error = null;
		try {
			const params = new URLSearchParams({
				page: String(page),
				per_page: String(meta.per_page)
			});
			if (cari.trim()) params.set('q', cari.trim());
			if (satkerFilter) params.set('satker_id', satkerFilter);
			const hasil = await api<ListResponse<FotoWajahDitolak>>(`/foto-wajah/ditolak?${params}`);
			data = hasil.data;
			meta = hasil.meta;
			await muatFoto(hasil.data);
		} catch (err) {
			error = pesan(err);
		} finally {
			memuat = false;
		}
	}

	async function hapus(row: FotoWajahDitolak) {
		if (!confirm(`Hapus foto wajah ${row.nama} (NRP ${row.nrp})?`)) return;
		menghapus = row.foto_id;
		error = null;
		info = null;
		try {
			await api(`/personel/${row.personel_id}/foto-wajah/${row.foto_id}`, {
				method: 'DELETE'
			});
			info = `Foto wajah ${row.nama} dihapus.`;
			const halaman = data.length === 1 && meta.page > 1 ? meta.page - 1 : meta.page;
			await muat(halaman);
		} catch (err) {
			error = pesan(err);
		} finally {
			menghapus = null;
		}
	}

	onMount(async () => {
		try {
			satkerList = await api<Satker[]>('/satker');
		} catch (err) {
			error = pesan(err);
		}
		await muat(1);
	});

	onDestroy(bersihkanUrl);
</script>

<svelte:head><title>Foto Wajah Ditolak — Penilaian Kinerja</title></svelte:head>

<div class="space-y-4">
	<div class="flex flex-wrap items-end justify-between gap-3">
		<div>
			<h1 class="text-xl font-semibold text-slate-800">Foto Wajah Ditolak</h1>
			<p class="mt-1 text-sm text-slate-500">
				Daftar foto referensi yang ditolak validasi face match beserta alasannya.
				Perbaiki dengan mengunggah ulang foto wajah personel melalui Data Personel.
			</p>
		</div>
		<button
			class="btn btn-ghost border border-slate-300"
			onclick={() => void muat(meta.page)}
		>
			<Icon name="refresh" size={16} /> Muat ulang
		</button>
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

	<div class="card flex flex-wrap items-end gap-3 p-4">
		<div class="min-w-56 flex-1">
			<label class="label" for="fwd-cari">Cari</label>
			<input
				id="fwd-cari"
				class="input"
				placeholder="Nama, NRP, satker, atau alasan"
				bind:value={cari}
				onkeydown={(e) => {
					if (e.key === 'Enter') void muat(1);
				}}
			/>
		</div>
		<FilterWilayah
			satkerList={satkerList}
			bind:poldaId
			bind:polresId
			idPrefix="fwd"
			onchange={() => {
				filterSatker = '';
				void muat(1);
			}}
		/>
		<div class="min-w-56">
			<label class="label" for="fwd-satker">Satker (termasuk turunan)</label>
			<select
				id="fwd-satker"
				class="input"
				bind:value={filterSatker}
				onchange={() => void muat(1)}
			>
				<option value="">{labelFilterSatker}</option>
				{#each opsiFilterSatker as s (s.id)}
					<option value={s.id}>{s.nama}</option>
				{/each}
			</select>
		</div>
		<button class="btn btn-ghost border border-slate-300" onclick={() => void muat(1)}>
			<Icon name="search" size={16} />
		</button>
		<span class="ml-auto text-xs text-slate-500">{meta.total} foto ditolak</span>
	</div>

	{#if memuat && data.length === 0}
		<div class="card p-8 text-center text-sm text-slate-500">Memuat…</div>
	{:else if data.length === 0}
		<div class="card p-8 text-center text-sm text-slate-500">
			Tidak ada foto wajah yang ditolak.
		</div>
	{:else}
		<div class="grid gap-4 xl:grid-cols-2">
			{#each data as row (row.foto_id)}
				<div class="card overflow-hidden">
					<div class="flex flex-col gap-4 p-4 sm:flex-row">
						<div
							class="h-44 w-full shrink-0 overflow-hidden rounded-lg bg-slate-100 ring-1 ring-slate-200 sm:w-44"
						>
							{#if urlFoto[row.foto_id]}
								<a
									href={urlFoto[row.foto_id]}
									target="_blank"
									rel="noopener"
									title="Buka ukuran penuh"
								>
									<img
										src={urlFoto[row.foto_id]}
										alt={`Foto wajah ${row.nama}`}
										class="h-44 w-full object-cover"
									/>
								</a>
							{:else}
								<div class="flex h-44 items-center justify-center text-[11px] text-slate-400">
									Memuat foto…
								</div>
							{/if}
						</div>

						<div class="min-w-0 flex-1 space-y-2">
							<div class="flex flex-wrap items-start justify-between gap-2">
								<div class="min-w-0">
									<p class="truncate text-sm font-semibold text-slate-800">{row.nama}</p>
									<p class="text-xs text-slate-500">NRP {row.nrp} · {row.pangkat}</p>
								</div>
								<div class="flex shrink-0 flex-wrap gap-1">
									<Badge tone="red">Ditolak</Badge>
									{#if !row.personel_is_active}
										<Badge tone="slate">Nonaktif</Badge>
									{/if}
								</div>
							</div>

							<p class="text-xs text-slate-600">{row.satker_nama}</p>
							<p class="text-xs text-slate-500">
								{row.jabatan}{row.unit ? ` · ${row.unit}` : ''}
							</p>

							<div
								class="rounded-lg bg-rose-50 px-3 py-2 text-xs text-rose-700 ring-1 ring-rose-200"
							>
								<p class="font-medium">Alasan penolakan</p>
								<p class="mt-0.5 leading-relaxed">
									{row.alasan ?? 'Alasan tidak tercatat.'}
								</p>
							</div>

							<dl class="grid grid-cols-2 gap-x-3 gap-y-1 text-[11px] text-slate-500">
								<div>
									<dt class="inline text-slate-400">Diunggah:</dt>
									{waktu(row.diunggah_at)}
								</div>
								<div>
									<dt class="inline text-slate-400">Ditolak:</dt>
									{waktu(row.ditolak_at)}
								</div>
								<div>
									<dt class="inline text-slate-400">Model:</dt>
									{row.model}
								</div>
								<div>
									<dt class="inline text-slate-400">Wajah terdeteksi:</dt>
									{row.jumlah_wajah}
								</div>
								<div>
									<dt class="inline text-slate-400">Skor deteksi:</dt>
									{skorDeteksi(row)}
								</div>
								<div>
									<dt class="inline text-slate-400">Ukuran foto:</dt>
									{dimensi(row)}
								</div>
								<div>
									<dt class="inline text-slate-400">Ukuran wajah:</dt>
									{ukuranWajah(row)}
								</div>
								<div>
									<dt class="inline text-slate-400">Pengunggah:</dt>
									{row.pengunggah_nama ?? '—'}
								</div>
							</dl>

							<div class="flex flex-wrap gap-2 pt-1">
								<button
									class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs text-rose-600"
									disabled={menghapus === row.foto_id}
									onclick={() => void hapus(row)}
								>
									{menghapus === row.foto_id ? 'Menghapus…' : 'Hapus Foto'}
								</button>
							</div>
						</div>
					</div>
				</div>
			{/each}
		</div>

		<div class="card overflow-hidden">
			<Pagination
				page={meta.page}
				bind:perPage={meta.per_page}
				total={meta.total}
				label="foto ditolak"
				onchange={(p) => void muat(p)}
			/>
		</div>
	{/if}
</div>
