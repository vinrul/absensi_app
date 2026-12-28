<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import type {
		JadwalRobot,
		ListResponse,
		PersonelRobot,
		PersonelRobotDetail,
		StatusKehadiran,
		TitikOperasi
	} from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Combobox from '#lib/components/Combobox.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import PetaPicker from '#lib/components/PetaPicker.svelte';
	import {
		akhirBulan,
		awalBulan,
		formatTanggal,
		hariIniWita,
		labelStatus,
		nadaStatus
	} from '#lib/format';

	let bulan = $state(hariIniWita().slice(0, 7));
	let personelFilter = $state('');
	let jadwal = $state<JadwalRobot[]>([]);
	let anggota = $state<PersonelRobot[]>([]);
	let titikOperasi = $state<TitikOperasi[]>([]);
	let memuat = $state(true);
	let error = $state<string | null>(null);

	let modalTerbuka = $state(false);
	let menyimpan = $state(false);
	let errorForm = $state<string | null>(null);
	let detailForm = $state<PersonelRobotDetail | null>(null);
	let memuatDetail = $state(false);

	let formId = $state<string | null>(null);
	let formPersonel = $state('');
	let formTanggal = $state(hariIniWita());
	let formStatus = $state<StatusKehadiran>('ph');
	let formJamMulai = $state('08:00');
	let formJamSelesai = $state('16:00');
	let formStrongPoint = $state('');
	let formTitikOperasi = $state('');
	let formLat = $state('');
	let formLng = $state('');
	let formCatatan = $state('');

	let hapusTarget = $state<JadwalRobot | null>(null);
	let menghapus = $state(false);

	const opsiPersonel = $derived(
		anggota.map((item) => ({
			value: item.personel_id,
			label: item.nama,
			keterangan: `${item.nrp ?? '-'} · ${item.satker_nama}`
		}))
	);

	const opsiPersonelFilter = $derived([
		{ value: '', label: 'Semua anggota robot' },
		...opsiPersonel
	]);

	const opsiStatus = [
		{ value: 'ph', label: 'PH / Strong Point' },
		{ value: 'operasi', label: 'Operasi / Pam' },
		{ value: 'dinas_luar', label: 'Dinas Luar' },
		{ value: 'izin', label: 'Izin' },
		{ value: 'cuti', label: 'Cuti' },
		{ value: 'sakit', label: 'Sakit' }
	];

	const opsiTitikOperasi = $derived([
		{ value: '', label: '— Isi koordinat manual / tanpa titik operasi —' },
		...titikOperasi.map((titik) => ({
			value: titik.id,
			label: titik.nama,
			keterangan: `${titik.operasi_nama} · ${titik.latitude}, ${titik.longitude}`
		}))
	]);

	const opsiStrongPoint = $derived(
		(detailForm?.penempatan ?? []).map((titik) => ({
			value: titik.id,
			label: titik.nama,
			keterangan: `radius ${titik.radius_m} m`
		}))
	);

	const perluCheckout = $derived(['ph', 'operasi', 'dinas_luar'].includes(formStatus));
	const latPeta = $derived(angkaAtauNull(formLat));
	const lngPeta = $derived(angkaAtauNull(formLng));
	const radiusPeta = $derived(
		titikOperasi.find((titik) => titik.id === formTitikOperasi)?.radius_m ?? 20
	);

	function angkaAtauNull(teks: string): number | null {
		const bersih = teks.trim();
		if (!bersih) return null;
		const nilai = Number(bersih);
		return Number.isFinite(nilai) ? nilai : null;
	}

	function pilihDariPeta(lat: number, lng: number) {
		formLat = lat.toFixed(7);
		formLng = lng.toFixed(7);
	}

	async function muat() {
		memuat = true;
		error = null;
		try {
			const dari = awalBulan(`${bulan}-01`);
			const sampai = akhirBulan(dari);
			const params = new URLSearchParams({ dari, sampai });
			if (personelFilter) params.set('personel_id', personelFilter);
			jadwal = await api<JadwalRobot[]>(`/robot/jadwal?${params.toString()}`);
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat jadwal robot.';
		} finally {
			memuat = false;
		}
	}

	async function muatAwal() {
		try {
			const [daftarAnggota, daftarTitik] = await Promise.all([
				api<ListResponse<PersonelRobot>>('/robot/personel?per_page=200'),
				api<TitikOperasi[]>('/titik-operasi')
			]);
			anggota = daftarAnggota.data;
			titikOperasi = daftarTitik;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat data pendukung.';
		}
		await muat();
	}

	async function muatDetailForm(pid: string, pilihStrongPoint?: string | null) {
		detailForm = null;
		if (!pid) return;
		memuatDetail = true;
		try {
			const data = await api<PersonelRobotDetail>(`/robot/personel/${pid}`);
			if (formPersonel !== pid) return;
			detailForm = data;
			if (formStatus === 'ph') {
				const cocok = pilihStrongPoint
					? data.penempatan.find((titik) => titik.id === pilihStrongPoint)
					: undefined;
				if (cocok) {
					formStrongPoint = cocok.id;
				} else if (data.penempatan.length === 1) {
					formStrongPoint = data.penempatan[0].id;
				} else if (!data.penempatan.some((titik) => titik.id === formStrongPoint)) {
					formStrongPoint = '';
				}
			}
		} catch (err) {
			errorForm =
				err instanceof ApiError ? err.message : 'Gagal memuat data penempatan personel.';
		} finally {
			memuatDetail = false;
		}
	}

	function bukaTambah() {
		formId = null;
		formPersonel = '';
		formTanggal = hariIniWita();
		formStatus = 'ph';
		formJamMulai = '08:00';
		formJamSelesai = '16:00';
		formStrongPoint = '';
		formTitikOperasi = '';
		formLat = '';
		formLng = '';
		formCatatan = '';
		detailForm = null;
		errorForm = null;
		modalTerbuka = true;
	}

	function bukaEdit(item: JadwalRobot) {
		formId = item.id;
		formPersonel = item.personel_id;
		formTanggal = item.tanggal;
		formStatus = item.status;
		formJamMulai = item.jam_mulai ?? '';
		formJamSelesai = item.jam_selesai ?? '';
		formStrongPoint = item.strong_point_id ?? '';
		formTitikOperasi = item.titik_operasi_id ?? '';
		formLat = item.latitude != null ? String(item.latitude) : '';
		formLng = item.longitude != null ? String(item.longitude) : '';
		formCatatan = item.catatan ?? '';
		detailForm = null;
		errorForm = null;
		modalTerbuka = true;
		void muatDetailForm(item.personel_id, item.strong_point_id);
	}

	function pilihPersonelForm(nilai: string) {
		formPersonel = nilai;
		formStrongPoint = '';
		void muatDetailForm(nilai);
	}

	function pilihStatusForm(nilai: string) {
		formStatus = nilai as StatusKehadiran;
		errorForm = null;
		if (formStatus === 'ph') {
			if (!formJamMulai) formJamMulai = '08:00';
			if (!formJamSelesai) formJamSelesai = '16:00';
			if (detailForm && detailForm.penempatan.length === 1) {
				formStrongPoint = detailForm.penempatan[0].id;
			}
		} else if (formStatus === 'operasi' || formStatus === 'dinas_luar') {
			if (!formJamMulai) formJamMulai = '08:00';
			if (!formJamSelesai) formJamSelesai = '12:00';
			formStrongPoint = '';
		} else {
			formJamMulai = formJamMulai || '';
			formJamSelesai = '';
			formStrongPoint = '';
			formTitikOperasi = '';
			formLat = '';
			formLng = '';
		}
	}

	function pilihTitikOperasi(nilai: string) {
		formTitikOperasi = nilai;
		const titik = titikOperasi.find((item) => item.id === nilai);
		if (titik) {
			formLat = String(titik.latitude);
			formLng = String(titik.longitude);
		}
	}

	async function simpan(event: SubmitEvent) {
		event.preventDefault();
		errorForm = null;
		if (!formPersonel) {
			errorForm = 'Pilih anggota robot terlebih dahulu.';
			return;
		}
		const payload: Record<string, unknown> = {
			personel_id: formPersonel,
			tanggal: formTanggal,
			status: formStatus,
			jam_mulai: formJamMulai.trim() || null,
			jam_selesai: perluCheckout ? formJamSelesai.trim() || null : null,
			catatan: formCatatan.trim() || null
		};
		if (formStatus === 'ph') {
			payload.strong_point_id = formStrongPoint || null;
		}
		if (formStatus === 'operasi' || formStatus === 'dinas_luar') {
			if (formStatus === 'operasi') payload.titik_operasi_id = formTitikOperasi || null;
			payload.latitude = formLat.trim() ? Number(formLat) : null;
			payload.longitude = formLng.trim() ? Number(formLng) : null;
		}
		menyimpan = true;
		try {
			if (formId) {
				await api<JadwalRobot>(`/robot/jadwal/${formId}`, { method: 'PATCH', body: payload });
			} else {
				await api<JadwalRobot>('/robot/jadwal', { method: 'POST', body: payload });
			}
			modalTerbuka = false;
			await muat();
		} catch (err) {
			errorForm = err instanceof ApiError ? err.message : 'Gagal menyimpan jadwal.';
		} finally {
			menyimpan = false;
		}
	}

	async function hapusJadwal() {
		if (!hapusTarget) return;
		menghapus = true;
		try {
			await api(`/robot/jadwal/${hapusTarget.id}`, { method: 'DELETE' });
			hapusTarget = null;
			await muat();
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal menghapus jadwal.';
		} finally {
			menghapus = false;
		}
	}

	onMount(muatAwal);
