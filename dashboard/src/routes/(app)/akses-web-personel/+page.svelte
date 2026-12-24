<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import { adalahAdminGlobal } from '#lib/stores/session.svelte';
	import type {
		AksesWebPersonel,
		ImporAksesWebPersonelHasil,
		ListResponse,
		Personel
	} from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import Pagination from '#lib/components/Pagination.svelte';

	const NAMA_BULAN = [
		'Jan',
		'Feb',
		'Mar',
		'Apr',
		'Mei',
		'Jun',
		'Jul',
		'Agu',
		'Sep',
		'Okt',
		'Nov',
		'Des'
	];

	let data = $state<AksesWebPersonel[]>([]);
	let meta = $state({ page: 1, per_page: 25, total: 0 });
	let q = $state('');
	let memuat = $state(true);
	let error = $state<string | null>(null);
	let info = $state<string | null>(null);

	let tambahTerbuka = $state(false);
	let cariPersonel = $state('');
	let hasilPersonel = $state<Personel[]>([]);
	let mencariPersonel = $state(false);
	let personelDipilih = $state<Personel | null>(null);
	let formTambah = $state({ keterangan: '', berlaku_sampai: '' });
	let errorTambah = $state<string | null>(null);
	let menyimpanTambah = $state(false);

	let editTarget = $state<AksesWebPersonel | null>(null);
	let formEdit = $state({ aktif: true, keterangan: '', berlaku_sampai: '' });
	let errorEdit = $state<string | null>(null);
	let menyimpanEdit = $state(false);

	let imporTerbuka = $state(false);
	let imporTeks = $state('');
	let imporKeterangan = $state('');
	let imporBerlaku = $state('');
	let imporHasil = $state<ImporAksesWebPersonelHasil | null>(null);
	let errorImpor = $state<string | null>(null);
	let menyimpanImpor = $state(false);

	let menghapus = $state<string | null>(null);

	const superuser = $derived(adalahAdminGlobal());

	function pesan(err: unknown): string {
		if (err instanceof ApiError) return err.message;
		if (err instanceof Error) return err.message;
		return 'Terjadi kesalahan';
	}

	function hariIniWita(): string {
		return new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Makassar' }).format(new Date());
	}

	function formatTanggal(nilai: string | null): string {
		if (!nilai) return '—';
		const bagian = nilai.split('-');
		if (bagian.length !== 3) return nilai;
		const [tahun, bulan, hari] = bagian;
		return `${Number(hari)} ${NAMA_BULAN[Number(bulan) - 1] ?? bulan} ${tahun}`;
	}

	function formatWaktu(iso: string | null): string {
		if (!iso) return '—';
		const tanggal = new Date(iso);
		if (Number.isNaN(tanggal.getTime())) return iso;
		return tanggal.toLocaleString('id-ID', {
			timeZone: 'Asia/Makassar',
			day: '2-digit',
			month: 'short',
			year: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	function kedaluwarsa(row: AksesWebPersonel): boolean {
		return row.aktif && row.berlaku_sampai !== null && row.berlaku_sampai < hariIniWita();
	}

	async function muat(page = meta.page) {
		memuat = true;
		error = null;
		try {
			const params = new URLSearchParams({
				page: String(page),
				per_page: String(meta.per_page)
			});
			if (q.trim()) params.set('q', q.trim());
			const hasil = await api<ListResponse<AksesWebPersonel>>(
				`/pengaturan/akses-web-personel?${params}`
			);
			data = hasil.data;
			meta = hasil.meta;
		} catch (err) {
			error = pesan(err);
		} finally {
			memuat = false;
		}
	}

	async function cariPersonelData() {
		mencariPersonel = true;
		errorTambah = null;
		try {
			const params = new URLSearchParams({ per_page: '50' });
			if (cariPersonel.trim()) params.set('q', cariPersonel.trim());
			const hasil = await api<ListResponse<Personel>>(`/personel?${params}`);
			hasilPersonel = hasil.data;
		} catch (err) {
			errorTambah = pesan(err);
		} finally {
			mencariPersonel = false;
		}
	}

	function bukaTambah() {
		cariPersonel = '';
		hasilPersonel = [];
		personelDipilih = null;
		formTambah = { keterangan: '', berlaku_sampai: '' };
		errorTambah = null;
		info = null;
		tambahTerbuka = true;
		void cariPersonelData();
	}

	async function simpanTambah() {
		if (!personelDipilih) {
			errorTambah = 'Pilih personel terlebih dahulu.';
			return;
		}
		menyimpanTambah = true;
		errorTambah = null;
		try {
			await api('/pengaturan/akses-web-personel', {
				method: 'POST',
				body: {
					personel_id: personelDipilih.id,
					keterangan: formTambah.keterangan.trim() || null,
					berlaku_sampai: formTambah.berlaku_sampai || null
				}
			});
			tambahTerbuka = false;
			info = `Akses web personel untuk ${personelDipilih.nama} ditambahkan.`;
			await muat(1);
		} catch (err) {
			errorTambah = pesan(err);
		} finally {
			menyimpanTambah = false;
		}
	}

	function bukaEdit(row: AksesWebPersonel) {
		editTarget = row;
		formEdit = {
			aktif: row.aktif,
			keterangan: row.keterangan ?? '',
			berlaku_sampai: row.berlaku_sampai ?? ''
		};
		errorEdit = null;
	}

	async function simpanEdit() {
		const target = editTarget;
		if (!target) return;
		menyimpanEdit = true;
		errorEdit = null;
		try {
			await api(`/pengaturan/akses-web-personel/${target.personel_id}`, {
				method: 'PATCH',
				body: {
					aktif: formEdit.aktif,
					keterangan: formEdit.keterangan,
					berlaku_sampai: formEdit.berlaku_sampai || null,
					hapus_berlaku_sampai: !formEdit.berlaku_sampai
				}
			});
			editTarget = null;
			info = `Akses web personel ${target.nama} diperbarui.`;
			await muat(meta.page);
		} catch (err) {
			errorEdit = pesan(err);
		} finally {
			menyimpanEdit = false;
		}
	}

	async function hapusAkses(row: AksesWebPersonel) {
		if (!confirm(`Cabut akses web personel untuk ${row.nama} (NRP ${row.nrp})?`)) return;
		menghapus = row.personel_id;
		error = null;
		info = null;
		try {
			await api(`/pengaturan/akses-web-personel/${row.personel_id}`, {
				method: 'DELETE'
			});
			info = `Akses web personel ${row.nama} dicabut.`;
			const halaman = data.length === 1 && meta.page > 1 ? meta.page - 1 : meta.page;
			await muat(halaman);
		} catch (err) {
			error = pesan(err);
		} finally {
			menghapus = null;
		}
	}

	function bukaImpor() {
		imporTeks = '';
		imporKeterangan = '';
		imporBerlaku = '';
		imporHasil = null;
		errorImpor = null;
		info = null;
		imporTerbuka = true;
	}

	async function jalankanImpor() {
		const daftar = imporTeks
			.split(/[\s,;]+/)
			.map((nilai) => nilai.trim())
			.filter(Boolean);
		if (daftar.length === 0) {
			errorImpor = 'Masukkan minimal satu NRP.';
			return;
		}
		menyimpanImpor = true;
		errorImpor = null;
		imporHasil = null;
		try {
			imporHasil = await api<ImporAksesWebPersonelHasil>(
				'/pengaturan/akses-web-personel/impor',
				{
					method: 'POST',
					body: {
						nrp: daftar,
						keterangan: imporKeterangan.trim() || null,
						berlaku_sampai: imporBerlaku || null
					}
				}
			);
			info = `Impor selesai: ${imporHasil.ditambahkan.length} NRP ditambahkan.`;
			await muat(1);
		} catch (err) {
			errorImpor = pesan(err);
		} finally {
			menyimpanImpor = false;
		}
	}

	onMount(async () => {
		if (!superuser) {
			error = 'Halaman ini hanya dapat diakses oleh superuser (admin sistem).';
			memuat = false;
			return;
		}
		await muat(1);
	});
</script>

<svelte:head><title>Akses Web Personel — SIAP Bali</title></svelte:head>

<div class="space-y-4">
	<div class="card flex flex-wrap items-start justify-between gap-3 p-4">
		<div class="flex items-start gap-3">
			<div
				class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-navy-100 text-navy-800"
			>
				<Icon name="users" size={20} />
			</div>
			<div>
				<h1 class="text-sm font-semibold text-slate-800">Akses Web Personel</h1>
				<p class="mt-1 text-xs leading-relaxed text-slate-500">
					Hanya personel yang terdaftar di sini yang dapat login ke web personel.
					Personel lain menggunakan aplikasi Android/iOS. Pengelolaan khusus
					<strong>superuser</strong> (admin sistem).
				</p>
			</div>
		</div>
		<div class="flex flex-wrap gap-2">
			<button class="btn btn-ghost border border-slate-300" onclick={bukaImpor}>
				<Icon name="upload" size={16} /> Impor NRP
			</button>
			<button class="btn btn-primary" onclick={bukaTambah}>
				<Icon name="plus" size={16} /> Tambah Personel
			</button>
		</div>
	</div>

	<p class="rounded-lg bg-sky-50 px-4 py-2 text-xs text-sky-700 ring-1 ring-sky-200">
		Penegakan allowlist mengikuti saklar server <code>APP__WEB_PERSONEL_ALLOWLIST_ENABLED</code>.
		Bila saklar masih <code>false</code> (default), semua personel aktif masih dapat login web
		personel; isi daftar ini terlebih dahulu sebelum saklar dinyalakan.
	</p>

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

	{#if superuser}
		<div class="card flex flex-wrap items-end gap-3 p-4">
			<div class="min-w-56 flex-1">
				<label class="label" for="aw-cari">Cari</label>
				<input
					id="aw-cari"
					class="input"
					placeholder="Nama, NRP, satker, atau keterangan"
					bind:value={q}
					onkeydown={(e) => {
						if (e.key === 'Enter') void muat(1);
					}}
				/>
			</div>
			<button class="btn btn-ghost border border-slate-300" onclick={() => void muat(1)}>
				<Icon name="search" size={16} />
			</button>
			<span class="ml-auto text-xs text-slate-500">{meta.total} personel</span>
		</div>

		<div class="card overflow-hidden">
			<div class="overflow-x-auto">
				<table class="w-full">
					<thead class="bg-slate-50">
						<tr>
							<th class="th">NRP</th>
							<th class="th">Personel</th>
							<th class="th">Satker</th>
							<th class="th">Keterangan</th>
							<th class="th">Berlaku Sampai</th>
							<th class="th">Status</th>
							<th class="th">Ditambahkan</th>
							<th class="th">Terakhir Login</th>
							<th class="th text-right">Aksi</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-slate-100">
						{#each data as row (row.personel_id)}
							<tr class="hover:bg-slate-50/70">
								<td class="td text-slate-600">{row.nrp}</td>
								<td class="td">
									<p class="font-medium text-slate-800">{row.nama}</p>
									<p class="text-xs text-slate-500">
										{row.pangkat} · {row.jabatan}{row.unit ? ` · ${row.unit}` : ''}
									</p>
								</td>
								<td class="td text-xs text-slate-600">{row.satker_nama}</td>
								<td class="td max-w-56 text-xs text-slate-600">
									{row.keterangan ?? '—'}
								</td>
								<td class="td text-xs text-slate-600">
									{row.berlaku_sampai
										? formatTanggal(row.berlaku_sampai)
										: 'Tidak terbatas'}
								</td>
								<td class="td">
									<div class="flex flex-wrap gap-1">
										<Badge tone={row.aktif ? 'green' : 'slate'}>
											{row.aktif ? 'Aktif' : 'Nonaktif'}
										</Badge>
										{#if kedaluwarsa(row)}
											<Badge tone="red">Kedaluwarsa</Badge>
										{/if}
									</div>
								</td>
								<td class="td text-xs text-slate-500">
									{row.ditambahkan_oleh_nama ?? '—'}
									<span class="block">{formatWaktu(row.ditambahkan_at)}</span>
								</td>
								<td class="td text-xs text-slate-500">
									{formatWaktu(row.terakhir_login_at)}
								</td>
								<td class="td text-right">
									<div class="flex justify-end gap-1">
										<button
											class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
											onclick={() => bukaEdit(row)}
										>
											Ubah
										</button>
										<button
											class="btn btn-ghost px-2 py-1 text-xs text-rose-600"
											disabled={menghapus === row.personel_id}
											onclick={() => void hapusAkses(row)}
										>
											{menghapus === row.personel_id ? '…' : 'Hapus'}
										</button>
									</div>
								</td>
							</tr>
						{:else}
							<tr>
								<td class="td text-center text-slate-500" colspan="9">
									{memuat
										? 'Memuat…'
										: 'Belum ada personel yang diberi akses web personel.'}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pagination
				page={meta.page}
				bind:perPage={meta.per_page}
				total={meta.total}
				label="personel"
				onchange={(p) => void muat(p)}
			/>
		</div>
	{/if}
</div>

<Modal
	open={tambahTerbuka}
	title="Tambah Akses Web Personel"
	lebar="max-w-3xl"
	onclose={() => {
		if (!menyimpanTambah) tambahTerbuka = false;
	}}
>
	<div class="space-y-4">
		{#if errorTambah}
			<p class="rounded-lg bg-rose-50 px-3 py-2 text-xs text-rose-700 ring-1 ring-rose-200">
				{errorTambah}
			</p>
		{/if}

		{#if personelDipilih}
			<div
				class="flex flex-wrap items-start justify-between gap-2 rounded-lg border border-slate-200 bg-slate-50 p-3"
			>
				<div class="min-w-0">
					<p class="font-medium text-slate-800">{personelDipilih.nama}</p>
					<p class="text-xs text-slate-500">
						{personelDipilih.nrp} · {personelDipilih.pangkat} · {personelDipilih.jabatan} ·
						{personelDipilih.satker_nama}
					</p>
				</div>
				<button
					type="button"
					class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
					onclick={() => {
						personelDipilih = null;
						hasilPersonel = [];
						void cariPersonelData();
					}}
				>
					Ganti
				</button>
			</div>
		{:else}
			<div>
				<form
					class="flex flex-wrap gap-2"
					onsubmit={(e) => {
						e.preventDefault();
						void cariPersonelData();
					}}
				>
					<input
						class="input min-w-56 flex-1"
						placeholder="Cari personel (nama atau NRP)"
						bind:value={cariPersonel}
					/>
					<button type="submit" class="btn btn-ghost border border-slate-300" disabled={mencariPersonel}>
						<Icon name="search" size={16} />
						{mencariPersonel ? 'Mencari…' : 'Cari'}
					</button>
				</form>
				{#if hasilPersonel.length > 0}
					<ul
						class="mt-2 max-h-64 divide-y divide-slate-100 overflow-y-auto rounded-lg border border-slate-200"
					>
						{#each hasilPersonel as p (p.id)}
							<li class="flex items-center justify-between gap-3 px-3 py-2 text-sm">
								<span class="min-w-0">
									<span class="block truncate font-medium text-slate-800">{p.nama}</span>
									<span class="block truncate text-xs text-slate-500">
										{p.nrp} · {p.pangkat} · {p.satker_nama}
									</span>
								</span>
								<button
									type="button"
									class="btn btn-ghost shrink-0 border border-slate-300 px-2 py-1 text-xs"
									onclick={() => {
										personelDipilih = p;
										hasilPersonel = [];
									}}
								>
									Pilih
								</button>
							</li>
						{/each}
					</ul>
				{:else if !mencariPersonel}
					<p class="mt-2 text-xs text-slate-500">Tidak ada personel aktif yang cocok.</p>
				{/if}
			</div>
		{/if}

		<div class="grid gap-3 sm:grid-cols-2">
			<div>
				<label class="label" for="aw-tambah-ket">Keterangan (opsional)</label>
				<input
					id="aw-tambah-ket"
					class="input"
					placeholder="mis. iPhone 7, tidak bisa iOS 16"
					bind:value={formTambah.keterangan}
				/>
			</div>
			<div>
				<label class="label" for="aw-tambah-berlaku">Berlaku Sampai (opsional)</label>
				<input
					id="aw-tambah-berlaku"
					class="input"
					type="date"
					min={hariIniWita()}
					bind:value={formTambah.berlaku_sampai}
				/>
			</div>
		</div>

		<div class="flex justify-end gap-2">
			<button
				type="button"
				class="btn btn-ghost"
				disabled={menyimpanTambah}
				onclick={() => (tambahTerbuka = false)}
			>
				Batal
			</button>
			<button
				type="button"
				class="btn btn-primary"
				disabled={!personelDipilih || menyimpanTambah}
				onclick={() => void simpanTambah()}
			>
				<Icon name="check" size={16} />
				{menyimpanTambah ? 'Menyimpan…' : 'Tambahkan'}
			</button>
		</div>
	</div>
</Modal>

<Modal
	open={!!editTarget}
	title={`Ubah Akses Web Personel${editTarget ? ` — ${editTarget.nama}` : ''}`}
	lebar="max-w-xl"
	onclose={() => {
		if (!menyimpanEdit) editTarget = null;
	}}
>
	{#if editTarget}
		<div class="space-y-4">
			{#if errorEdit}
				<p class="rounded-lg bg-rose-50 px-3 py-2 text-xs text-rose-700 ring-1 ring-rose-200">
					{errorEdit}
				</p>
			{/if}
			<p class="text-xs text-slate-500">
				NRP {editTarget.nrp} · {editTarget.satker_nama}
			</p>
			<label class="flex items-center gap-2 text-sm text-slate-700">
				<input type="checkbox" bind:checked={formEdit.aktif} /> Akses web personel aktif
			</label>
			<div>
				<label class="label" for="aw-edit-ket">Keterangan</label>
				<input id="aw-edit-ket" class="input" bind:value={formEdit.keterangan} />
			</div>
			<div>
				<label class="label" for="aw-edit-berlaku">Berlaku Sampai</label>
				<input
					id="aw-edit-berlaku"
					class="input"
					type="date"
					min={hariIniWita()}
					bind:value={formEdit.berlaku_sampai}
				/>
				<p class="mt-1 text-[11px] text-slate-500">
					Kosongkan tanggal untuk menghapus masa berlaku (berlaku tanpa batas).
				</p>
			</div>
			<div class="flex justify-end gap-2">
				<button
					type="button"
					class="btn btn-ghost"
					disabled={menyimpanEdit}
					onclick={() => (editTarget = null)}
				>
					Batal
				</button>
				<button
					type="button"
					class="btn btn-primary"
					disabled={menyimpanEdit}
					onclick={() => void simpanEdit()}
				>
					{menyimpanEdit ? 'Menyimpan…' : 'Simpan'}
				</button>
			</div>
		</div>
	{/if}
</Modal>

<Modal
	open={imporTerbuka}
	title="Impor NRP ke Allowlist Web Personel"
	lebar="max-w-2xl"
	onclose={() => {
		if (!menyimpanImpor) imporTerbuka = false;
	}}
>
	<div class="space-y-4">
		{#if errorImpor}
			<p class="rounded-lg bg-rose-50 px-3 py-2 text-xs text-rose-700 ring-1 ring-rose-200">
				{errorImpor}
			</p>
		{/if}
		<div>
			<label class="label" for="aw-impor-nrp">Daftar NRP (satu per baris / pisahkan spasi)</label>
			<textarea
				id="aw-impor-nrp"
				class="input min-h-32 font-mono text-xs"
				placeholder="85010101"
				bind:value={imporTeks}
			></textarea>
		</div>
		<div class="grid gap-3 sm:grid-cols-2">
			<div>
				<label class="label" for="aw-impor-ket">Keterangan (opsional)</label>
				<input
					id="aw-impor-ket"
					class="input"
					placeholder="mis. Pengguna iPhone 7"
					bind:value={imporKeterangan}
				/>
			</div>
			<div>
				<label class="label" for="aw-impor-berlaku">Berlaku Sampai (opsional)</label>
				<input
					id="aw-impor-berlaku"
					class="input"
					type="date"
					min={hariIniWita()}
					bind:value={imporBerlaku}
				/>
			</div>
		</div>

		{#if imporHasil}
			<div
				class="space-y-1 rounded-lg bg-emerald-50 px-3 py-2 text-xs text-emerald-800 ring-1 ring-emerald-200"
			>
				<p class="font-semibold">Hasil impor</p>
				<p>
					Ditambahkan ({imporHasil.ditambahkan.length}):
					{imporHasil.ditambahkan.join(', ') || '—'}
				</p>
				<p>
					Sudah ada ({imporHasil.sudah_ada.length}):
					{imporHasil.sudah_ada.join(', ') || '—'}
				</p>
				<p>
					Tidak ditemukan ({imporHasil.tidak_ditemukan.length}):
					{imporHasil.tidak_ditemukan.join(', ') || '—'}
				</p>
				{#if imporHasil.ditolak.length > 0}
					<div class="text-rose-700">
						<p>Ditolak ({imporHasil.ditolak.length}):</p>
						<ul class="list-disc pl-5">
							{#each imporHasil.ditolak as item (item.nrp)}
								<li>{item.nrp}: {item.alasan}</li>
							{/each}
						</ul>
					</div>
				{/if}
			</div>
		{/if}

		<div class="flex justify-end gap-2">
			<button
				type="button"
				class="btn btn-ghost"
				disabled={menyimpanImpor}
				onclick={() => (imporTerbuka = false)}
			>
				Tutup
			</button>
			<button
				type="button"
				class="btn btn-primary"
				disabled={menyimpanImpor}
				onclick={() => void jalankanImpor()}
			>
				<Icon name="upload" size={16} />
				{menyimpanImpor ? 'Mengimpor…' : 'Impor'}
			</button>
		</div>
	</div>
</Modal>
