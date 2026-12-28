<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import type {
		FotoWajahRobot,
		ListResponse,
		PersonelRobot,
		PersonelRobotDetail,
		PersonelTersedia
	} from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import FotoBlob from '#lib/components/FotoBlob.svelte';
	import { potongWajahDariFile } from '#lib/wajah';

	let rows = $state<PersonelRobot[]>([]);
	let total = $state(0);
	let page = $state(1);
	let perPage = $state(25);
	let q = $state('');
	let memuat = $state(true);
	let error = $state<string | null>(null);

	let modalTambah = $state(false);
	let kandidat = $state<PersonelTersedia[]>([]);
	let kandidatTotal = $state(0);
	let kandidatPage = $state(1);
	let kandidatQ = $state('');
	let memuatKandidat = $state(false);
	let menambahId = $state<string | null>(null);

	let detail = $state<PersonelRobotDetail | null>(null);
	let modalDetail = $state(false);
	let menyimpan = $state(false);
	let pesanDetail = $state<string | null>(null);
	let errorDetail = $state<string | null>(null);
	let unggahProses = $state(false);
	let unggahPesan = $state<string | null>(null);

	let formAktif = $state(true);
	let formMasukMulai = $state('07:00');
	let formMasukSelesai = $state('07:30');
	let formPulangMulai = $state('16:00');
	let formPulangSelesai = $state('16:30');
	let formKanal = $state<'android' | 'ios'>('android');

	let hapusTarget = $state<PersonelRobot | null>(null);
	let menghapus = $state(false);

	let timerCari: ReturnType<typeof setTimeout> | null = null;

	async function muat() {
		memuat = true;
		error = null;
		try {
			const data = await api<ListResponse<PersonelRobot>>(
				`/robot/personel?q=${encodeURIComponent(q.trim())}&page=${page}&per_page=${perPage}`
			);
			rows = data.data;
			total = data.meta.total;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat daftar anggota robot.';
		} finally {
			memuat = false;
		}
	}

	function cari() {
		page = 1;
		void muat();
	}

	function gantiHalaman(halaman: number) {
		page = halaman;
		void muat();
	}

	async function muatKandidat() {
		memuatKandidat = true;
		try {
			const data = await api<ListResponse<PersonelTersedia>>(
				`/robot/personel/tersedia?q=${encodeURIComponent(kandidatQ.trim())}&page=${kandidatPage}&per_page=20`
			);
			kandidat = data.data;
			kandidatTotal = data.meta.total;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat kandidat personel.';
		} finally {
			memuatKandidat = false;
		}
	}

	function bukaTambah() {
		modalTambah = true;
		kandidatQ = '';
		kandidatPage = 1;
		void muatKandidat();
	}

	function padaInputKandidat() {
		if (timerCari) clearTimeout(timerCari);
		timerCari = setTimeout(() => {
			kandidatPage = 1;
			void muatKandidat();
		}, 300);
	}

	async function tambahKandidat(item: PersonelTersedia) {
		menambahId = item.id;
		error = null;
		try {
			const hasil = await api<PersonelRobotDetail>('/robot/personel', {
				method: 'POST',
				body: { personel_id: item.id }
			});
			modalTambah = false;
			await muat();
			isiFormDetail(hasil);
			modalDetail = true;
			detail = hasil;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal menambahkan personel.';
		} finally {
			menambahId = null;
		}
	}

	function isiFormDetail(data: PersonelRobotDetail) {
		formAktif = data.aktif;
		formMasukMulai = data.jam_masuk_mulai;
		formMasukSelesai = data.jam_masuk_selesai;
		formPulangMulai = data.jam_pulang_mulai;
		formPulangSelesai = data.jam_pulang_selesai;
		formKanal = data.kanal_absensi === 'ios' ? 'ios' : 'android';
	}

	async function bukaDetail(personelId: string) {
		pesanDetail = null;
		errorDetail = null;
		unggahPesan = null;
		try {
			const data = await api<PersonelRobotDetail>(`/robot/personel/${personelId}`);
			detail = data;
			isiFormDetail(data);
			modalDetail = true;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat detail anggota robot.';
		}
	}

	async function simpanDdetail() {
		if (!detail) return;
		menyimpan = true;
		errorDetail = null;
		pesanDetail = null;
		try {
			const hasil = await api<PersonelRobotDetail>(`/robot/personel/${detail.personel_id}`, {
				method: 'PATCH',
				body: {
					aktif: formAktif,
					jam_masuk_mulai: formMasukMulai,
					jam_masuk_selesai: formMasukSelesai,
					jam_pulang_mulai: formPulangMulai,
					jam_pulang_selesai: formPulangSelesai,
					kanal_absensi: formKanal
				}
			});
			detail = hasil;
			isiFormDetail(hasil);
			pesanDetail = 'Pengaturan anggota robot disimpan.';
			await muat();
		} catch (err) {
			errorDetail = err instanceof ApiError ? err.message : 'Gagal menyimpan pengaturan.';
		} finally {
			menyimpan = false;
		}
	}

	async function padaPilihFoto(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const files = [...(input.files ?? [])];
		if (!detail || files.length === 0) return;
		unggahProses = true;
		unggahPesan = 'Menyiapkan deteksi wajah…';
		errorDetail = null;
		const formData = new FormData();
		const gagal: string[] = [];
		let berhasil = 0;

		for (let i = 0; i < files.length; i++) {
			unggahPesan = `Memotong wajah ${i + 1}/${files.length}…`;
			try {
				const potong = await potongWajahDariFile(files[i]);
				formData.append('foto', potong, potong.name);
				berhasil += 1;
			} catch (err) {
				gagal.push(`${files[i].name}: ${err instanceof Error ? err.message : 'gagal diproses'}`);
			}
		}

		try {
			if (berhasil > 0) {
				unggahPesan = `Mengunggah ${berhasil} foto…`;
				const hasil = await api<FotoWajahRobot[]>(
					`/robot/personel/${detail.personel_id}/foto-wajah`,
					{ method: 'POST', body: formData }
				);
				detail = {
					...detail,
					foto_wajah: hasil,
					jumlah_foto: hasil.length,
					siap: hasil.length > 0 && detail.peringatan.filter((p) => !p.includes('foto')).length === 0
				};
				unggahPesan = `${berhasil} foto wajah diunggah dan dipotong pas wajah.`;
				await muat();
			}
			if (gagal.length > 0) {
				errorDetail = `Sebagian foto gagal: ${gagal.join('; ')}`;
			}
		} catch (err) {
			errorDetail = err instanceof ApiError ? err.message : 'Gagal mengunggah foto wajah.';
		} finally {
			input.value = '';
			unggahProses = false;
		}
	}

	async function hapusFoto(fotoId: string) {
		if (!detail) return;
		if (!confirm('Hapus foto wajah referensi robot ini?')) return;
		try {
			await api(`/robot/foto-wajah/${fotoId}`, { method: 'DELETE' });
			await bukaDetail(detail.personel_id);
			await muat();
		} catch (err) {
			errorDetail = err instanceof ApiError ? err.message : 'Gagal menghapus foto wajah.';
		}
	}

	async function hapusAnggota() {
		if (!hapusTarget) return;
		menghapus = true;
		try {
			await api(`/robot/personel/${hapusTarget.personel_id}`, { method: 'DELETE' });
			hapusTarget = null;
			await muat();
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal menghapus anggota robot.';
		} finally {
			menghapus = false;
		}
	}

	onMount(muat);
