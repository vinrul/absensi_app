<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import type { AktivitasRobot, RingkasanRobot } from '#lib/types';
	import Icon from '#lib/components/Icon.svelte';
	import Badge from '#lib/components/Badge.svelte';
	import {
		formatTanggal,
		formatWaktu,
		hariIniWita,
		labelHasilAksi,
		labelJenis,
		labelStatus,
		nadaHasilAksi,
		nadaStatus
	} from '#lib/format';

	let ringkasan = $state<RingkasanRobot | null>(null);
	let aktivitas = $state<AktivitasRobot[]>([]);
	let memuat = $state(true);
	let menjalankan = $state(false);
	let error = $state<string | null>(null);
	let pesan = $state<string | null>(null);

	async function muat() {
		memuat = true;
		error = null;
		try {
			const r = await api<RingkasanRobot>('/robot/ringkasan');
			const a = await api<AktivitasRobot[]>(
				`/robot/aktivitas?tanggal=${r.tanggal}&limit=25`
			);
			ringkasan = r;
			aktivitas = a;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat ringkasan robot.';
		} finally {
			memuat = false;
		}
	}

	async function jalankanSekarang() {
		menjalankan = true;
		pesan = null;
		error = null;
		try {
			const hasil = await api<{
				rencana_dibuat: number;
				terlewat: number;
				dijalankan: number;
				berhasil: number;
				dilewati: number;
				gagal: number;
			}>('/robot/jalankan', { method: 'POST' });
			pesan = `Scheduler dijalankan: ${hasil.rencana_dibuat} rencana baru, ${hasil.dijalankan} dieksekusi (${hasil.berhasil} berhasil, ${hasil.dilewati} dilewati, ${hasil.gagal} gagal).`;
			await muat();
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal menjalankan scheduler.';
		} finally {
			menjalankan = false;
		}
	}

	onMount(muat);

	const kartu = $derived(
		ringkasan
			? [
					{
						label: 'Anggota Robot',
						nilai: ringkasan.anggota,
						ket: `${ringkasan.anggota_aktif} aktif`,
						icon: 'users',
						kelas: 'text-indigo-700',
						latar: 'bg-indigo-50 text-indigo-600 ring-indigo-100'
					},
					{
						label: 'Jadwal Hari Ini',
						nilai: ringkasan.jadwal_hari_ini,
						ket: 'PH / Operasi / Dinas Luar / Izin',
						icon: 'absensi',
						kelas: 'text-cyan-700',
						latar: 'bg-cyan-50 text-cyan-600 ring-cyan-100'
					},
					{
						label: 'Rencana Hari Ini',
						nilai: ringkasan.rencana,
						ket: `${ringkasan.menunggu} menunggu`,
						icon: 'clock',
						kelas: 'text-violet-700',
						latar: 'bg-violet-50 text-violet-600 ring-violet-100'
					},
					{
						label: 'Berhasil',
						nilai: ringkasan.berhasil,
						ket: `${ringkasan.gagal} gagal · ${ringkasan.dilewati} dilewati`,
						icon: 'check',
						kelas: 'text-emerald-700',
						latar: 'bg-emerald-50 text-emerald-600 ring-emerald-100'
					}
				]
			: []
	);
</script>

<svelte:head>
	<title>Dashboard — Robot Absensi</title>
</svelte:head>

