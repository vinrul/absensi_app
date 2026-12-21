<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api/client';
	import type { Operasi, TitikOperasi } from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Combobox from '#lib/components/Combobox.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import PetaPicker from '#lib/components/PetaPicker.svelte';
	import { halamanBeranda, punyaRole } from '#lib/stores/session.svelte';

	type FormTitik = {
		id: string | null;
		operasi_id: string;
		nama: string;
		alamat: string;
		latitude: string;
		longitude: string;
		radius: string;
		is_active: boolean;
	};

	function kosong(): FormTitik {
		return {
			id: null,
			operasi_id: '',
			nama: '',
			alamat: '',
			latitude: '',
			longitude: '',
			radius: '20',
			is_active: true
		};
	}

	function angka(nilai: string): number | null {
		const teks = nilai.trim();
		if (!teks) return null;
		const hasil = Number(teks);
		return Number.isFinite(hasil) ? hasil : null;
	}

	function pesan(err: unknown) {
		return err instanceof ApiError ? err.message : 'Terjadi kesalahan';
	}

	function kodeTampil(kode: string) {
		const bersih = (kode || '').toUpperCase().padStart(12, '0').slice(-12);
		return `SB-OP-${bersih.slice(0, 4)}-${bersih.slice(4, 8)}-${bersih.slice(8, 12)}`;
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

	let operasiList = $state<Operasi[]>([]);
	let operasiId = $state('');
	let data = $state<TitikOperasi[]>([]);
	let memuat = $state(true);
	let menyimpan = $state(false);
	let error = $state<string | null>(null);
	let info = $state<string | null>(null);
	let formTerbuka = $state(false);
	let form = $state<FormTitik>(kosong());
	let halaman = $state(1);
	let perPage = $state(25);

	const totalHalaman = $derived(Math.max(1, Math.ceil(data.length / perPage)));
	const halamanAman = $derived(Math.min(halaman, totalHalaman));
	const dataHalaman = $derived(data.slice((halamanAman - 1) * perPage, halamanAman * perPage));
	const operasiTerpilih = $derived(operasiList.find((row) => row.id === operasiId) ?? null);
	const opsiOperasi = $derived(
		operasiList.map((row) => ({
			value: row.id,
			label: row.nama,
			keterangan: labelRentang(row)
		}))
	);
	const opsiOperasiForm = $derived(
		operasiList.map((row) => ({
			value: row.id,
			label: row.nama,
			keterangan: row.aktif_hari_ini ? 'Berlangsung' : labelRentang(row)
		}))
	);
	const latPeta = $derived(angka(form.latitude));
	const lngPeta = $derived(angka(form.longitude));
	const radiusPeta = $derived(angka(form.radius) ?? 20);

	async function muat() {
		if (!operasiId) {
			data = [];
			memuat = false;
			return;
		}
		memuat = true;
		error = null;
		try {
			data = await api<TitikOperasi[]>(
				`/titik-operasi?operasi_id=${encodeURIComponent(operasiId)}`
			);
			if (halaman > totalHalaman) halaman = totalHalaman;
		} catch (err) {
			error = pesan(err);
			data = [];
		} finally {
			memuat = false;
		}
	}

	function gantiOperasi(nilai: string) {
		operasiId = nilai;
		halaman = 1;
		void muat();
	}

	function bukaTambah() {
		error = null;
		info = null;
		if (!operasiList.length) {
			error = 'Tambahkan operasi terlebih dahulu sebelum membuat titik operasi.';
			return;
		}
		form = kosong();
		form.operasi_id = operasiId || operasiList[0]?.id || '';
		formTerbuka = true;
	}

	function bukaEdit(row: TitikOperasi) {
		error = null;
		info = null;
		form = {
			id: row.id,
			operasi_id: row.operasi_id,
			nama: row.nama,
			alamat: row.alamat ?? '',
			latitude: String(row.latitude),
			longitude: String(row.longitude),
			radius: String(row.radius_m),
			is_active: row.is_active
		};
		formTerbuka = true;
	}

	function pilihDariPeta(lat: number, lng: number) {
		form.latitude = lat.toFixed(6);
		form.longitude = lng.toFixed(6);
	}

	async function simpan() {
		error = null;
		info = null;
		const nama = form.nama.trim();
		const lat = angka(form.latitude);
		const lng = angka(form.longitude);
		const radius = angka(form.radius);

		if (!form.operasi_id) {
			error = 'Pilih operasi terlebih dahulu.';
			return;
		}
		if (!nama) {
			error = 'Nama titik operasi wajib diisi.';
			return;
		}
		if (lat === null || lng === null) {
			error = 'Pilih titik pada peta atau isi koordinat.';
			return;
		}
		if (lat < -90 || lat > 90 || lng < -180 || lng > 180) {
			error = 'Koordinat tidak valid.';
			return;
		}
		if (radius === null || radius < 10 || radius > 5000) {
			error = 'Radius harus antara 10 dan 5000 meter.';
			return;
		}

		menyimpan = true;
		try {
			const body = {
				operasi_id: form.operasi_id,
				nama,
				alamat: form.alamat.trim() || null,
				latitude: lat,
				longitude: lng,
				radius_m: radius,
				is_active: form.is_active
			};
			if (form.id) {
				await api(`/titik-operasi/${form.id}`, { method: 'PATCH', body });
				info = 'Titik operasi diperbarui.';
			} else {
				await api('/titik-operasi', { method: 'POST', body });
				info = 'Titik operasi ditambahkan.';
			}
			formTerbuka = false;
			if (form.operasi_id !== operasiId) operasiId = form.operasi_id;
			await muat();
		} catch (err) {
			error = pesan(err);
		} finally {
			menyimpan = false;
		}
	}

	async function nonaktifkan(row: TitikOperasi) {
		error = null;
		info = null;
		try {
			await api(`/titik-operasi/${row.id}`, {
				method: 'PATCH',
				body: { is_active: !row.is_active }
			});
			await muat();
		} catch (err) {
			error = pesan(err);
		}
	}

	async function hapus(row: TitikOperasi) {
		if (!confirm(`Hapus titik operasi "${row.nama}"?`)) return;
		error = null;
		info = null;
		try {
			await api(`/titik-operasi/${row.id}`, { method: 'DELETE' });
			info = 'Titik operasi dihapus.';
			await muat();
		} catch (err) {
			error = pesan(err);
		}
	}

	onMount(async () => {
		if (!punyaRole('admin_sistem', 'admin_polda', 'admin_polres')) {
			await goto(halamanBeranda(), { replaceState: true });
			return;
		}
		try {
			operasiList = await api<Operasi[]>('/operasi');
		} catch (err) {
			error = pesan(err);
			operasiList = [];
		}
		const diminta = page.url.searchParams.get('operasi_id') ?? '';
		const dipilih =
			operasiList.find((row) => row.id === diminta) ??
			operasiList.find((row) => row.aktif_hari_ini) ??
			operasiList[0] ??
			null;
		operasiId = dipilih?.id ?? '';
		await muat();
	});
</script>

<svelte:head><title>Titik Operasi — SIAP Bali</title></svelte:head>

<div class="space-y-4">
	<div class="card flex flex-wrap items-end justify-between gap-3 p-4">
		<div>
			<p class="text-sm font-semibold text-slate-800">Titik Operasi</p>
			<p class="mt-1 text-xs text-slate-500">
				Titik lokasi dan radius operasi. Dipakai sebagai pembanding jarak absensi berstatus
				Operasi pada rekap.
			</p>
		</div>
		<button class="btn btn-primary" onclick={bukaTambah} disabled={!operasiList.length}>
			<Icon name="plus" size={16} /> Tambah Titik
		</button>
	</div>

	<div class="card space-y-3 p-4">
		<div class="flex flex-wrap items-end gap-3">
			<div class="min-w-72 flex-1">
				<label class="label" for="operasi-titik">Operasi</label>
				<Combobox
					id="operasi-titik"
					value={operasiId}
					options={opsiOperasi}
					placeholder="Pilih operasi"
					labelKosong={null}
					onchange={gantiOperasi}
				/>
			</div>
			{#if operasiTerpilih}
				<div class="pb-2 text-xs text-slate-500">
					Rentang: <span class="font-medium text-slate-700">{labelRentang(operasiTerpilih)}</span>
					· {operasiTerpilih.jumlah_titik} titik
				</div>
			{/if}
			<button class="btn btn-ghost border border-slate-300" onclick={() => muat()}>
				<Icon name="refresh" size={16} /> Muat ulang
			</button>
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

	<div class="card overflow-hidden">
		<div class="overflow-x-auto">
			<table class="w-full">
				<thead class="bg-slate-50">
					<tr>
						<th class="th">Nama Titik</th>
						<th class="th">Alamat</th>
						<th class="th">Kode</th>
						<th class="th">Koordinat</th>
						<th class="th text-center">Radius</th>
						<th class="th">Status</th>
						<th class="th no-print">Aksi</th>
					</tr>
				</thead>
				<tbody class="divide-y divide-slate-100">
					{#each dataHalaman as row (row.id)}
						<tr class="hover:bg-slate-50/70">
							<td class="td font-medium text-slate-800">{row.nama}</td>
							<td class="td text-xs text-slate-600">{row.alamat ?? '-'}</td>
							<td class="td font-mono text-[11px] text-slate-600">
								{kodeTampil(row.kode)}
							</td>
							<td class="td font-mono text-xs text-slate-600">
								{row.latitude}, {row.longitude}
							</td>
							<td class="td text-center text-slate-600">{row.radius_m} m</td>
							<td class="td">
								<Badge tone={row.is_active ? 'green' : 'slate'}>
									{row.is_active ? 'Aktif' : 'Nonaktif'}
								</Badge>
							</td>
							<td class="td no-print">
								<div class="flex flex-wrap gap-1">
									<button
										class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
										onclick={() => bukaEdit(row)}
									>
										Edit
									</button>
									<button class="btn btn-ghost px-2 py-1 text-xs" onclick={() => nonaktifkan(row)}>
										{row.is_active ? 'Nonaktifkan' : 'Aktifkan'}
									</button>
									<button
										class="btn btn-ghost px-2 py-1 text-xs text-rose-600"
										onclick={() => hapus(row)}
									>
										Hapus
									</button>
								</div>
							</td>
						</tr>
					{:else}
						<tr>
							<td class="td text-center text-slate-500" colspan="7">
								{memuat
									? 'Memuat…'
									: operasiList.length === 0
										? 'Belum ada operasi. Tambahkan operasi terlebih dahulu.'
										: 'Belum ada titik operasi pada operasi ini.'}
							</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
		<Pagination
			page={halamanAman}
			bind:perPage={perPage}
			total={data.length}
			label="titik operasi"
			onchange={(p) => (halaman = p)}
		/>
	</div>
</div>

<Modal
	open={formTerbuka}
	title={form.id ? 'Edit Titik Operasi' : 'Tambah Titik Operasi'}
	lebar="max-w-5xl"
	onclose={() => (formTerbuka = false)}
>
	<form
		class="space-y-3"
		onsubmit={(e) => {
			e.preventDefault();
			void simpan();
		}}
	>
		<div>
			<label class="label" for="foperasi">Operasi</label>
			<Combobox
				id="foperasi"
				bind:value={form.operasi_id}
				options={opsiOperasiForm}
				placeholder="Pilih operasi"
				labelKosong={null}
			/>
		</div>
		<div>
			<label class="label" for="fnama">Nama Titik</label>
			<input
				id="fnama"
				class="input"
				placeholder="Posko Operasi Ketupat"
				bind:value={form.nama}
			/>
		</div>
		<div>
			<label class="label" for="falamat">Alamat (opsional)</label>
			<input
				id="falamat"
				class="input"
				placeholder="Nama jalan, gedung, atau patokan lokasi"
				bind:value={form.alamat}
			/>
		</div>
		<div class="grid grid-cols-2 gap-3">
			<div>
				<label class="label" for="fradius">Radius (meter)</label>
				<input
					id="fradius"
					class="input"
					inputmode="numeric"
					bind:value={form.radius}
				/>
			</div>
			<div>
				<label class="label" for="flat">Latitude</label>
				<input
					id="flat"
					class="input"
					inputmode="decimal"
					placeholder="-8.65629"
					bind:value={form.latitude}
				/>
			</div>
		</div>
		<div class="grid grid-cols-2 gap-3">
			<div>
				<label class="label" for="flng">Longitude</label>
				<input
					id="flng"
					class="input"
					inputmode="decimal"
					placeholder="115.22144"
					bind:value={form.longitude}
				/>
			</div>
			<label class="mt-7 inline-flex items-center gap-2 text-sm text-slate-700">
				<input type="checkbox" class="size-4 rounded border-slate-300" bind:checked={form.is_active} />
				Titik aktif (dipakai pada rekap)
			</label>
		</div>

		<PetaPicker
			latitude={latPeta}
			longitude={lngPeta}
			radius={radiusPeta}
			onchange={pilihDariPeta}
		/>

		<div class="flex justify-end gap-2 pt-2">
			<button type="button" class="btn btn-ghost" onclick={() => (formTerbuka = false)}>
				Batal
			</button>
			<button type="submit" class="btn btn-primary" disabled={menyimpan}>
				<Icon name="check" size={16} /> {menyimpan ? 'Menyimpan…' : 'Simpan'}
			</button>
		</div>
	</form>
</Modal>