</script>

<svelte:head>
	<title>Jadwal Robot — Robot Absensi</title>
</svelte:head>

<div class="space-y-4">
	<div class="flex flex-wrap items-end justify-between gap-3">
		<div>
			<h2 class="text-lg font-semibold text-slate-800">Jadwal Status Robot</h2>
			<p class="text-sm text-slate-500">
				Jadwal PH, Operasi, Dinas Luar, Izin/Cuti/Sakit pada suatu tanggal akan didahulukan dan
				menggantikan Dinas Kantor.
			</p>
		</div>
		<button type="button" class="btn btn-primary" onclick={bukaTambah}>
			<Icon name="plus" size={16} />
			Tambah Jadwal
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
				<label class="label" for="bulan">Bulan</label>
				<input
					id="bulan"
					type="month"
					class="input w-auto"
					bind:value={bulan}
					onchange={muat}
				/>
			</div>
			<div class="min-w-56">
				<label class="label" for="filter-personel">Personel</label>
				<Combobox
					id="filter-personel"
					value={personelFilter}
					options={opsiPersonelFilter}
					placeholder="Semua anggota robot"
					onchange={(nilai) => {
						personelFilter = nilai;
						void muat();
					}}
				/>
			</div>
			<button type="button" class="btn btn-ghost border border-slate-300" onclick={muat}>
				<Icon name="refresh" size={15} />
				Muat ulang
			</button>
		</div>

		{#if memuat}
			<div class="p-8 text-center text-sm text-slate-500">Memuat…</div>
		{:else if jadwal.length === 0}
			<div class="p-8 text-center text-sm text-slate-500">
				Belum ada jadwal pada bulan ini. Jika tidak ada jadwal, robot menjalankan Dinas Kantor
				sesuai pengaturan anggota.
			</div>
		{:else}
			<div class="overflow-x-auto">
				<table class="w-full">
					<thead class="bg-slate-50">
						<tr>
							<th class="th">Tanggal</th>
							<th class="th">Personel</th>
							<th class="th">Status</th>
							<th class="th">Jam</th>
							<th class="th">Titik / Lokasi</th>
							<th class="th">Catatan</th>
							<th class="th text-right">Aksi</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-slate-100">
						{#each jadwal as item (item.id)}
							<tr>
								<td class="td whitespace-nowrap font-medium text-slate-800">
									{formatTanggal(item.tanggal)}
								</td>
								<td class="td">
									<p class="font-medium text-slate-800">{item.personel_nama}</p>
									<p class="text-xs text-slate-500">
										{item.personel_nrp ?? '-'} · {item.satker_nama}
									</p>
								</td>
								<td class="td">
									<Badge tone={nadaStatus(item.status)}>{labelStatus(item.status)}</Badge>
									{#if item.status === 'ph' && item.strong_point_nama}
										<p class="mt-1 text-xs text-slate-500">{item.strong_point_nama}</p>
									{/if}
								</td>
								<td class="td whitespace-nowrap font-mono text-xs text-slate-700">
									{#if item.status === 'ph'}
										{item.jam_mulai}–{item.jam_selesai}
										<p class="mt-0.5 font-sans text-[11px] text-slate-500">
											Absen 10–15 mnt sebelum / sesudah
										</p>
									{:else if item.status === 'operasi' || item.status === 'dinas_luar'}
										{item.jam_mulai}–{item.jam_selesai}
									{:else if item.jam_mulai}
										{item.jam_mulai}
									{:else}
										Acak (rentang masuk)
									{/if}
								</td>
								<td class="td text-xs text-slate-600">
									{#if item.status === 'ph'}
										{item.strong_point_nama ?? 'Strong Point'}
									{:else if item.status === 'operasi' || item.status === 'dinas_luar'}
										{#if item.titik_operasi_nama}
											<p class="font-medium text-slate-700">{item.titik_operasi_nama}</p>
										{/if}
										{#if item.latitude != null && item.longitude != null}
											<p class="font-mono">
												{item.latitude}, {item.longitude}
											</p>
										{/if}
									{:else}
										<span class="text-slate-400">—</span>
									{/if}
								</td>
								<td class="td max-w-48 text-xs text-slate-500">
									{item.catatan ?? '—'}
								</td>
								<td class="td text-right whitespace-nowrap">
									<button
										type="button"
										class="btn btn-ghost border border-slate-300 px-3 py-1.5 text-xs"
										onclick={() => bukaEdit(item)}
									>
										Edit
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
	</div>

	<div class="card p-4 text-xs leading-relaxed text-slate-600">
		<p class="font-semibold text-slate-800">Ketentuan jadwal:</p>
		<ul class="mt-2 list-disc space-y-1 pl-5">
			<li>
				<b>PH / Strong Point:</b> robot check-in 10–15 menit sebelum jam mulai PH dan check-out
				10–15 menit setelah jam selesai, di lokasi acak dalam radius titik strong point tempat
				anggota ditempatkan.
			</li>
			<li>
				<b>Operasi/Pam:</b> jam check-in, check-out, dan lokasi diisi saat menyusun jadwal;
				absensi tercatat berstatus Operasi.
			</li>
			<li>
				<b>Dinas Luar:</b> jam check-in, check-out, dan lokasi tugas luar diisi saat menyusun
				jadwal (bisa lewat peta/geocode); absensi tercatat berstatus Dinas Luar dan tidak
				dibatasi radius kantor.
			</li>
			<li>
				<b>Izin/Cuti/Sakit:</b> satu baris absensi masuk pada jam yang diisi (atau acak dalam
				rentang jam masuk kantor bila dikosongkan).
			</li>
			<li>
				Bila tanggal tidak memiliki jadwal, robot menjalankan Dinas Kantor sesuai pengaturan
				rentang jam dan radius titik dinas satker.
			</li>
		</ul>
	</div>
</div>

<Modal
	open={modalTerbuka}
	title={formId ? 'Edit Jadwal Robot' : 'Tambah Jadwal Robot'}
	lebar="max-w-2xl"
	onclose={() => {
		if (!menyimpan) modalTerbuka = false;
	}}
>
	<form class="space-y-4" onsubmit={simpan}>
		{#if errorForm}
			<div class="rounded-lg bg-rose-50 px-3 py-2 text-sm text-rose-700 ring-1 ring-rose-200">
				{errorForm}
			</div>
		{/if}

		<div>
			<label class="label" for="form-personel">Anggota Robot</label>
			<Combobox
				id="form-personel"
				value={formPersonel}
				options={opsiPersonel}
				placeholder="Pilih anggota robot"
				disabled={Boolean(formId)}
				onchange={pilihPersonelForm}
			/>
		</div>

		<div class="grid gap-3 sm:grid-cols-2">
			<div>
				<label class="label" for="form-tanggal">Tanggal</label>
				<input id="form-tanggal" type="date" class="input" bind:value={formTanggal} required />
			</div>
			<div>
				<label class="label" for="form-status">Status</label>
				<Combobox
					id="form-status"
					value={formStatus}
					options={opsiStatus}
					placeholder="Pilih status"
					onchange={pilihStatusForm}
				/>
			</div>
		</div>

		{#if formStatus === 'ph'}
			<div class="space-y-3 rounded-lg bg-sky-50/60 p-3 ring-1 ring-sky-100">
				<div>
					<label class="label" for="form-strong-point">Titik Strong Point (Penempatan Anggota)</label>
					{#if memuatDetail}
						<p class="text-sm text-slate-500">Memuat penempatan…</p>
					{:else if opsiStrongPoint.length === 0}
						<p class="rounded-lg bg-amber-50 px-3 py-2 text-xs text-amber-800 ring-1 ring-amber-200">
							Anggota ini belum ditempatkan pada titik strong point. Atur di dashboard →
							Strong Point → Penempatan Anggota.
						</p>
					{:else}
						<Combobox
							id="form-strong-point"
							value={formStrongPoint}
							options={opsiStrongPoint}
							placeholder="Pilih titik strong point"
							labelKosong="— Pilih titik —"
						/>
					{/if}
				</div>
				<div class="grid gap-3 sm:grid-cols-2">
					<div>
						<label class="label" for="form-ph-mulai">Jam Mulai PH / Strong Point</label>
						<input id="form-ph-mulai" type="time" class="input" bind:value={formJamMulai} required />
					</div>
					<div>
						<label class="label" for="form-ph-selesai">Jam Selesai PH / Strong Point</label>
						<input
							id="form-ph-selesai"
							type="time"
							class="input"
							bind:value={formJamSelesai}
							required
						/>
					</div>
				</div>
				<p class="text-xs text-slate-600">
					Check-in acak 10–15 menit sebelum jam mulai, check-out acak 10–15 menit setelah jam
					selesai. Lokasi diacak di dalam radius titik strong point.
				</p>
			</div>
		{:else if formStatus === 'operasi' || formStatus === 'dinas_luar'}
			<div class="space-y-3 rounded-lg bg-sky-50/60 p-3 ring-1 ring-sky-100">
				<div class="grid gap-3 sm:grid-cols-2">
					<div>
						<label class="label" for="form-ops-mulai">
							{formStatus === 'dinas_luar'
								? 'Jam Check-in Dinas Luar'
								: 'Jam Check-in Operasi'}
						</label>
						<input id="form-ops-mulai" type="time" class="input" bind:value={formJamMulai} required />
					</div>
					<div>
						<label class="label" for="form-ops-selesai">
							{formStatus === 'dinas_luar'
								? 'Jam Check-out Dinas Luar'
								: 'Jam Check-out Operasi'}
						</label>
						<input
							id="form-ops-selesai"
							type="time"
							class="input"
							bind:value={formJamSelesai}
							required
						/>
					</div>
				</div>
				{#if formStatus === 'operasi'}
					<div>
						<label class="label" for="form-titik-ops"
							>Titik Operasi (opsional, isi koordinat otomatis)</label
						>
						<Combobox
							id="form-titik-ops"
							value={formTitikOperasi}
							options={opsiTitikOperasi}
							placeholder="Pilih titik operasi"
							onchange={pilihTitikOperasi}
						/>
					</div>
				{/if}
				<div class="grid gap-3 sm:grid-cols-2">
					<div>
						<label class="label" for="form-lat">Latitude</label>
						<input
							id="form-lat"
							class="input"
							inputmode="decimal"
							placeholder="contoh: -8.6676734"
							bind:value={formLat}
							required
						/>
					</div>
					<div>
						<label class="label" for="form-lng">Longitude</label>
						<input
							id="form-lng"
							class="input"
							inputmode="decimal"
							placeholder="contoh: 115.2214400"
							bind:value={formLng}
							required
						/>
					</div>
				</div>
				<div class="space-y-2 border-t border-slate-200 pt-3">
					<p class="text-xs font-semibold text-slate-600">Pilih Lokasi di Peta / Cari Alamat</p>
					<PetaPicker
						latitude={latPeta}
						longitude={lngPeta}
						radius={radiusPeta}
						onchange={pilihDariPeta}
					/>
				</div>
				<p class="text-xs text-slate-600">
					{#if formStatus === 'dinas_luar'}
						Dinas Luar tidak dibatasi radius kantor; koordinat lokasi tetap dicatat dan dihitung
						jaraknya ke titik dinas terdekat. Foto memakai setting foto wajah robot.
					{:else}
						Foto memakai setting foto wajah robot. Gunakan koordinat yang berada di area titik
						operasi (mis. pilih titik operasi di atas atau klik peta).
					{/if}
				</p>
			</div>
		{:else}
			<div>
				<label class="label" for="form-izin-jam">Jam Absen (opsional)</label>
				<input id="form-izin-jam" type="time" class="input" bind:value={formJamMulai} />
				<p class="mt-1 text-xs text-slate-500">
					Kosongkan agar jam dipilih acak di dalam rentang jam masuk kantor anggota.
				</p>
			</div>
		{/if}

		<div>
			<label class="label" for="form-catatan">Catatan</label>
			<input id="form-catatan" class="input" bind:value={formCatatan} placeholder="Opsional" />
		</div>

		<div class="flex justify-end gap-2 border-t border-slate-200 pt-3">
			<button type="button" class="btn btn-ghost" onclick={() => (modalTerbuka = false)}>
				Batal
			</button>
			<button type="submit" class="btn btn-primary" disabled={menyimpan}>
				{menyimpan ? 'Menyimpan…' : 'Simpan Jadwal'}
			</button>
		</div>
	</form>
</Modal>

<Modal open={!!hapusTarget} title="Hapus Jadwal Robot" onclose={() => (hapusTarget = null)}>
	{#if hapusTarget}
		<div class="space-y-4 text-sm">
			<p class="text-slate-600">
				Hapus jadwal <strong>{labelStatus(hapusTarget.status)}</strong> untuk
				<strong>{hapusTarget.personel_nama}</strong> pada {formatTanggal(hapusTarget.tanggal)}?
			</p>
			{#if hapusTarget.status === 'ph'}
				<p class="rounded-lg bg-amber-50 px-3 py-2 text-xs text-amber-800 ring-1 ring-amber-200">
					Jika jadwal strong point ini belum memiliki absensi, jadwal tersebut juga dilepas dari
					modul Strong Point.
				</p>
			{/if}
			<div class="flex justify-end gap-2">
				<button type="button" class="btn btn-ghost" onclick={() => (hapusTarget = null)}>
					Batal
				</button>
				<button type="button" class="btn btn-danger" disabled={menghapus} onclick={hapusJadwal}>
					{menghapus ? 'Menghapus…' : 'Hapus'}
				</button>
			</div>
		</div>
	{/if}
</Modal>