<div class="space-y-5">
	{#if error}
		<div
			class="flex items-start gap-2 rounded-xl bg-rose-50 px-4 py-3 text-sm text-rose-700 ring-1 ring-rose-200"
		>
			<Icon name="alert" size={16} class="mt-0.5 shrink-0" />
			<span>{error}</span>
		</div>
	{/if}
	{#if pesan}
		<div
			class="flex items-start gap-2 rounded-xl bg-emerald-50 px-4 py-3 text-sm text-emerald-700 ring-1 ring-emerald-200"
		>
			<Icon name="check" size={16} class="mt-0.5 shrink-0" />
			<span>{pesan}</span>
		</div>
	{/if}

	<div
		class="relative overflow-hidden rounded-2xl bg-gradient-to-br from-indigo-950 via-indigo-900 to-cyan-900 px-5 py-5 text-white shadow-xl shadow-indigo-950/15 sm:px-6"
	>
		<div
			class="pointer-events-none absolute -top-20 -right-10 size-56 rounded-full border-[18px] border-cyan-400/20"
		></div>
		<div
			class="pointer-events-none absolute -bottom-24 left-1/3 size-56 rounded-full border-[18px] border-indigo-400/20"
		></div>
		<div class="relative flex flex-wrap items-center justify-between gap-4">
			<div>
				<p class="text-[10px] font-bold tracking-[0.22em] text-cyan-300 uppercase">
					Ringkasan Hari Ini
				</p>
				<p class="mt-1 text-2xl font-extrabold tracking-tight">
					{formatTanggal(ringkasan?.tanggal ?? hariIniWita())}
				</p>
				<p class="mt-1 text-xs text-indigo-100/75">
					Tanggal dan jam mengikuti jam server WITA di kanan atas aplikasi.
				</p>
			</div>
			<div class="flex flex-wrap items-center gap-2">
				<button
					type="button"
					class="btn border border-white/20 bg-white/10 text-white hover:bg-white/15"
					onclick={muat}
					disabled={memuat}
				>
					<Icon name="refresh" size={16} />
					Muat ulang
				</button>
				<button
					type="button"
					class="btn btn-gold"
					onclick={jalankanSekarang}
					disabled={menjalankan}
				>
					<Icon name="robot" size={16} />
					{menjalankan ? 'Menjalankan…' : 'Jalankan Scheduler Sekarang'}
				</button>
			</div>
		</div>
	</div>

	{#if memuat && !ringkasan}
		<div class="text-sm text-slate-500">Memuat ringkasan…</div>
	{:else}
		<div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
			{#each kartu as item (item.label)}
				<div class="card p-5">
					<div class="flex items-start justify-between gap-3">
						<div>
							<p class="text-[11px] font-bold tracking-wider text-slate-400 uppercase">
								{item.label}
							</p>
							<p class="mt-1.5 text-3xl font-extrabold tracking-tight {item.kelas}">
								{item.nilai}
							</p>
							<p class="mt-1 text-xs text-slate-500">{item.ket}</p>
						</div>
						<span class="rounded-xl p-2.5 ring-1 {item.latar}">
							<Icon name={item.icon} size={20} />
						</span>
					</div>
				</div>
			{/each}
		</div>

		<div class="grid gap-5 xl:grid-cols-3">
			<div class="card overflow-hidden xl:col-span-2">
				<div class="flex items-center justify-between border-b border-slate-100 px-5 py-4">
					<h2 class="text-sm font-bold text-indigo-950">Aktivitas Robot Hari Ini</h2>
					<a
						href="/aktivitas"
						class="text-xs font-semibold text-indigo-600 hover:text-indigo-800"
					>
						Lihat semua
					</a>
				</div>
				{#if aktivitas.length === 0}
					<div class="px-4 py-8 text-center text-sm text-slate-500">
						Belum ada rencana atau aksi robot pada hari ini.
					</div>
				{:else}
					<div class="overflow-x-auto">
						<table class="w-full">
							<thead class="bg-indigo-50/60">
								<tr>
									<th class="th">Rencana</th>
									<th class="th">Personel</th>
									<th class="th">Aksi</th>
									<th class="th">Hasil</th>
								</tr>
							</thead>
							<tbody class="divide-y divide-slate-100">
								{#each aktivitas as item (item.id)}
									<tr class="transition-colors hover:bg-indigo-50/30">
										<td class="td whitespace-nowrap text-slate-600">
											{formatWaktu(item.rencana_at)}
										</td>
										<td class="td">
											<p class="font-medium text-slate-800">{item.personel_nama}</p>
											<p class="text-xs text-slate-500">{item.personel_nrp ?? '-'}</p>
										</td>
										<td class="td">
											<div class="flex flex-wrap items-center gap-1.5">
												<Badge tone={nadaStatus(item.status)}>{labelStatus(item.status)}</Badge>
												<span class="text-xs text-slate-500">{labelJenis(item.jenis)}</span>
											</div>
										</td>
										<td class="td">
											<Badge tone={nadaHasilAksi(item.hasil)}>
												{labelHasilAksi(item.hasil)}
											</Badge>
											{#if item.pesan}
												<p class="mt-1 max-w-xs text-xs text-slate-500">{item.pesan}</p>
											{/if}
										</td>
									</tr>
								{/each}
							</tbody>
						</table>
					</div>
				{/if}
			</div>

			<div
				class="card bg-gradient-to-br from-indigo-50/80 via-white to-cyan-50/70 p-5"
			>
				<h2 class="text-sm font-bold text-indigo-950">Cara Kerja Robot</h2>
				<ul class="mt-3 space-y-2.5 text-xs leading-relaxed text-slate-600">
					<li class="flex gap-2">
						<Icon name="check" size={15} class="mt-0.5 shrink-0 text-cyan-600" />
						<span
							>Anggota yang ditambahkan di <b>Anggota Robot</b> otomatis mendapat absensi
							Dinas Kantor pada hari kerja, dengan jam acak di rentang jam masuk/pulang.</span
						>
					</li>
					<li class="flex gap-2">
						<Icon name="check" size={15} class="mt-0.5 shrink-0 text-cyan-600" />
						<span
							>Lokasi diacak di dalam radius titik dinas kantor satker; waktu dan lokasi tidak
							diulang sama dengan absen sebelumnya.</span
						>
					</li>
					<li class="flex gap-2">
						<Icon name="check" size={15} class="mt-0.5 shrink-0 text-cyan-600" />
						<span
							>Foto wajah referensi dipilih acak, dipotong pas wajah, dan divariasikan agar tiap
							hari tampak berbeda.</span
						>
					</li>
					<li class="flex gap-2">
						<Icon name="check" size={15} class="mt-0.5 shrink-0 text-cyan-600" />
						<span
							>Jadwal <b>PH</b>, <b>Operasi</b>, <b>Dinas Luar</b>, <b>Izin/Cuti/Sakit</b> pada
							tanggal tertentu menggantikan Dinas Kantor.</span
						>
					</li>
					<li class="flex gap-2">
						<Icon name="refresh" size={15} class="mt-0.5 shrink-0 text-indigo-500" />
						<span
							>Rencana baru dibuat setelah foto referensi tersedia; rencana yang gagal karena
							prasyarat otomatis diulang setelah foto diunggah.</span
						>
					</li>
					<li class="flex gap-2">
						<Icon name="alert" size={15} class="mt-0.5 shrink-0 text-amber-500" />
						<span
							>Penjadwal berjalan berkala di backend. Tombol di atas menjalankan satu putaran
							sekarang.</span
						>
					</li>
				</ul>
			</div>
		</div>
	{/if}
</div>
