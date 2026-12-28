<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import type {
		AbsensiGrup,
		ListResponse,
		PersonelRobot,
		PersonelRobotDetail,
		StatusKehadiran,
		TitikRingkas
	} from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Combobox from '#lib/components/Combobox.svelte';
	import FotoBlob from '#lib/components/FotoBlob.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import PetaPicker from '#lib/components/PetaPicker.svelte';
	import {
		formatTanggal,
		hariIniWita,
		labelPiket,
		labelStatus,
		nadaStatus,
		tanggalBergeser
	} from '#lib/format';

	let anggota = $state<PersonelRobot[]>([]);
	let grup = $state<AbsensiGrup[]>([]);
	let total = $state(0);
	let page = $state(1);
	let perPage = $state(25);
	let memuat = $state(true);
	let error = $state<string | null>(null);
	let pesan = $state<string | null>(null);

	let filterPersonel = $state('');
	let filterStatus = $state('');
	let filterDari = $state(tanggalBergeser(hariIniWita(), -6));
	let filterSampai = $state(hariIniWita());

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

	const opsiStatusFilter = [
		{ value: '', label: 'Semua status' },
		{ value: 'dinas_kantor', label: 'Dinas Kantor' },
		{ value: 'dinas_luar', label: 'Dinas Luar' },
		{ value: 'ph', label: 'PH / Strong Point' },
		{ value: 'piket', label: 'Piket / Shift' },
		{ value: 'operasi', label: 'Operasi / Pam' },
		{ value: 'izin', label: 'Izin' },
		{ value: 'cuti', label: 'Cuti' },
		{ value: 'sakit', label: 'Sakit' },
		{ value: 'pendidikan', label: 'Pendidikan' },
		{ value: 'lepas_dinas', label: 'Lepas Dinas' }
	];

	const opsiStatusManual = [
		{ value: 'dinas_kantor', label: 'Dinas Kantor' },
		{ value: 'dinas_luar', label: 'Dinas Luar' },
		{ value: 'piket', label: 'Piket / Shift' },
		{ value: 'operasi', label: 'Operasi / Pam' },
		{ value: 'ph', label: 'PH / Strong Point' },
		{ value: 'izin', label: 'Izin' },
		{ value: 'cuti', label: 'Cuti' },
		{ value: 'sakit', label: 'Sakit' },
		{ value: 'pendidikan', label: 'Pendidikan' },
		{ value: 'lepas_dinas', label: 'Lepas Dinas' }
	];

	const opsiPiket = [
		{ value: 'delapan_jam', label: 'Piket 8 Jam' },
		{ value: 'dua_belas_jam', label: 'Piket 12 Jam' },
		{ value: 'dua_puluh_empat_jam', label: 'Piket 24 Jam' },
		{ value: 'bebas', label: 'Piket Bebas (cukup check-in)' }
	];

	let modalTerbuka = $state(false);
	let mode = $state<'tambah' | 'edit'>('tambah');
	let editGrup = $state<AbsensiGrup | null>(null);
	let menyimpan = $state(false);
	let errorForm = $state<string | null>(null);

	let formPersonel = $state('');
	let formTanggal = $state(hariIniWita());
	let formStatus = $state<StatusKehadiran>('dinas_kantor');
	let formPiket = $state('dua_puluh_empat_jam');
	let formJamMasuk = $state('07:15');
	let formJamPulang = $state('16:15');
	let formLatMasuk = $state('');
	let formLngMasuk = $state('');
	let formLatPulang = $state('');
	let formLngPulang = $state('');
	let formStrongPoint = $state('');
	let formTitikDinas = $state('');
	let formPetaTarget = $state<'masuk' | 'pulang'>('masuk');
	let formGantiFoto = $state(false);
	let formCatatan = $state('');

	let detailForm = $state<PersonelRobotDetail | null>(null);
	let memuatDetail = $state(false);

	let hapusTarget = $state<AbsensiGrup | null>(null);
	let menghapus = $state(false);

	const isPhForm = $derived(mode === 'edit' && editGrup?.status_kehadiran === 'ph');
	const opsiStatusForm = $derived.by(() => {
		if (isPhForm) return [{ value: 'ph', label: 'PH / Strong Point' }];
		if (mode === 'tambah') return opsiStatusManual;
		return opsiStatusManual.filter((item) => item.value !== 'ph');
	});
	const perluCheckout = $derived(
		['dinas_kantor', 'dinas_luar', 'piket', 'operasi', 'ph'].includes(formStatus) &&
			!(formStatus === 'piket' && formPiket === 'bebas')
	);
	const butuhLokasi = $derived(
		['dinas_kantor', 'dinas_luar', 'piket', 'operasi', 'ph'].includes(formStatus)
	);
	const opsiStrongPoint = $derived(
		(detailForm?.penempatan ?? []).map((titik) => ({
			value: titik.id,
			label: titik.nama,
			keterangan: `radius ${titik.radius_m} m`
		}))
	);
	const opsiTitikDinas = $derived(
		(detailForm?.titik_dinas ?? []).map((titik) => ({
			value: titik.id,
			label: titik.nama,
			keterangan: `${titik.jenis === 'kantor' ? 'kantor' : (titik.jenis ?? 'titik')} · radius ${titik.radius_m} m`
		}))
	);
	const strongTerpilih = $derived(
		(detailForm?.penempatan ?? []).find((titik) => titik.id === formStrongPoint) ?? null
	);
	const titikDinasTerpilih = $derived(
		(detailForm?.titik_dinas ?? []).find((titik) => titik.id === formTitikDinas) ?? null
	);
	const radiusPeta = $derived(
		strongTerpilih?.radius_m ?? titikDinasTerpilih?.radius_m ?? 20
	);
	const latPeta = $derived(
		formPetaTarget === 'masuk' ? angkaAtauNull(formLatMasuk) : angkaAtauNull(formLatPulang)
	);
	const lngPeta = $derived(
		formPetaTarget === 'masuk' ? angkaAtauNull(formLngMasuk) : angkaAtauNull(formLngPulang)
	);

	async function muatAnggota() {
		try {
			const data = await api<ListResponse<PersonelRobot>>('/robot/personel?per_page=200');
			anggota = data.data;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat anggota robot.';
		}
	}

	async function muat() {
		memuat = true;
		error = null;
		try {
			const params = new URLSearchParams({
				dari: filterDari,
				sampai: filterSampai,
				page: String(page),
				per_page: String(perPage)
			});
			if (filterPersonel) params.set('personel_id', filterPersonel);
			if (filterStatus) params.set('status', filterStatus);
			const data = await api<ListResponse<AbsensiGrup>>(`/robot/absensi?${params.toString()}`);
			grup = data.data;
			total = data.meta.total;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat daftar absensi.';
		} finally {
			memuat = false;
		}
	}

	function gantiFilter() {
		page = 1;
		void muat();
	}

	function gantiHalaman(halaman: number) {
		page = halaman;
		void muat();
	}

	function resetFormTambah() {
		formPersonel = anggota.length === 1 ? anggota[0].personel_id : '';
		formTanggal = hariIniWita();
		formStatus = 'dinas_kantor';
		formPiket = 'dua_puluh_empat_jam';
		formJamMasuk = '07:15';
		formJamPulang = '16:15';
		formLatMasuk = '';
		formLngMasuk = '';
		formLatPulang = '';
		formLngPulang = '';
		formStrongPoint = '';
		formTitikDinas = '';
		formPetaTarget = 'masuk';
		formGantiFoto = false;
		formCatatan = '';
		detailForm = null;
	}

	function bukaTambah() {
		mode = 'tambah';
		editGrup = null;
		errorForm = null;
		resetFormTambah();
		modalTerbuka = true;
		if (formPersonel) void muatDetailPersonel(formPersonel, { isiKoordinat: false });
	}

	function bukaEdit(item: AbsensiGrup) {
		mode = 'edit';
		editGrup = item;
		formPersonel = item.personel_id;
		formTanggal = item.tanggal;
		formStatus = item.status_kehadiran;
		formPiket = item.piket_jenis ?? 'dua_puluh_empat_jam';
		formJamMasuk = item.masuk?.jam ?? '';
		formJamPulang = item.pulang?.jam ?? '';
		formLatMasuk =
			item.masuk?.latitude != null ? String(item.masuk.latitude) : '';
		formLngMasuk =
			item.masuk?.longitude != null ? String(item.masuk.longitude) : '';
		formLatPulang =
			item.pulang?.latitude != null ? String(item.pulang.latitude) : '';
		formLngPulang =
			item.pulang?.longitude != null ? String(item.pulang.longitude) : '';
		formStrongPoint = item.strong_point_id ?? '';
		formTitikDinas = '';
		formPetaTarget = 'masuk';
		formGantiFoto = false;
		formCatatan = item.masuk?.catatan_verifikator ?? '';
		detailForm = null;
		errorForm = null;
		modalTerbuka = true;
		void muatDetailPersonel(item.personel_id, {
			strongPointId: item.strong_point_id ?? null,
			isiKoordinat: false
		});
	}

	function isiKoordinatTitik(titik: TitikRingkas | null) {
		if (!titik) return;
		formLatMasuk = titik.latitude.toFixed(7);
		formLngMasuk = titik.longitude.toFixed(7);
		if (perluCheckout) {
			formLatPulang = titik.latitude.toFixed(7);
			formLngPulang = titik.longitude.toFixed(7);
		}
	}

	async function muatDetailPersonel(
		pid: string,
		pilihan?: { strongPointId?: string | null; isiKoordinat?: boolean }
	) {
		if (!pid) {
			detailForm = null;
			return;
		}
		memuatDetail = true;
		try {
			const data = await api<PersonelRobotDetail>(`/robot/personel/${pid}`);
			if (formPersonel !== pid) return;
			detailForm = data;
			if (formStatus === 'ph') {
				const cocok = pilihan?.strongPointId
					? data.penempatan.find((titik) => titik.id === pilihan.strongPointId)
					: undefined;
				if (cocok) {
					formStrongPoint = cocok.id;
				} else if (data.penempatan.length === 1) {
					formStrongPoint = data.penempatan[0].id;
				} else if (!data.penempatan.some((titik) => titik.id === formStrongPoint)) {
					formStrongPoint = '';
				}
				if (pilihan?.isiKoordinat && formStrongPoint) {
					const titik = data.penempatan.find((item) => item.id === formStrongPoint) ?? null;
					isiKoordinatTitik(titik);
				}
			}
		} catch (err) {
			errorForm =
				err instanceof ApiError
					? err.message
					: 'Gagal memuat titik dinas / strong point personel.';
		} finally {
			memuatDetail = false;
		}
	}

	function pilihPersonelForm(nilai: string) {
		formPersonel = nilai;
		formStrongPoint = '';
		formTitikDinas = '';
		formLatMasuk = '';
		formLngMasuk = '';
		formLatPulang = '';
		formLngPulang = '';
		void muatDetailPersonel(nilai, { isiKoordinat: mode === 'tambah' && formStatus === 'ph' });
	}

	function pilihStrongPoint(nilai: string) {
		formStrongPoint = nilai;
		const titik = detailForm?.penempatan.find((item) => item.id === nilai) ?? null;
		isiKoordinatTitik(titik);
	}

	function pilihTitikDinas(nilai: string) {
		formTitikDinas = nilai;
		const titik = detailForm?.titik_dinas.find((item) => item.id === nilai) ?? null;
		isiKoordinatTitik(titik);
	}

	function pilihDariPeta(lat: number, lng: number) {
		const latTeks = lat.toFixed(7);
		const lngTeks = lng.toFixed(7);
		if (formPetaTarget === 'pulang') {
			formLatPulang = latTeks;
			formLngPulang = lngTeks;
		} else {
			formLatMasuk = latTeks;
			formLngMasuk = lngTeks;
		}
	}

	function ubahStatusForm(nilai: string) {
		const statusLama = formStatus;
		formStatus = nilai as StatusKehadiran;
		if (formStatus === 'piket' && !formPiket) formPiket = 'dua_puluh_empat_jam';
		if (formStatus === 'ph') {
			if (!formJamPulang) formJamPulang = '12:15';
			if (detailForm) {
				const cocok =
					detailForm.penempatan.find((titik) => titik.id === formStrongPoint) ??
					(detailForm.penempatan.length === 1 ? detailForm.penempatan[0] : null);
				if (cocok) {
					formStrongPoint = cocok.id;
					isiKoordinatTitik(cocok);
				}
			}
			return;
		}
		formStrongPoint = '';
		if (statusLama === 'ph') {
			formLatMasuk = '';
			formLngMasuk = '';
			formLatPulang = '';
			formLngPulang = '';
		}
		if (!['dinas_kantor', 'dinas_luar', 'piket', 'operasi'].includes(formStatus)) {
			formJamPulang = '';
			formLatMasuk = '';
			formLngMasuk = '';
			formLatPulang = '';
			formLngPulang = '';
			formTitikDinas = '';
		} else if (!formJamPulang) {
			formJamPulang = '16:15';
		}
	}

	function angkaAtauNull(teks: string): number | null {
		const bersih = teks.trim();
		if (!bersih) return null;
		const nilai = Number(bersih);
		return Number.isFinite(nilai) ? nilai : null;
	}

	async function simpan(event: SubmitEvent) {
		event.preventDefault();
		errorForm = null;
		if (!formPersonel) {
			errorForm = 'Pilih anggota robot.';
			return;
		}
		const piketJenis = formStatus === 'piket' ? formPiket : null;
		const latMasuk = angkaAtauNull(formLatMasuk);
		const lngMasuk = angkaAtauNull(formLngMasuk);
		const latPulang = perluCheckout ? angkaAtauNull(formLatPulang) : null;
		const lngPulang = perluCheckout ? angkaAtauNull(formLngPulang) : null;
		if ((latMasuk == null) !== (lngMasuk == null)) {
			errorForm = 'Isi latitude dan longitude masuk sekaligus (atau kosongkan keduanya).';
			return;
		}
		if ((latPulang == null) !== (lngPulang == null)) {
			errorForm = 'Isi latitude dan longitude pulang sekaligus (atau kosongkan keduanya).';
			return;
		}
		if (formStatus === 'ph') {
			if (!formStrongPoint) {
				errorForm = 'Pilih titik strong point penempatan anggota.';
				return;
			}
			if (!formJamPulang.trim()) {
				errorForm = 'Jam pulang wajib diisi untuk status PH.';
				return;
			}
		}
		const strongPointId = formStatus === 'ph' ? formStrongPoint || null : null;

		menyimpan = true;
		try {
			if (mode === 'tambah') {
				await api('/robot/absensi', {
					method: 'POST',
					body: {
						personel_id: formPersonel,
						tanggal: formTanggal,
						status_kehadiran: formStatus,
						piket_jenis: piketJenis,
						jam_masuk: formJamMasuk,
						jam_pulang: perluCheckout ? formJamPulang.trim() || null : null,
						latitude_masuk: latMasuk,
						longitude_masuk: lngMasuk,
						latitude_pulang: latPulang,
						longitude_pulang: lngPulang,
						strong_point_id: strongPointId,
						catatan_verifikator: formCatatan.trim() || null
					}
				});
				pesan = 'Absensi baru ditambahkan.';
			} else if (editGrup) {
				await api(`/robot/absensi/${editGrup.personel_id}/${editGrup.grup_id}`, {
					method: 'PATCH',
					body: {
						tanggal: formTanggal,
						status_kehadiran: formStatus,
						piket_jenis: piketJenis,
						jam_masuk: formJamMasuk,
						jam_pulang: perluCheckout ? formJamPulang.trim() || null : null,
						latitude_masuk: latMasuk,
						longitude_masuk: lngMasuk,
						latitude_pulang: latPulang,
						longitude_pulang: lngPulang,
						strong_point_id: strongPointId,
						ganti_foto: formGantiFoto,
						catatan_verifikator: formCatatan.trim() || null
					}
				});
				pesan = 'Absensi diperbarui.';
			}
			modalTerbuka = false;
			await muat();
		} catch (err) {
			errorForm = err instanceof ApiError ? err.message : 'Gagal menyimpan absensi.';
		} finally {
			menyimpan = false;
		}
	}

	async function hapusAbsensi() {
		if (!hapusTarget) return;
		menghapus = true;
		try {
			await api(`/robot/absensi/${hapusTarget.personel_id}/${hapusTarget.grup_id}`, {
				method: 'DELETE'
			});
			pesan = 'Absensi dihapus.';
			hapusTarget = null;
			await muat();
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal menghapus absensi.';
		} finally {
			menghapus = false;
		}
	}

	onMount(async () => {
		await muatAnggota();
		await muat();
	});
