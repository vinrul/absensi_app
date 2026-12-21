<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { api, ApiError } from '#lib/api/client';
	import type { Operasi } from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import { halamanBeranda, punyaRole } from '#lib/stores/session.svelte';

	type FormOperasi = {
		id: string | null;
		nama: string;
		tanggal_mulai: string;
		tanggal_selesai: string;
	};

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

	function tanggalPanjang(tanggal: string) {
		const nilai = new Date(`${tanggal}T00:00:00`);
		if (Number.isNaN(nilai.getTime())) return tanggal;
		return nilai.toLocaleDateString('id-ID', {
			day: '2-digit',
			month: 'long',
			year: 'numeric'
		});
	}

	function kosong(): FormOperasi {
		const hariIni = tanggalHariIni();
		return {
			id: null,
			nama: '',
			tanggal_mulai: hariIni,
			tanggal_selesai: hariIni
		};
	}

	function pesan(err: unknown) {
		return err instanceof ApiError ? err.message : 'Terjadi kesalahan';
	}

	let data = $state<Operasi[]>([]);
	let memuat = $state(true);
	let menyimpan = $state(false);
	let error = $state<string | null>(null);
	let info = $state<string | null>(null);
	let formTerbuka = $state(false);
	let form = $state<FormOperasi>(kosong());
	let halaman = $state(1);
	let perPage = $state(25);

	const totalHalaman = $derived(Math.max(1, Math.ceil(data.length / perPage)));
	const halamanAman = $derived(Math.min(halaman, totalHalaman));
	const dataHalaman = $derived(data.slice((halamanAman - 1) * perPage, halamanAman * perPage));
	const hariIni = tanggalHariIni();

	function statusOperasi(row: Operasi) {
		if (row.aktif_hari_ini) return { tone: 'green' as const, label: 'Berlangsung' };
		if (row.tanggal_mulai > hariIni) return { tone: 'blue' as const, label: 'Akan datang' };
		return { tone: 'slate' as const, label: 'Selesai' };
	}

	async function muat() {
		memuat = true;
		error = null;
		try {
			data = await api<Operasi[]>('/operasi');
			if (halaman > totalHalaman) halaman = totalHalaman;
		} catch (err) {
			error = pesan(err);
		} finally {
			memuat = false;
		}
	}

	function bukaTambah() {
		error = null;
		info = null;
		form = kosong();
		formTerbuka = true;
	}

	function bukaEdit(row: Operasi) {
		error = null;
		info = null;
		form = {
			id: row.id,
			nama: row.nama,
			tanggal_mulai: row.tanggal_mulai,
			tanggal_selesai: row.tanggal_selesai
		};
		formTerbuka = true;
	}

	async function simpan() {
		error = null;
		info = null;
		const nama = form.nama.trim();
		if (!nama) {
			error = 'Nama operasi wajib diisi.';
			return;
		}
		if (!form.tanggal_mulai || !form.tanggal_selesai) {
			error = 'Rentang tanggal operasi wajib diisi.';
			return;
		}
		if (form.tanggal_selesai < form.tanggal_mulai) {
			error = 'Tanggal selesai tidak boleh sebelum tanggal mulai.';
			return;
		}

		menyimpan = true;
		try {
			if (form.id) {
				await api(`/operasi/${form.id}`, {
					method: 'PATCH',
					body: {
						nama,
						tanggal_mulai: form.tanggal_mulai,
						tanggal_selesai: form.tanggal_selesai
					}
				});
				info = 'Operasi diperbarui.';
			} else {
				await api('/operasi', {
					method: 'POST',
					body: {
						nama,
						tanggal_mulai: form.tanggal_mulai,
						tanggal_selesai: form.tanggal_selesai
					}
				});
				info = 'Operasi ditambahkan.';
			}
			formTerbuka = false;
			await muat();
		} catch (err) {
			error = pesan(err);
		} finally {
			menyimpan = false;
		}
	}

	async function hapus(row: Operasi) {
		if (
			!confirm(
				`Hapus operasi "${row.nama}"? Titik operasi yang terkait juga akan dihapus.`
			)
		) {
			return;
		}
		error = null;
		info = null;
		try {
			await api(`/operasi/${row.id}`, { method: 'DELETE' });
			info = 'Operasi dihapus.';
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
		await muat();
	});
</script>

<svelte:head><title>Operasi — SIAP Bali</title></svelte:head>

<div class="space-y-4">
	<div class="card flex flex-wrap items-end justify-between gap-3 p-4">
		<div>
			<p class="text-sm font-semibold text-slate-800">Operasi</p>
			<p class="mt-1 text-xs text-slate-500">
				Kelola nama dan rentang tanggal operasi. Tambahkan titik operasi untuk membandingkan
				jarak absensi berstatus Operasi pada rekap.
			</p>
		</div>
		<div class="flex flex-wrap gap-2">
			<a class="btn btn-ghost border border-slate-300" href="/operasi/titik">
				<Icon name="pin" size={16} /> Titik Operasi
			</a>
			<button class="btn btn-primary" onclick={bukaTambah}>
				<Icon name="plus" size={16} /> Tambah Operasi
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
						<th class="th">Nama Operasi</th>
						<th class="th">Rentang Tanggal</th>
						<th class="th text-center">Jumlah Titik</th>
						<th class="th">Status</th>
						<th class="th no-print">Aksi</th>
					</tr>
				</thead>
				<tbody class="divide-y divide-slate-100">
					{#each dataHalaman as row (row.id)}
						<tr class="hover:bg-slate-50/70">
							<td class="td font-medium text-slate-800">{row.nama}</td>
							<td class="td text-xs text-slate-600">
								{tanggalPanjang(row.tanggal_mulai)} s.d. {tanggalPanjang(row.tanggal_selesai)}
							</td>
							<td class="td text-center text-slate-700">{row.jumlah_titik}</td>
							<td class="td">
								<Badge tone={statusOperasi(row).tone}>{statusOperasi(row).label}</Badge>
							</td>
							<td class="td no-print">
								<div class="flex flex-wrap gap-1">
									<a
										class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
										href={`/operasi/titik?operasi_id=${row.id}`}
									>
										Titik
									</a>
									<button
										class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
										onclick={() => bukaEdit(row)}
									>
										Edit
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
							<td class="td text-center text-slate-500" colspan="5">
								{memuat ? 'Memuat…' : 'Belum ada operasi.'}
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
			label="operasi"
			onchange={(p) => (halaman = p)}
		/>
	</div>
</div>

<Modal
	open={formTerbuka}
	title={form.id ? 'Edit Operasi' : 'Tambah Operasi'}
	lebar="max-w-xl"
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
			<label class="label" for="fnama">Nama Operasi</label>
			<input
				id="fnama"
				class="input"
				placeholder="Operasi Ketupat Agung 2026"
				bind:value={form.nama}
			/>
		</div>
		<div class="grid grid-cols-2 gap-3">
			<div>
				<label class="label" for="ftanggal-mulai">Tanggal Mulai</label>
				<input id="ftanggal-mulai" type="date" class="input" bind:value={form.tanggal_mulai} />
			</div>
			<div>
				<label class="label" for="ftanggal-selesai">Tanggal Selesai</label>
				<input
					id="ftanggal-selesai"
					type="date"
					class="input"
					bind:value={form.tanggal_selesai}
				/>
			</div>
		</div>
		<p class="text-[11px] text-slate-500">
			Rekap operasi hanya memuat absensi berstatus Operasi pada rentang tanggal ini.
		</p>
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