</script>

<svelte:head>
	<title>Anggota Robot — Robot Absensi</title>
</svelte:head>

<div class="space-y-4">
	<div class="flex flex-wrap items-end justify-between gap-3">
		<div>
			<h2 class="text-lg font-semibold text-slate-800">Daftar Anggota Robot</h2>
			<p class="text-sm text-slate-500">
				Personel di daftar ini akan dibuatkan absensi otomatis dan boleh diedit lewat halaman
				Kelola Absensi. Data diambil dari tabel personel.
			</p>
		</div>
		<button type="button" class="btn btn-primary" onclick={bukaTambah}>
			<Icon name="plus" size={16} />
			Tambah Personel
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
		<div class="flex flex-wrap items-center gap-2 border-b border-slate-100 p-3">
			<div class="relative min-w-56 flex-1">
				<span class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-slate-400">
					<Icon name="search" size={15} />
				</span>
				<input
					class="input pl-9"
					placeholder="Cari nama, NRP, atau satker…"
					bind:value={q}
					onkeydown={(e) => {
						if (e.key === 'Enter') cari();
					}}
				/>
			</div>
			<button type="button" class="btn btn-ghost border border-slate-300" onclick={cari}>
				Cari
			</button>
		</div>

		{#if memuat}
			<div class="p-8 text-center text-sm text-slate-500">Memuat…</div>
		{:else if rows.length === 0}
			<div class="p-8 text-center text-sm text-slate-500">
				Belum ada anggota robot. Klik <b>Tambah Personel</b> untuk memilih dari data personel.
			</div>
		{:else}
			<div class="overflow-x-auto">
				<table class="w-full">
					<thead class="bg-slate-50">
						<tr>
							<th class="th">Personel</th>
							<th class="th">Satker</th>
							<th class="th">Rentang Masuk</th>
							<th class="th">Rentang Pulang</th>
							<th class="th">Foto Wajah</th>
							<th class="th">Status</th>
							<th class="th text-right">Aksi</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-slate-100">
						{#each rows as item (item.personel_id)}
							<tr>
								<td class="td">
									<p class="font-medium text-slate-800">{item.nama}</p>
									<p class="text-xs text-slate-500">
										{item.nrp ?? '-'} · {item.pangkat}
									</p>
								</td>
								<td class="td text-slate-600">{item.satker_nama}</td>
								<td class="td whitespace-nowrap font-mono text-xs text-slate-700">
									{item.jam_masuk_mulai}–{item.jam_masuk_selesai}
								</td>
								<td class="td whitespace-nowrap font-mono text-xs text-slate-700">
									{item.jam_pulang_mulai}–{item.jam_pulang_selesai}
								</td>
								<td class="td">
									{#if item.jumlah_foto > 0}
										<Badge tone="green">{item.jumlah_foto} foto</Badge>
									{:else}
										<Badge tone="amber">Belum ada</Badge>
									{/if}
								</td>
								<td class="td">
									<div class="flex flex-wrap gap-1.5">
										{#if item.aktif}
											<Badge tone="green">Aktif</Badge>
										{:else}
											<Badge tone="slate">Nonaktif</Badge>
										{/if}
										<Badge tone={item.kanal_absensi === 'ios' ? 'blue' : 'green'}>
											{item.kanal_absensi === 'ios' ? 'iOS' : 'Android'}
										</Badge>
										{#if !item.personel_aktif}
											<Badge tone="red">Personel nonaktif</Badge>
										{/if}
									</div>
								</td>
								<td class="td text-right whitespace-nowrap">
									<button
										type="button"
										class="btn btn-ghost border border-slate-300 px-3 py-1.5 text-xs"
										onclick={() => bukaDetail(item.personel_id)}
									>
										Atur
									</button>
									<button
										type="button"
										class="btn btn-ghost ml-1 border border-rose-200 px-3 py-1.5 text-xs text-rose-600 hover:bg-rose-50"
										onclick={() => (hapusTarget = item)}
									>
										Hapus
									</button>
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{/if}

		<Pagination
			{page}
			bind:perPage
			{total}
			onchange={gantiHalaman}
			label="anggota robot"
		/>
	</div>
</div>

<Modal open={modalTambah} title="Tambah Personel ke Robot" lebar="max-w-2xl" onclose={() => (modalTambah = false)}>
	<div class="space-y-3">
		<p class="text-sm text-slate-600">
			Cari personel aktif dari data personel lalu klik <b>Tambah</b>. Setelah ditambahkan, atur
			rentang jam kantor dan unggah foto wajah referensi.
		</p>
		<div class="relative">
			<span class="pointer-events-none absolute inset-y-0 left-3 flex items-center text-slate-400">
				<Icon name="search" size={15} />
			</span>
			<input
				class="input pl-9"
				placeholder="Cari nama, NRP, atau satker…"
				bind:value={kandidatQ}
				oninput={padaInputKandidat}
			/>
		</div>
		<div class="max-h-80 overflow-y-auto rounded-lg border border-slate-200">
			{#if memuatKandidat}
				<div class="p-6 text-center text-sm text-slate-500">Memuat…</div>
			{:else if kandidat.length === 0}
				<div class="p-6 text-center text-sm text-slate-500">
					Tidak ada personel tersedia yang cocok.
				</div>
			{:else}
				<ul class="divide-y divide-slate-100">
					{#each kandidat as item (item.id)}
						<li class="flex items-center gap-3 px-3 py-2.5">
							<div class="min-w-0 flex-1">
								<p class="truncate text-sm font-medium text-slate-800">{item.nama}</p>
								<p class="truncate text-xs text-slate-500">
									{item.nrp ?? '-'} · {item.pangkat} · {item.satker_nama}
								</p>
							</div>
							<button
								type="button"
								class="btn btn-primary px-3 py-1.5 text-xs"
								disabled={menambahId === item.id}
								onclick={() => tambahKandidat(item)}
							>
								{menambahId === item.id ? 'Menambah…' : 'Tambah'}
							</button>
						</li>
					{/each}
				</ul>
			{/if}
		</div>
		<div class="flex items-center justify-between text-xs text-slate-500">
			<span>{kandidatTotal} personel tersedia</span>
			<div class="flex items-center gap-2">
				<button
					type="button"
					class="btn btn-ghost border border-slate-300 px-2.5 py-1 text-xs"
					disabled={kandidatPage <= 1}
					onclick={() => {
						kandidatPage -= 1;
						void muatKandidat();
					}}
				>
					Sebelumnya
				</button>
				<span>Hal. {kandidatPage}</span>
				<button
					type="button"
					class="btn btn-ghost border border-slate-300 px-2.5 py-1 text-xs"
					disabled={kandidatPage * 20 >= kandidatTotal}
					onclick={() => {
						kandidatPage += 1;
						void muatKandidat();
					}}
				>
					Berikutnya
				</button>
			</div>
		</div>
		<div class="flex justify-end">
			<button type="button" class="btn btn-ghost" onclick={() => (modalTambah = false)}>
				Tutup
			</button>
		</div>
	</div>
</Modal>

<Modal
	open={modalDetail && !!detail}
	title={`Pengaturan Robot — ${detail?.nama ?? ''}`}
	lebar="max-w-3xl"
	onclose={() => (modalDetail = false)}
>
	{#if detail}
		<div class="space-y-5">
			{#if errorDetail}
				<div
					class="rounded-lg bg-rose-50 px-3 py-2 text-sm text-rose-700 ring-1 ring-rose-200"
				>
					{errorDetail}
				</div>
			{/if}
			{#if pesanDetail}
				<div
					class="rounded-lg bg-emerald-50 px-3 py-2 text-sm text-emerald-700 ring-1 ring-emerald-200"
				>
					{pesanDetail}
				</div>
			{/if}

			<div class="grid gap-3 rounded-lg bg-slate-50 p-3 text-sm sm:grid-cols-2">
				<div>
					<p class="text-xs text-slate-500">Personel</p>
					<p class="font-medium text-slate-800">{detail.nama}</p>
					<p class="text-xs text-slate-500">
						{detail.nrp ?? '-'} · {detail.pangkat} · {detail.satker_nama}
					</p>
				</div>
				<div>
					<p class="text-xs text-slate-500">Titik Dinas Kantor Satker</p>
					{#if detail.titik_dinas.length > 0}
						<ul class="space-y-1">
							{#each detail.titik_dinas as titik (titik.id)}
								<li class="text-xs text-slate-600">
									<b>{titik.nama}</b>
									({titik.latitude}, {titik.longitude}) · radius {titik.radius_m} m
								</li>
							{/each}
						</ul>
					{:else}
						<p class="text-xs text-rose-600">
							Belum ada titik dinas aktif. Atur di dashboard → Titik Dinas.
						</p>
					{/if}
				</div>
				<div class="sm:col-span-2">
					<p class="text-xs text-slate-500">Titik Strong Point (Penempatan PH)</p>
					{#if detail.penempatan.length > 0}
						<div class="mt-1 flex flex-wrap gap-1.5">
							{#each detail.penempatan as titik (titik.id)}
								<Badge tone={titik.is_active ? 'blue' : 'slate'}>
									{titik.nama} · {titik.radius_m} m
								</Badge>
							{/each}
						</div>
					{:else}
						<p class="text-xs text-amber-700">
							Belum ditempatkan pada titik strong point (diperlukan untuk jadwal PH).
						</p>
					{/if}
				</div>
			</div>

			{#if detail.peringatan.length > 0}
				<div
					class="flex items-start gap-2 rounded-lg bg-amber-50 px-3 py-2 text-sm text-amber-800 ring-1 ring-amber-200"
				>
					<Icon name="alert" size={16} class="mt-0.5 shrink-0" />
					<ul class="list-disc pl-4">
						{#each detail.peringatan as pesan (pesan)}
							<li>{pesan}</li>
						{/each}
					</ul>
				</div>
			{/if}

			<form
				class="space-y-4"
				onsubmit={(e) => {
					e.preventDefault();
					void simpanDdetail();
				}}
			>
				<div class="flex flex-wrap items-center justify-between gap-3">
					<div>
						<h3 class="text-sm font-semibold text-slate-800">Pengaturan Dinas Kantor</h3>
						<p class="text-xs text-slate-500">
							Robot memilih jam acak di dalam rentang ini dan tidak mengulang jam yang sama
							dengan absensi sebelumnya.
						</p>
					</div>
					<label class="flex items-center gap-2 text-sm text-slate-700">
						<input type="checkbox" class="size-4" bind:checked={formAktif} />
						Aktifkan robot untuk personel ini
					</label>
				</div>

				<div class="grid gap-3 sm:grid-cols-2">
					<div>
						<label class="label" for="jm-mulai">Jam Masuk — Mulai</label>
						<input id="jm-mulai" class="input" type="time" bind:value={formMasukMulai} required />
					</div>
					<div>
						<label class="label" for="jm-selesai">Jam Masuk — Selesai</label>
						<input
							id="jm-selesai"
							class="input"
							type="time"
							bind:value={formMasukSelesai}
							required
						/>
					</div>
					<div>
						<label class="label" for="jp-mulai">Jam Pulang — Mulai</label>
						<input id="jp-mulai" class="input" type="time" bind:value={formPulangMulai} required />
					</div>
					<div>
						<label class="label" for="jp-selesai">Jam Pulang — Selesai</label>
						<input
							id="jp-selesai"
							class="input"
							type="time"
							bind:value={formPulangSelesai}
							required
						/>
					</div>

					<div class="sm:col-span-2">
						<label class="label" for="kanal-absensi">Kanal Absensi di Laporan</label>
						<select id="kanal-absensi" class="input" bind:value={formKanal}>
							<option value="android">Android</option>
							<option value="ios">iOS</option>
						</select>
						<p class="mt-1 text-xs text-slate-500">
							Kanal perangkat yang dicatat pada absensi robot, sehingga laporan dashboard
							tampil seperti absensi Android/iOS biasa.
						</p>
					</div>
				</div>

				<div class="flex justify-end">
					<button type="submit" class="btn btn-primary" disabled={menyimpan}>
						{menyimpan ? 'Menyimpan…' : 'Simpan Pengaturan'}
					</button>
				</div>
			</form>

			<div class="border-t border-slate-200 pt-4">
				<div class="flex flex-wrap items-center justify-between gap-2">
					<div>
						<h3 class="text-sm font-semibold text-slate-800">Foto Wajah Referensi Robot</h3>
						<p class="text-xs text-slate-500">
							Unggah sebanyak-banyaknya (JPG/PNG, maks. 5 MB/foto). Setiap foto otomatis
							dideteksi wajah lalu dipotong pas wajah sebelum disimpan.
						</p>
					</div>
					<label class="btn btn-gold cursor-pointer">
						<Icon name="upload" size={16} />
						{unggahProses ? 'Memproses…' : 'Unggah Foto'}
						<input
							type="file"
							accept="image/jpeg,image/png"
							multiple
							class="hidden"
							disabled={unggahProses}
							onchange={padaPilihFoto}
						/>
					</label>
				</div>
				{#if unggahPesan}
					<p class="mt-2 text-xs text-slate-600">{unggahPesan}</p>
				{/if}
				{#if detail.foto_wajah.length === 0}
					<p class="mt-3 rounded-lg bg-amber-50 px-3 py-2 text-xs text-amber-800 ring-1 ring-amber-200">
						Belum ada foto wajah. Minimal satu foto wajib diunggah agar robot dapat membuat
						absensi.
					</p>
				{:else}
					<div class="mt-3 grid grid-cols-3 gap-3 sm:grid-cols-5">
						{#each detail.foto_wajah as foto (foto.id)}
							<div class="relative overflow-hidden rounded-lg border border-slate-200">
								<FotoBlob
									src={foto.foto_url}
									alt="Foto wajah referensi"
									class="aspect-square w-full object-cover"
								/>
								<button
									type="button"
									class="absolute top-1 right-1 rounded-full bg-white/90 p-1 text-rose-600 shadow hover:bg-white"
									aria-label="Hapus foto"
									onclick={() => hapusFoto(foto.id)}
								>
									<Icon name="trash" size={13} />
								</button>
							</div>
						{/each}
					</div>
				{/if}
			</div>

			<div class="flex justify-end border-t border-slate-200 pt-3">
				<button type="button" class="btn btn-ghost" onclick={() => (modalDetail = false)}>
					Tutup
				</button>
			</div>
		</div>
	{/if}
</Modal>

<Modal open={!!hapusTarget} title="Hapus dari Daftar Robot" onclose={() => (hapusTarget = null)}>
	{#if hapusTarget}
		<div class="space-y-4 text-sm">
			<p class="text-slate-600">
				Hapus <strong>{hapusTarget.nama}</strong> dari daftar Anggota Robot?
			</p>
			<p class="rounded-lg bg-amber-50 px-3 py-2 text-xs text-amber-800 ring-1 ring-amber-200">
				Pengaturan robot, foto referensi robot, dan jadwal robot milik personel ini akan
				dihapus. Data personel, absensi yang sudah tercatat, dan penempatan strong point tidak
				dihapus.
			</p>
			<div class="flex justify-end gap-2">
				<button type="button" class="btn btn-ghost" onclick={() => (hapusTarget = null)}>
					Batal
				</button>
				<button type="button" class="btn btn-danger" disabled={menghapus} onclick={hapusAnggota}>
					{menghapus ? 'Menghapus…' : 'Hapus dari Daftar'}
				</button>
			</div>
		</div>
	{/if}
</Modal>
