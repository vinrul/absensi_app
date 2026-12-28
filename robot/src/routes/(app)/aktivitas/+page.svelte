<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import type { AktivitasRobot, ListResponse, PersonelRobot } from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Combobox from '#lib/components/Combobox.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import {
		formatTanggal,
		formatWaktu,
		hariIniWita,
		labelHasilAksi,
		labelJenis,
		labelStatus,
		labelSumber,
		nadaHasilAksi,
		nadaStatus
	} from '#lib/format';

	let anggota = $state<PersonelRobot[]>([]);
	let aktivitas = $state<AktivitasRobot[]>([]);
	let tanggal = $state(hariIniWita());
	let personelId = $state('');
	let memuat = $state(true);
	let error = $state<string | null>(null);

	const opsiPersonel = $derived([
		{ value: '', label: 'Semua anggota robot' },
		...anggota.map((item) => ({
			value: item.personel_id,
			label: item.nama,
			keterangan: `${item.nrp ?? '-'} · ${item.satker_nama}`
		}))
	]);

	async function muat() {
		memuat = true;
		error = null;
		try {
			const params = new URLSearchParams({ limit: '200' });
			if (tanggal) params.set('tanggal', tanggal);
			if (personelId) params.set('personel_id', personelId);
			aktivitas = await api<AktivitasRobot[]>(`/robot/aktivitas?${params.toString()}`);
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat aktivitas robot.';
		} finally {
			memuat = false;
		}
	}

	onMount(async () => {
		try {
			const data = await api<ListResponse<PersonelRobot>>('/robot/personel?per_page=200');
			anggota = data.data;
		} catch {
			// biarkan filter kosong
		}
		await muat();
	});
</script>

<svelte:head>
	<title>Aktivitas Robot — Robot Absensi</title>
</svelte:head>

<div class="space-y-4">
	<div class="flex flex-wrap items-end justify-between gap-3">
		<div>
			<h2 class="text-lg font-semibold text-slate-800">Aktivitas / Log Robot</h2>
			<p class="text-sm text-slate-500">
				Menampilkan rencana aksi robot (waktu rencana, status, hasil eksekusi, dan pesan bila
				gagal/dilewati).
			</p>
		</div>
		<button type="button" class="btn btn-ghost border border-slate-300" onclick={muat}>
			<Icon name="refresh" size={15} />
			Muat ulang
		</button>
	</div>

	{#if error}
		<div
			class="flex items-start gap-2 rounded-lg bg-rose-50 px-4 py-3 text-sm text-rose-700 ring-1 ring-rose-200"
		>
			<Icon name="alert" size={16} class="mt-0.5 shrink-0" />
			<span>{error}</span>
		</div>
	{/if}

	<div class="card overflow-hidden">
		<div class="flex flex-wrap items-end gap-3 border-b border-slate-100 p-3">
			<div>
				<label class="label" for="akt-tanggal">Tanggal</label>
				<input id="akt-tanggal" type="date" class="input w-auto" bind:value={tanggal} />
			</div>
			<div class="min-w-56">
				<label class="label" for="akt-personel">Personel</label>
				<Combobox
					id="akt-personel"
					value={personelId}
					options={opsiPersonel}
					placeholder="Semua anggota robot"
					onchange={(nilai) => {
						personelId = nilai;
						void muat();
					}}
				/>
			</div>
			<button type="button" class="btn btn-primary" onclick={muat}>
				<Icon name="search" size={15} />
				Terapkan
			</button>
			<button
				type="button"
				class="btn btn-ghost border border-slate-300"
				onclick={() => {
					tanggal = '';
					personelId = '';
					void muat();
				}}
			>
				Semua Tanggal
			</button>
		</div>

		{#if memuat}
			<div class="p-8 text-center text-sm text-slate-500">Memuat…</div>
		{:else if aktivitas.length === 0}
			<div class="p-8 text-center text-sm text-slate-500">
				Belum ada aktivitas robot untuk filter ini.
			</div>
		{:else}
			<div class="overflow-x-auto">
				<table class="w-full">
					<thead class="bg-slate-50">
						<tr>
							<th class="th">Tanggal</th>
							<th class="th">Waktu Rencana</th>
							<th class="th">Personel</th>
							<th class="th">Status / Jenis</th>
							<th class="th">Sumber</th>
							<th class="th">Hasil</th>
							<th class="th">Pesan</th>
							<th class="th">Dijalankan</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-slate-100">
						{#each aktivitas as item (item.id)}
							<tr>
								<td class="td whitespace-nowrap text-slate-700">
									{formatTanggal(item.tanggal)}
								</td>
								<td class="td whitespace-nowrap font-mono text-xs text-slate-700">
									{formatWaktu(item.rencana_at)}
								</td>
								<td class="td">
									<p class="font-medium text-slate-800">{item.personel_nama}</p>
									<p class="text-xs text-slate-500">
										{item.personel_nrp ?? '-'} · {item.satker_nama}
									</p>
								</td>
								<td class="td">
									<div class="flex flex-wrap items-center gap-1.5">
										<Badge tone={nadaStatus(item.status)}>{labelStatus(item.status)}</Badge>
										<span class="text-xs text-slate-500">{labelJenis(item.jenis)}</span>
									</div>
								</td>
								<td class="td text-xs text-slate-600">{labelSumber(item.sumber)}</td>
								<td class="td">
									<Badge tone={nadaHasilAksi(item.hasil)}>{labelHasilAksi(item.hasil)}</Badge>
								</td>
								<td class="td max-w-72 text-xs text-slate-600">
									{item.pesan ?? '—'}
								</td>
								<td class="td whitespace-nowrap text-xs text-slate-500">
									{item.dijalankan_at ? formatWaktu(item.dijalankan_at) : '—'}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
	</div>
</div>
