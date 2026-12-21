<script lang="ts">
	import type { RekapOperasiResponse, RekapOperasiRow } from '#lib/types';
	import Badge from './Badge.svelte';
	import Icon from './Icon.svelte';

	let {
		hasil,
		memuat = false
	}: {
		hasil: RekapOperasiResponse | null;
		memuat?: boolean;
	} = $props();

	const LABEL_HARI = ['Min', 'Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab'];

	function tanggalPendek(tanggal: string) {
		const nilai = new Date(`${tanggal}T00:00:00`);
		if (Number.isNaN(nilai.getTime())) return tanggal;
		const hari = LABEL_HARI[nilai.getDay()] ?? '';
		return `${hari}, ${nilai.toLocaleDateString('id-ID', {
			day: '2-digit',
			month: 'short',
			year: 'numeric'
		})}`;
	}

	function formatDurasi(menit: number | null) {
		if (menit === null) return '-';
		if (menit < 60) return `${menit} menit`;
		const jam = Math.floor(menit / 60);
		const sisa = menit % 60;
		return sisa ? `${jam} jam ${sisa} menit` : `${jam} jam`;
	}

	function formatJarak(jarak: number | null) {
		if (jarak === null) return '-';
		return `${Math.round(jarak).toLocaleString('id-ID')} m`;
	}

	function checkoutTeks(row: RekapOperasiRow) {
		if (!row.pulang_jam) return null;
		if (row.pulang_tanggal && row.pulang_tanggal !== row.tanggal) {
			return `${row.pulang_jam} (+1 hari)`;
		}
		return row.pulang_jam;
	}

	function badgeRadius(row: RekapOperasiRow) {
		if (row.dalam_radius === true) {
			return { tone: 'green' as const, label: 'Dalam radius' };
		}
		if (row.dalam_radius === false) {
			return { tone: 'red' as const, label: 'Di luar radius' };
		}
		return { tone: 'slate' as const, label: 'Tanpa titik' };
	}
</script>