</script>

<svelte:head>
	<title>Kelola Absensi — Robot Absensi</title>
</svelte:head>

<div class="space-y-4">
	<div class="flex flex-wrap items-end justify-between gap-3">
		<div>
			<h2 class="text-lg font-semibold text-slate-800">Kelola Absensi Anggota Robot</h2>
			<p class="text-sm text-slate-500">
				Tambah, edit, atau hapus absensi untuk personel yang sudah masuk daftar Anggota Robot.
				Foto otomatis diambil dari foto wajah referensi robot dan dipotong pas wajah.
			</p>
		</div>
		<button type="button" class="btn btn-primary" onclick={bukaTambah} disabled={anggota.length === 0}>
			<Icon name="plus" size={16} />
			Tambah Absen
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
	{#if pesan}
		<div
			class="flex items-start gap-2 rounded-lg bg-emerald-50 px-4 py-3 text-sm text-emerald-700 ring-1 ring-emerald-200"
		>
			<Icon name="check" size={16} class="mt-0.5 shrink-0" />
			<span>{pesan}</span>
		</div>
	{/if}

	<div class="card overflow-hidden">
		<div class="flex flex-wrap items-end gap-3 border-b border-slate-100 p-3">
			<div>
				<label class="label" for="filter-dari">Dari</label>
				<input id="filter-dari" type="date" class="input w-auto" bind:value={filterDari} />
			</div>
			<div>
				<label class="label" for="filter-sampai">Sampai</label>
				<input id="filter-sampai" type="date" class="input w-auto" bind:value={filterSampai} />
			</div>
			<div class="min-w-52">
				<label class="label" for="filter-personel">Personel</label>
				<Combobox
					id="filter-personel"
					value={filterPersonel}
					options={opsiPersonelFilter}
					placeholder="Semua anggota robot"
					onchange={(nilai) => {
						filterPersonel = nilai;
						gantiFilter();
					}}
				/>
			</div>
			<div class="min-w-44">
				<label class="label" for="filter-status">Status</label>
				<Combobox
					id="filter-status"
					value={filterStatus}
					options={opsiStatusFilter}
					placeholder="Semua status"
					onchange={(nilai) => {
						filterStatus = nilai;
						gantiFilter();
					}}
				/>
			</div>
			<button type="button" class="btn btn-primary" onclick={gantiFilter}>
				<Icon name="search" size={15} />
				Terapkan
			</button>
		</div>

		{#if memuat}
			<div class="p-8 text-center text-sm text-slate-500">Memuat…</div>
		{:else if grup.length === 0}
			<div class="p-8 text-center text-sm text-slate-500">
				Tidak ada absensi pada rentang tanggal ini untuk anggota robot.
			</div>
		{:else}
			<div class="overflow-x-auto">
				<table class="w-full">
					<thead class="bg-slate-50">
						<tr>
							<th class="th">Tanggal</th>
							<th class="th">Personel</th>
							<th class="th">Status</th>
							<th class="th">Jam Masuk</th>
							<th class="th">Jam Pulang</th>
							<th class="th">Lokasi</th>
							<th class="th">Foto</th>
							<th class="th text-right">Aksi</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-slate-100">
						{#each grup as item (item.grup_id + item.personel_id)}
							<tr>
								<td class="td whitespace-nowrap font-medium text-slate-800">
									{formatTanggal(item.tanggal)}
								</td>
								<td class="td">
									<p class="font-medium text-slate-800">{item.personel_nama}</p>
									<p class="text-xs text-slate-500">
										{item.personel_nrp ?? '-'} · {item.personel_pangkat}
									</p>
									<p class="text-[11px] text-slate-400">{item.satker_nama}</p>
								</td>
								<td class="td">
									<div class="flex flex-wrap gap-1.5">
										<Badge tone={nadaStatus(item.status_kehadiran)}>
										{labelStatus(item.status_kehadiran)}
										</Badge>
										{#if item.piket_jenis}
										<Badge tone="slate">{labelPiket(item.piket_jenis)}</Badge>
										{/if}
										</div>
										{#if item.strong_point_nama}
										<p class="mt-1 text-[11px] text-slate-500">{item.strong_point_nama}</p>
										{/if}
										</td>
								<td class="td whitespace-nowrap font-mono text-xs text-slate-700">
									{item.masuk?.jam ?? '—'}
								</td>
								<td class="td whitespace-nowrap font-mono text-xs text-slate-700">
									{item.pulang?.jam ?? '—'}
								</td>
								<td class="td text-xs text-slate-600">
									{#if item.masuk?.latitude != null && item.masuk?.longitude != null}
										<p class="font-mono">
											{item.masuk.latitude}, {item.masuk.longitude}
										</p>
										{#if item.masuk.jarak_m != null}
											<p class="text-[11px] text-slate-500">
												{item.masuk.jarak_m.toFixed(0)} m ·
												{item.masuk.dalam_radius ? 'dalam radius' : 'luar radius'}
											</p>
										{/if}
									{:else if item.pulang?.latitude != null && item.pulang?.longitude != null}
										<p class="font-mono">
											{item.pulang.latitude}, {item.pulang.longitude}
										</p>
									{:else}
										<span class="text-slate-400">—</span>
									{/if}
								</td>
								<td class="td">
									<div class="flex items-center gap-1.5">
										{#if item.masuk?.foto_url}
											<FotoBlob
												src={item.masuk.foto_url}
												alt="Foto masuk"
												class="size-10 rounded-md object-cover ring-1 ring-slate-200"
											/>
										{/if}
										{#if item.pulang?.foto_url}
											<FotoBlob
												src={item.pulang.foto_url}
												alt="Foto pulang"
												class="size-10 rounded-md object-cover ring-1 ring-slate-200"
											/>
										{/if}
									</div>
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

		<Pagination {page} bind:perPage {total} onchange={gantiHalaman} label="kelompok absensi" />
	</div>
</div>

<Modal
	open={modalTerbuka}
	title={mode === 'tambah' ? 'Tambah Absensi' : 'Edit Absensi'}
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

		{#if isPhForm}
			<div class="rounded-lg bg-sky-50 px-3 py-2 text-xs text-sky-800 ring-1 ring-sky-200">
				Absensi PH tersinkron dengan modul Strong Point. Tanggal dan status dikunci; Anda dapat
				mengubah titik strong point, jam, lokasi, foto acak, dan catatan.
			</div>
		{/if}

		<div class="grid gap-3 sm:grid-cols-2">
			<div>
				<label class="label" for="abs-personel">Anggota Robot</label>
				{#if mode === 'tambah'}
					<Combobox
						id="abs-personel"
						value={formPersonel}
						options={opsiPersonel}
						placeholder="Pilih anggota robot"
						onchange={pilihPersonelForm}
					/>
				{:else}
					<input
						id="abs-personel"
						class="input bg-slate-50"
						value={editGrup?.personel_nama ?? ''}
						disabled
					/>
				{/if}
			</div>
			<div>
				<label class="label" for="abs-tanggal">Tanggal</label>
				<input
					id="abs-tanggal"
					type="date"
					class="input"
					bind:value={formTanggal}
					disabled={isPhForm}
					required
				/>
			</div>
			<div>
				<label class="label" for="abs-status">Status Kehadiran</label>
				<Combobox
					id="abs-status"
					value={formStatus}
					options={opsiStatusForm}
					placeholder="Pilih status"
					disabled={isPhForm || (mode === 'edit' && formStatus === 'ph')}
					onchange={ubahStatusForm}
				/>
			</div>
			{#if formStatus === 'piket'}
				<div>
					<label class="label" for="abs-piket">Jenis Piket</label>
					<Combobox
						id="abs-piket"
						value={formPiket}
						options={opsiPiket}
						placeholder="Pilih jenis piket"
						onchange={(nilai) => (formPiket = nilai)}
					/>
				</div>
			{/if}
		</div>

		<div class="grid gap-3 sm:grid-cols-2">
			<div>
				<label class="label" for="abs-jam-masuk">Jam Masuk / Check-in</label>
				<input id="abs-jam-masuk" type="time" class="input" bind:value={formJamMasuk} required />
			</div>
			{#if perluCheckout}
				<div>
					<label class="label" for="abs-jam-pulang">
						Jam Pulang / Check-out
						{mode === 'tambah' && formStatus !== 'ph' ? '(opsional)' : ''}
					</label>
					<input
						id="abs-jam-pulang"
						type="time"
						class="input"
						bind:value={formJamPulang}
						required={formStatus === 'ph'}
					/>
				</div>
			{/if}
		</div>

		{#if butuhLokasi}
			<div class="space-y-3 rounded-lg bg-slate-50 p-3">
				<p class="text-xs text-slate-600">
					{#if formStatus === 'ph'}
						Pilih titik strong point penempatan anggota; koordinat terisi otomatis dan dapat
						diubah lewat peta. Bila dikosongkan, lokasi diacak di dalam radius titik strong point.
					{:else if formStatus === 'operasi'}
						Isi latitude/longitude lewat peta atau pencarian alamat (Operasi/Pam wajib memiliki
						koordinat).
					{:else}
						Pilih titik dinas personel untuk mengisi koordinat otomatis, atau kosongkan agar
						sistem mengacak lokasi di sekitar titik dinas kantor satker. Koordinat juga dapat
						dipilih langsung dari peta atau pencarian alamat.
					{/if}
				</p>
				{#if formStatus === 'dinas_kantor'}
					<div>
						<label class="label" for="abs-titik-dinas">Titik Dinas Personel</label>
						{#if memuatDetail}
							<p class="text-sm text-slate-500">Memuat titik dinas…</p>
						{:else if opsiTitikDinas.length === 0}
							<p
								class="rounded-lg bg-amber-50 px-3 py-2 text-xs text-amber-800 ring-1 ring-amber-200"
							>
								Satker personel belum memiliki titik dinas aktif. Isi koordinat manual atau
								biarkan kosong untuk acak di sekitar titik dinas.
							</p>
						{:else}
							<Combobox
								id="abs-titik-dinas"
								value={formTitikDinas}
								options={opsiTitikDinas}
								placeholder="Pilih titik dinas personel"
								labelKosong="— Isi manual / acak di sekitar titik —"
								onchange={pilihTitikDinas}
							/>
						{/if}
					</div>
				{/if}
				{#if formStatus === 'ph'}
					<div>
						<label class="label" for="abs-strong-point">Titik Strong Point (Penempatan Anggota)</label>
						{#if memuatDetail}
							<p class="text-sm text-slate-500">Memuat penempatan…</p>
						{:else if opsiStrongPoint.length === 0}
							<p
								class="rounded-lg bg-amber-50 px-3 py-2 text-xs text-amber-800 ring-1 ring-amber-200"
							>
								Anggota ini belum ditempatkan pada titik strong point. Atur di dashboard →
								Strong Point → Penempatan Anggota.
							</p>
						{:else}
							<Combobox
								id="abs-strong-point"
								value={formStrongPoint}
								options={opsiStrongPoint}
								placeholder="Pilih titik strong point"
								onchange={pilihStrongPoint}
							/>
						{/if}
					</div>
				{/if}
				<div class="grid gap-3 sm:grid-cols-2">
					<div>
						<label class="label" for="abs-lat-masuk">Latitude Masuk</label>
						<input
							id="abs-lat-masuk"
							class="input"
							inputmode="decimal"
							placeholder="kosong = acak / tetap"
							bind:value={formLatMasuk}
							required={formStatus === 'operasi'}
						/>
					</div>
					<div>
						<label class="label" for="abs-lng-masuk">Longitude Masuk</label>
						<input
							id="abs-lng-masuk"
							class="input"
							inputmode="decimal"
							placeholder="kosong = acak / tetap"
							bind:value={formLngMasuk}
							required={formStatus === 'operasi'}
						/>
					</div>
				</div>
				{#if perluCheckout}
					<div class="grid gap-3 sm:grid-cols-2">
						<div>
							<label class="label" for="abs-lat-pulang">Latitude Pulang</label>
							<input
								id="abs-lat-pulang"
								class="input"
								inputmode="decimal"
								placeholder="kosong = acak / tetap"
								bind:value={formLatPulang}
							/>
						</div>
						<div>
							<label class="label" for="abs-lng-pulang">Longitude Pulang</label>
							<input
								id="abs-lng-pulang"
								class="input"
								inputmode="decimal"
								placeholder="kosong = acak / tetap"
								bind:value={formLngPulang}
							/>
						</div>
					</div>
				{/if}
				<div class="space-y-2 border-t border-slate-200 pt-3">
					{#if perluCheckout}
						<div class="flex flex-wrap items-center gap-2 text-xs">
							<span class="font-semibold text-slate-600">Titik peta untuk:</span>
							<button
								type="button"
								class="rounded-full px-3 py-1 font-medium transition {formPetaTarget === 'masuk'
									? 'bg-indigo-600 text-white'
									: 'bg-white text-slate-600 ring-1 ring-slate-200 hover:bg-indigo-50'}"
								onclick={() => (formPetaTarget = 'masuk')}
							>
								Lokasi Masuk
							</button>
							<button
								type="button"
								class="rounded-full px-3 py-1 font-medium transition {formPetaTarget === 'pulang'
									? 'bg-indigo-600 text-white'
									: 'bg-white text-slate-600 ring-1 ring-slate-200 hover:bg-indigo-50'}"
								onclick={() => (formPetaTarget = 'pulang')}
							>
								Lokasi Pulang
							</button>
						</div>
					{/if}
					<PetaPicker
						latitude={latPeta}
						longitude={lngPeta}
						radius={radiusPeta}
						onchange={pilihDariPeta}
					/>
				</div>
			</div>
		{/if}

		{#if mode === 'edit'}
			<label class="flex items-center gap-2 text-sm text-slate-700">
				<input type="checkbox" class="size-4" bind:checked={formGantiFoto} />
				Ganti foto dengan hasil acak baru dari foto referensi robot
			</label>
		{/if}

		<div>
			<label class="label" for="abs-catatan">Catatan</label>
			<input
				id="abs-catatan"
				class="input"
				placeholder="Opsional (catatan verifikator)"
				bind:value={formCatatan}
			/>
		</div>

		<div class="flex justify-end gap-2 border-t border-slate-200 pt-3">
			<button type="button" class="btn btn-ghost" onclick={() => (modalTerbuka = false)}>
				Batal
			</button>
			<button type="submit" class="btn btn-primary" disabled={menyimpan}>
				{menyimpan ? 'Menyimpan…' : mode === 'tambah' ? 'Tambah Absensi' : 'Simpan Perubahan'}
			</button>
		</div>
	</form>
</Modal>

<Modal open={!!hapusTarget} title="Hapus Absensi" onclose={() => (hapusTarget = null)}>
	{#if hapusTarget}
		<div class="space-y-4 text-sm">
			<p class="text-slate-600">
				Hapus absensi <strong>{hapusTarget.personel_nama}</strong> tanggal
				<strong>{formatTanggal(hapusTarget.tanggal)}</strong>
				({labelStatus(hapusTarget.status_kehadiran)})?
			</p>
			<p class="rounded-lg bg-rose-50 px-3 py-2 text-xs text-rose-700 ring-1 ring-rose-200">
				Seluruh baris pada kelompok absensi ini (check-in dan check-out) akan dihapus. Untuk PH,
				data absensi strong point terkait juga dihapus.
			</p>
			<div class="flex justify-end gap-2">
				<button type="button" class="btn btn-ghost" onclick={() => (hapusTarget = null)}>
					Batal
				</button>
				<button type="button" class="btn btn-danger" disabled={menghapus} onclick={hapusAbsensi}>
					{menghapus ? 'Menghapus…' : 'Hapus Absensi'}
				</button>
			</div>
		</div>
	{/if}
</Modal>