{#if hasil}
	<div class="grid grid-cols-2 gap-3 lg:grid-cols-5">
		<div class="card p-4">
			<p class="text-xs font-medium text-slate-500">Sesi Operasi</p>
			<p class="mt-1 text-2xl font-bold text-slate-800">{hasil.ringkasan.jumlah_sesi}</p>
		</div>
		<div class="card p-4">
			<p class="text-xs font-medium text-slate-500">Personel</p>
			<p class="mt-1 text-2xl font-bold text-navy-700">{hasil.ringkasan.jumlah_personel}</p>
		</div>
		<div class="card p-4">
			<p class="text-xs font-medium text-slate-500">Dalam Radius</p>
			<p class="mt-1 text-2xl font-bold text-emerald-700">{hasil.ringkasan.dalam_radius}</p>
		</div>
		<div class="card p-4">
			<p class="text-xs font-medium text-slate-500">Di Luar Radius</p>
			<p class="mt-1 text-2xl font-bold text-rose-700">{hasil.ringkasan.di_luar_radius}</p>
		</div>
		<div class="card p-4">
			<p class="text-xs font-medium text-slate-500">Belum Check-out</p>
			<p class="mt-1 text-2xl font-bold text-amber-700">{hasil.ringkasan.belum_checkout}</p>
		</div>
	</div>

	<div class="card overflow-hidden">
		<div class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 px-4 py-3">
			<div>
				<p class="text-sm font-semibold text-slate-800">
					Rekap Absensi Operasi — {hasil.operasi.nama}
				</p>
				<p class="text-xs text-slate-500">
					Rentang operasi {tanggalPendek(hasil.operasi.tanggal_mulai)} s.d.
					{tanggalPendek(hasil.operasi.tanggal_selesai)}
					{hasil.rentang.dari === hasil.rentang.sampai
						? ` · Tanggal ${tanggalPendek(hasil.rentang.dari)}`
						: ` · ${tanggalPendek(hasil.rentang.dari)} s.d. ${tanggalPendek(hasil.rentang.sampai)}`}
				</p>
			</div>
			{#if memuat}
				<span class="inline-flex items-center gap-1 text-xs text-slate-400">
					<Icon name="refresh" size={14} /> Memuat…
				</span>
			{/if}
		</div>

		{#if hasil.di_luar_rentang}
			<div class="m-4 rounded-lg bg-amber-50 px-4 py-3 text-sm text-amber-800 ring-1 ring-amber-200">
				Tanggal/rentang yang dipilih berada di luar rentang operasi
				({tanggalPendek(hasil.operasi.tanggal_mulai)} s.d.
				{tanggalPendek(hasil.operasi.tanggal_selesai)}), sehingga tidak ada data yang ditampilkan.
			</div>
		{:else if hasil.data.length === 0}
			<div class="m-4 rounded-lg bg-slate-50 px-4 py-6 text-center text-sm text-slate-500">
				{memuat
					? 'Memuat data rekap operasi…'
					: 'Tidak ada personel dengan absensi berstatus Operasi pada rentang tanggal ini.'}
			</div>
		{:else}
			<div class="overflow-x-auto">
				<table class="w-full">
					<thead class="bg-slate-50">
						<tr>
							<th class="th">No</th>
							<th class="th">Tanggal</th>
							<th class="th">Personel</th>
							<th class="th">Satker / Unit</th>
							<th class="th text-center">Check-in</th>
							<th class="th text-center">Check-out</th>
							<th class="th text-center">Durasi</th>
							<th class="th">Titik Operasi Terdekat</th>
							<th class="th text-right">Jarak</th>
							<th class="th">Status Radius</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-slate-100">
						{#each hasil.data as row, indeks (row.absensi_id)}
							<tr class="hover:bg-slate-50/70">
								<td class="td text-xs text-slate-500">{indeks + 1}</td>
								<td class="td text-xs text-slate-600">{tanggalPendek(row.tanggal)}</td>
								<td class="td">
									<p class="font-medium text-slate-800">{row.nama}</p>
									<p class="text-[11px] text-slate-500">{row.pangkat} · {row.nrp}</p>
								</td>
								<td class="td">
									<p class="text-xs text-slate-700">{row.satker_nama}</p>
									<p class="text-[11px] text-slate-500">{row.unit ?? '-'}</p>
								</td>
								<td class="td text-center font-mono text-xs text-slate-700">{row.masuk_jam}</td>
								<td class="td text-center text-xs">
									{#if row.pulang_jam}
										<span class="font-mono text-slate-700">{checkoutTeks(row)}</span>
									{:else}
										<Badge tone="amber">TC</Badge>
									{/if}
								</td>
								<td class="td text-center text-xs text-slate-700">
									{formatDurasi(row.menit_durasi)}
								</td>
								<td class="td">
									{#if row.titik_operasi_nama}
										<p class="text-xs font-medium text-slate-800">{row.titik_operasi_nama}</p>
										<p class="text-[11px] text-slate-500">
											{row.titik_operasi_latitude?.toFixed(6)}, {row.titik_operasi_longitude?.toFixed(6)}
										</p>
									{:else}
										<span class="text-xs text-slate-400">Belum ada titik aktif</span>
									{/if}
									{#if row.latitude !== null && row.longitude !== null}
										<p class="text-[11px] text-slate-400">
											Absen: {row.latitude.toFixed(6)}, {row.longitude.toFixed(6)}
										</p>
									{/if}
								</td>
								<td class="td text-right font-mono text-xs text-slate-700">
									{formatJarak(row.jarak_m)}
								</td>
								<td class="td">
									<Badge tone={badgeRadius(row).tone}>{badgeRadius(row).label}</Badge>
									{#if row.radius_m !== null}
										<p class="mt-1 text-[11px] text-slate-500">Radius {row.radius_m} m</p>
									{/if}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}
	</div>
{:else}
	<div class="card p-8 text-center text-sm text-slate-500">
		{memuat ? 'Memuat data rekap operasi…' : 'Pilih operasi untuk menampilkan rekap.'}
	</div>
{/if}
