<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import type {
		JenisMutasi,
		ListResponse,
		MutasiDetail,
		MutasiKeluarRow,
		MutasiList,
		Personel,
		Satker,
		SatkerLevel,
		StatusMutasi
	} from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Combobox from '#lib/components/Combobox.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import Pagination from '#lib/components/Pagination.svelte';

	type Tab = 'riwayat' | 'keluar';
	type Tone = 'green' | 'amber' | 'red' | 'blue' | 'slate' | 'gold';

	type FormBaris = {
		personel_id: string;
		nama: string;
		nrp: string;
		pangkat: string;
		satker_id: string;
		satker_nama: string;
		unit: string | null;
		jabatan: string;
		jenis: JenisMutasi;
		satker_tujuan_id: string;
		instansi_tujuan: string;
		unit_tujuan: string;
		jabatan_tujuan: string;
		atasan_tujuan_id: string;
	};

	type OpsiAtasan = { value: string; label: string; keterangan?: string };

	const LABEL_STATUS: Record<StatusMutasi, string> = {
		terjadwal: 'Terjadwal',
		diterapkan: 'Diterapkan',
		dibatalkan: 'Dibatalkan',
		gagal: 'Gagal'
	};

	const TONE_STATUS: Record<StatusMutasi, Tone> = {
		terjadwal: 'amber',
		diterapkan: 'green',
		dibatalkan: 'slate',
		gagal: 'red'
	};

	const LABEL_JENIS: Record<JenisMutasi, string> = {
		dalam_polda: 'Dalam Polda',
		keluar_polda: 'Keluar Polda'
	};

	const LABEL_LEVEL: Record<SatkerLevel, string> = {
		polda: 'Polda',
		polres: 'Polres',
		satker: 'Satker'
	};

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

	let tab = $state<Tab>('riwayat');
	let riwayat = $state<MutasiList[]>([]);
	let meta = $state({ page: 1, per_page: 25, total: 0 });
	let keluar = $state<MutasiKeluarRow[]>([]);
	let keluarMeta = $state({ page: 1, per_page: 25, total: 0 });
	let cariKeluar = $state('');
	let satkerList = $state<Satker[]>([]);

	let memuat = $state(true);
	let memuatKeluar = $state(true);
	let error = $state<string | null>(null);
	let info = $state<string | null>(null);

	let formTerbuka = $state(false);
	let menyimpan = $state(false);
	let errorForm = $state<string | null>(null);
	let formHeader = $state({
		tanggal_mutasi: hariIniWita(),
		nomor_sk: '',
		tanggal_sk: '',
		keterangan: ''
	});
	let bulk = $state({
		jenis: 'dalam_polda' as JenisMutasi,
		satker_tujuan_id: '',
		instansi_tujuan: '',
		unit_tujuan: '',
		jabatan_tujuan: ''
	});
	let formBaris = $state<FormBaris[]>([]);
	let cariPersonel = $state('');
	let hasilCari = $state<Personel[]>([]);
	let mencari = $state(false);

	let atasanCache = $state<Record<string, OpsiAtasan[]>>({});
	const atasanMemuat = new Set<string>();

	let detailTerbuka = $state(false);
	let memuatDetail = $state(false);
	let detail = $state<MutasiDetail | null>(null);

	const langsung = $derived(formHeader.tanggal_mutasi === hariIniWita());

	const opsiSatker = $derived(
		satkerList
			.filter((s) => s.is_active)
			.map((s) => ({
				value: s.id,
				label: s.nama,
				keterangan: LABEL_LEVEL[s.level],
				grup: LABEL_LEVEL[s.level]
			}))
	);

	function hariIniWita(): string {
		return new Intl.DateTimeFormat('en-CA', { timeZone: 'Asia/Makassar' }).format(new Date());
	}

	function pesan(err: unknown): string {
		if (err instanceof ApiError) return err.message;
		if (err instanceof Error) return err.message;
		return 'Terjadi kesalahan';
	}

	function formatTanggal(tanggal: string | null): string {
		if (!tanggal) return '—';
		const bagian = tanggal.split('-');
		if (bagian.length !== 3) return tanggal;
		const [tahun, bulan, hari] = bagian;
		return `${Number(hari)} ${NAMA_BULAN[Number(bulan) - 1] ?? bulan} ${tahun}`;
	}

	function formatWaktu(iso: string | null): string {
		if (!iso) return '—';
		const tanggal = new Date(iso);
		if (Number.isNaN(tanggal.getTime())) return iso;
		return tanggal.toLocaleString('id-ID', {
			timeZone: 'Asia/Makassar',
			day: 'numeric',
			month: 'short',
			year: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	async function muatSatker() {
		try {
			satkerList = await api<Satker[]>('/satker');
		} catch (err) {
			error = pesan(err);
		}
	}

	async function muatMutasi(page = meta.page) {
		memuat = true;
		try {
			const res = await api<ListResponse<MutasiList>>(
				`/mutasi?page=${page}&per_page=${meta.per_page}`
			);
			riwayat = res.data;
			meta = res.meta;
		} catch (err) {
			error = pesan(err);
		} finally {
			memuat = false;
		}
	}

	async function muatKeluar(page = keluarMeta.page) {
		memuatKeluar = true;
		try {
			const q = cariKeluar.trim();
			const kueri = new URLSearchParams({
				page: String(page),
				per_page: String(keluarMeta.per_page)
			});
			if (q) kueri.set('q', q);
			const res = await api<ListResponse<MutasiKeluarRow>>(`/mutasi/keluar?${kueri}`);
			keluar = res.data;
			keluarMeta = res.meta;
		} catch (err) {
			error = pesan(err);
		} finally {
			memuatKeluar = false;
		}
	}

	onMount(() => {
		void muatSatker();
		void muatMutasi(1);
		void muatKeluar(1);
	});

	async function bukaDetail(row: MutasiList) {
		error = null;
		detail = null;
		detailTerbuka = true;
		memuatDetail = true;
		try {
			detail = await api<MutasiDetail>(`/mutasi/${row.id}`);
		} catch (err) {
			detailTerbuka = false;
			error = pesan(err);
		} finally {
			memuatDetail = false;
		}
	}

	async function batalkan(row: MutasiList) {
		if (!confirm(`Batalkan mutasi bertanggal ${formatTanggal(row.tanggal_mutasi)}?`)) return;
		error = null;
		info = null;
		try {
			await api(`/mutasi/${row.id}/batalkan`, { method: 'POST' });
			info = 'Mutasi dibatalkan.';
			await muatMutasi(meta.page);
		} catch (err) {
			error = pesan(err);
		}
	}

	function bukaForm() {
		formHeader = {
			tanggal_mutasi: hariIniWita(),
			nomor_sk: '',
			tanggal_sk: '',
			keterangan: ''
		};
		bulk = {
			jenis: 'dalam_polda',
			satker_tujuan_id: '',
			instansi_tujuan: '',
			unit_tujuan: '',
			jabatan_tujuan: ''
		};
		formBaris = [];
		cariPersonel = '';
		hasilCari = [];
		errorForm = null;
		error = null;
		info = null;
		formTerbuka = true;
		void cari();
	}

	function tutupForm() {
		formTerbuka = false;
		errorForm = null;
	}

	async function cari() {
		mencari = true;
		errorForm = null;
		try {
			const q = cariPersonel.trim();
			const kueri = new URLSearchParams({ per_page: '50' });
			if (q) kueri.set('q', q);
			const res = await api<ListResponse<Personel>>(`/personel?${kueri}`);
			hasilCari = res.data;
		} catch (err) {
			errorForm = pesan(err);
		} finally {
			mencari = false;
		}
	}

	function tambahPersonel(p: Personel) {
		if (formBaris.some((r) => r.personel_id === p.id)) return;
		const dalam = bulk.jenis === 'dalam_polda';
		const target = dalam ? bulk.satker_tujuan_id : '';
		formBaris = [
			...formBaris,
			{
				personel_id: p.id,
				nama: p.nama,
				nrp: p.nrp,
				pangkat: p.pangkat,
				satker_id: p.satker_id,
				satker_nama: p.satker_nama,
				unit: p.unit,
				jabatan: p.jabatan,
				jenis: bulk.jenis,
				satker_tujuan_id: target && target !== p.satker_id ? target : '',
				instansi_tujuan: dalam ? '' : bulk.instansi_tujuan,
				unit_tujuan: dalam ? bulk.unit_tujuan : '',
				jabatan_tujuan: dalam ? bulk.jabatan_tujuan : '',
				atasan_tujuan_id: ''
			}
		];
		if (dalam && target && target !== p.satker_id) void muatAtasan(target);
	}

	function hapusBaris(personelId: string) {
		formBaris = formBaris.filter((r) => r.personel_id !== personelId);
	}

	function resetTujuanBaris(row: FormBaris) {
		row.satker_tujuan_id = '';
		row.instansi_tujuan = '';
		row.unit_tujuan = '';
		row.jabatan_tujuan = '';
		row.atasan_tujuan_id = '';
	}

	function opsiSatkerUntuk(row: FormBaris) {
		return opsiSatker.filter((o) => o.value !== row.satker_id);
	}

	function opsiAtasan(satkerId: string): OpsiAtasan[] {
		return atasanCache[satkerId] ?? [];
	}

	function bolehJadiAtasan(p: Personel): boolean {
		return p.roles.some(
			(r) => r.role === 'atasan' || r.role.startsWith('pimpinan')
		);
	}

	async function muatAtasan(satkerId: string) {
		if (!satkerId || satkerId in atasanCache || atasanMemuat.has(satkerId)) return;
		atasanMemuat.add(satkerId);
		try {
			const res = await api<ListResponse<Personel>>(
				`/personel?satker_id=${satkerId}&tepat_satker=true&per_page=200`
			);
			atasanCache = {
				...atasanCache,
				[satkerId]: res.data.filter(bolehJadiAtasan).map((p) => ({
					value: p.id,
					label: p.nama,
					keterangan: p.pangkat
				}))
			};
		} catch {
			atasanCache = { ...atasanCache, [satkerId]: [] };
		} finally {
			atasanMemuat.delete(satkerId);
		}
	}

	async function terapkanBulk() {
		for (const row of formBaris) {
			row.jenis = bulk.jenis;
			if (bulk.jenis === 'dalam_polda') {
				row.satker_tujuan_id =
					bulk.satker_tujuan_id && bulk.satker_tujuan_id !== row.satker_id
						? bulk.satker_tujuan_id
						: '';
				row.instansi_tujuan = '';
				row.unit_tujuan = bulk.unit_tujuan;
				row.jabatan_tujuan = bulk.jabatan_tujuan;
				row.atasan_tujuan_id = '';
			} else {
				row.satker_tujuan_id = '';
				row.instansi_tujuan = bulk.instansi_tujuan;
				row.unit_tujuan = '';
				row.jabatan_tujuan = '';
				row.atasan_tujuan_id = '';
			}
		}
		if (bulk.jenis === 'dalam_polda') {
			const unik = new Set(
				formBaris.map((r) => r.satker_tujuan_id).filter((id) => Boolean(id))
			);
			await Promise.all([...unik].map((id) => muatAtasan(id)));
		}
	}

	async function simpan() {
		errorForm = null;
		info = null;
		try {
			if (!formHeader.tanggal_mutasi) throw new Error('Tanggal mutasi wajib diisi.');
			if (formBaris.length === 0) throw new Error('Pilih minimal satu personel.');
			for (const row of formBaris) {
				if (row.jenis === 'dalam_polda' && !row.satker_tujuan_id) {
					throw new Error(`Satker tujuan untuk ${row.nama} belum dipilih.`);
				}
				if (row.jenis === 'keluar_polda' && !row.instansi_tujuan.trim()) {
					throw new Error(`Instansi tujuan untuk ${row.nama} belum diisi.`);
				}
			}
			const body = {
				nomor_sk: formHeader.nomor_sk.trim() || null,
				tanggal_sk: formHeader.tanggal_sk || null,
				tanggal_mutasi: formHeader.tanggal_mutasi,
				keterangan: formHeader.keterangan.trim() || null,
				personel: formBaris.map((row) => ({
					personel_id: row.personel_id,
					jenis: row.jenis,
					satker_tujuan_id:
						row.jenis === 'dalam_polda' ? row.satker_tujuan_id : null,
					instansi_tujuan:
						row.jenis === 'keluar_polda' ? row.instansi_tujuan.trim() : null,
					unit_tujuan:
						row.jenis === 'dalam_polda' ? row.unit_tujuan.trim() || null : null,
					jabatan_tujuan:
						row.jenis === 'dalam_polda' ? row.jabatan_tujuan.trim() || null : null,
					atasan_tujuan_id:
						row.jenis === 'dalam_polda' && row.atasan_tujuan_id
							? row.atasan_tujuan_id
							: null
				}))
			};
			menyimpan = true;
			const hasil = await api<MutasiDetail>('/mutasi', { method: 'POST', body });
			formTerbuka = false;
			info =
				hasil.status === 'diterapkan'
					? `Mutasi untuk ${hasil.personel.length} personel langsung diterapkan.`
					: `Mutasi dijadwalkan dan akan diterapkan otomatis pada ${formatTanggal(hasil.tanggal_mutasi)}.`;
			await Promise.all([muatMutasi(1), muatKeluar(1)]);
		} catch (err) {
			errorForm = pesan(err);
		} finally {
			menyimpan = false;
		}
	}
</script>

<svelte:head><title>Mutasi Personel — Penilaian Kinerja</title></svelte:head>

<div class="space-y-4">
	<div class="flex flex-wrap items-end justify-between gap-3">
		<div>
			<h1 class="text-xl font-semibold text-slate-800">Mutasi Personel</h1>
			<p class="mt-1 text-sm text-slate-500">
				Mutasi dalam Polda memindahkan satker personel; mutasi keluar Polda menonaktifkan
				personel dan mengarsipkannya di tab Mutasi Keluar.
			</p>
		</div>
		<button class="btn btn-primary" onclick={bukaForm}>
			<Icon name="refresh" size={16} /> Buat Mutasi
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

	<div class="flex gap-1 border-b border-slate-200">
		<button
			type="button"
			class="border-b-2 px-4 py-2 text-sm font-medium transition {tab === 'riwayat'
				? 'border-navy-600 text-navy-700'
				: 'border-transparent text-slate-500 hover:text-slate-700'}"
			onclick={() => (tab = 'riwayat')}
		>
			Riwayat Mutasi
		</button>
		<button
			type="button"
			class="border-b-2 px-4 py-2 text-sm font-medium transition {tab === 'keluar'
				? 'border-navy-600 text-navy-700'
				: 'border-transparent text-slate-500 hover:text-slate-700'}"
			onclick={() => (tab = 'keluar')}
		>
			Mutasi Keluar
		</button>
	</div>

	{#if tab === 'riwayat'}
		<div class="card overflow-hidden">
			<div class="overflow-x-auto">
				<table class="w-full">
					<thead class="bg-slate-50">
						<tr>
							<th class="th">Tanggal Mutasi</th>
							<th class="th">Nomor SK</th>
							<th class="th">Personel</th>
							<th class="th">Tujuan</th>
							<th class="th">Status</th>
							<th class="th text-right">Aksi</th>
						</tr>
					</thead>
					<tbody>
						{#each riwayat as row (row.id)}
							<tr>
								<td class="td">
									<p class="font-mono text-xs text-slate-700">
										{formatTanggal(row.tanggal_mutasi)}
									</p>
									<p class="text-[11px] text-slate-500">
										Dibuat {formatWaktu(row.dibuat_at)}{row.dibuat_oleh_nama
											? ` oleh ${row.dibuat_oleh_nama}`
											: ''}
									</p>
								</td>
								<td class="td text-xs">
									{#if row.nomor_sk}
										<p class="font-medium text-slate-700">{row.nomor_sk}</p>
									{:else}
										<p class="text-slate-400">—</p>
									{/if}
									{#if row.tanggal_sk}
										<p class="text-[11px] text-slate-500">
											{formatTanggal(row.tanggal_sk)}
										</p>
									{/if}
								</td>
								<td class="td text-xs">
									<p class="font-medium text-slate-700">
										{row.jumlah_personel} personel
									</p>
									<p class="text-[11px] text-slate-500">
										{row.jumlah_dalam_polda} dalam Polda · {row.jumlah_keluar_polda} keluar Polda
									</p>
								</td>
								<td class="td max-w-xs text-xs text-slate-600">
									{row.ringkasan_tujuan || '—'}
								</td>
								<td class="td">
									<Badge tone={TONE_STATUS[row.status]}>{LABEL_STATUS[row.status]}</Badge>
									{#if row.alasan_gagal}
										<p class="mt-1 max-w-xs text-[11px] text-rose-600">
											{row.alasan_gagal}
										</p>
									{/if}
								</td>
								<td class="td text-right">
									<div class="flex justify-end gap-1">
										<button
											class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
											onclick={() => void bukaDetail(row)}
										>
											Detail
										</button>
										{#if row.status === 'terjadwal'}
											<button
												class="btn btn-ghost px-2 py-1 text-xs text-rose-600"
												onclick={() => void batalkan(row)}
											>
												Batalkan
											</button>
										{/if}
									</div>
								</td>
							</tr>
						{:else}
							<tr>
								<td class="td text-center text-slate-500" colspan="6">
									{memuat ? 'Memuat…' : 'Belum ada riwayat mutasi.'}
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
				label="mutasi"
				onchange={(p) => void muatMutasi(p)}
			/>
		</div>
	{:else}
		<div class="card flex flex-wrap items-end gap-3 p-4">
			<div class="min-w-56 flex-1">
				<label class="label" for="cari-keluar">Cari Personel / Instansi</label>
				<input
					id="cari-keluar"
					class="input"
					placeholder="Nama, NRP, atau instansi tujuan"
					bind:value={cariKeluar}
					onkeydown={(e) => {
						if (e.key === 'Enter') void muatKeluar(1);
					}}
				/>
			</div>
			<button class="btn btn-ghost" onclick={() => void muatKeluar(1)}>
				<Icon name="search" size={16} /> Cari
			</button>
		</div>

		<div class="card overflow-hidden">
			<div class="overflow-x-auto">
				<table class="w-full">
					<thead class="bg-slate-50">
						<tr>
							<th class="th">Tanggal Mutasi</th>
							<th class="th">Personel</th>
							<th class="th">Satker Asal</th>
							<th class="th">Instansi Tujuan</th>
							<th class="th">Nomor SK</th>
							<th class="th">Keterangan</th>
						</tr>
					</thead>
					<tbody>
						{#each keluar as row (row.id)}
							<tr>
								<td class="td font-mono text-xs text-slate-700">
									{formatTanggal(row.tanggal_mutasi)}
								</td>
								<td class="td">
									<p class="text-sm font-medium text-slate-800">{row.nama}</p>
									<p class="text-xs text-slate-500">{row.nrp} · {row.pangkat}</p>
								</td>
								<td class="td text-xs text-slate-600">{row.satker_asal_nama ?? '—'}</td>
								<td class="td text-xs text-slate-700">{row.instansi_tujuan ?? '—'}</td>
								<td class="td text-xs">
									{#if row.nomor_sk}
										<p class="font-medium text-slate-700">{row.nomor_sk}</p>
									{:else}
										<span class="text-slate-400">—</span>
									{/if}
									{#if row.tanggal_sk}
										<p class="text-[11px] text-slate-500">
											{formatTanggal(row.tanggal_sk)}
										</p>
									{/if}
								</td>
								<td class="td max-w-xs text-xs text-slate-600">
									{row.keterangan ?? '—'}
								</td>
							</tr>
						{:else}
							<tr>
								<td class="td text-center text-slate-500" colspan="6">
									{memuatKeluar ? 'Memuat…' : 'Belum ada data mutasi keluar.'}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pagination
				page={keluarMeta.page}
				bind:perPage={keluarMeta.per_page}
				total={keluarMeta.total}
				label="personel"
				onchange={(p) => void muatKeluar(p)}
			/>
		</div>
	{/if}
</div>

{#snippet aksiFormMutasi()}
	<div class="flex flex-wrap items-center justify-end gap-2">
		<button type="button" class="btn btn-ghost" onclick={tutupForm}>Batal</button>
		<button
			type="button"
			class="btn btn-primary"
			disabled={menyimpan}
			onclick={() => void simpan()}
		>
			<Icon name="check" size={16} />
			{menyimpan ? 'Menyimpan…' : langsung ? 'Simpan & Terapkan' : 'Simpan Jadwal Mutasi'}
		</button>
	</div>
{/snippet}

<Modal
	open={formTerbuka}
	title="Buat Mutasi Personel"
	lebar="max-w-5xl"
	footer={aksiFormMutasi}
	onclose={tutupForm}
>
	<div class="space-y-4">
		{#if errorForm}
			<p
				class="rounded-lg bg-rose-50 px-4 py-2 text-sm text-rose-700 ring-1 ring-rose-200"
			>
				{errorForm}
			</p>
		{/if}

		<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
			<div>
				<label class="label" for="m-tanggal">Tanggal Mutasi</label>
				<input
					id="m-tanggal"
					class="input"
					type="date"
					min={hariIniWita()}
					bind:value={formHeader.tanggal_mutasi}
				/>
			</div>
			<div>
				<label class="label" for="m-nomor">Nomor SK (opsional)</label>
				<input
					id="m-nomor"
					class="input"
					placeholder="mis. SK/123/XII/2026"
					bind:value={formHeader.nomor_sk}
				/>
			</div>
			<div>
				<label class="label" for="m-tgl-sk">Tanggal SK (opsional)</label>
				<input id="m-tgl-sk" class="input" type="date" bind:value={formHeader.tanggal_sk} />
			</div>
			<div>
				<label class="label" for="m-ket">Keterangan (opsional)</label>
				<input id="m-ket" class="input" bind:value={formHeader.keterangan} />
			</div>
		</div>

		<p
			class="rounded-lg px-3 py-2 text-xs ring-1 {langsung
				? 'bg-amber-50 text-amber-700 ring-amber-200'
				: 'bg-sky-50 text-sky-700 ring-sky-200'}"
		>
			{langsung
				? 'Tanggal mutasi hari ini: mutasi akan langsung diterapkan saat disimpan.'
				: `Mutasi dijadwalkan dan diterapkan otomatis pada ${formatTanggal(formHeader.tanggal_mutasi)}.`}
		</p>

		<div class="rounded-lg border border-slate-200 p-3">
			<p class="text-sm font-medium text-slate-700">Tambah Personel</p>
			<form
				class="mt-2 flex flex-wrap gap-2"
				onsubmit={(e) => {
					e.preventDefault();
					void cari();
				}}
			>
				<input
					class="input min-w-56 flex-1"
					placeholder="Cari nama atau NRP"
					bind:value={cariPersonel}
				/>
				<button
					type="submit"
					class="btn btn-ghost border border-slate-300"
					disabled={mencari}
				>
					<Icon name="search" size={16} /> {mencari ? 'Mencari…' : 'Cari'}
				</button>
			</form>
			{#if hasilCari.length > 0}
				<ul
					class="mt-2 max-h-56 divide-y divide-slate-100 overflow-y-auto rounded-lg border border-slate-200"
				>
					{#each hasilCari as p (p.id)}
						{@const sudah = formBaris.some((r) => r.personel_id === p.id)}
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
								disabled={sudah}
								onclick={() => tambahPersonel(p)}
							>
								{sudah ? 'Ditambahkan' : 'Tambah'}
							</button>
						</li>
					{/each}
				</ul>
			{:else if !mencari}
				<p class="mt-2 text-xs text-slate-500">Tidak ada personel yang cocok.</p>
			{/if}
		</div>

		{#if formBaris.length > 0}
			<div class="rounded-lg border border-slate-200 bg-slate-50 p-3">
				<p class="text-sm font-medium text-slate-700">Set Jenis & Tujuan untuk Semua</p>
				<p class="text-xs text-slate-500">
					Satu SK bisa berisi personel dengan tujuan berbeda. Terapkan dulu tujuan yang
					sama, lalu ubah per baris sesuai kebutuhan.
				</p>
				<div class="mt-2 grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
					<div>
						<label class="label" for="bulk-jenis">Jenis</label>
						<select id="bulk-jenis" class="input" bind:value={bulk.jenis}>
							<option value="dalam_polda">Dalam Polda</option>
							<option value="keluar_polda">Keluar Polda</option>
						</select>
					</div>
					{#if bulk.jenis === 'dalam_polda'}
						<div class="sm:col-span-2">
							<label class="label" for="bulk-satker">Satker Tujuan</label>
							<Combobox
								id="bulk-satker"
								bind:value={bulk.satker_tujuan_id}
								options={opsiSatker}
								placeholder="Pilih satker tujuan"
							/>
						</div>
						<div>
							<label class="label" for="bulk-unit">Unit (opsional)</label>
							<input id="bulk-unit" class="input" bind:value={bulk.unit_tujuan} />
						</div>
						<div>
							<label class="label" for="bulk-jabatan">Jabatan (opsional)</label>
							<input id="bulk-jabatan" class="input" bind:value={bulk.jabatan_tujuan} />
						</div>
					{:else}
						<div class="sm:col-span-2 lg:col-span-4">
							<label class="label" for="bulk-instansi">Instansi Tujuan</label>
							<input
								id="bulk-instansi"
								class="input"
								placeholder="mis. Polda Jawa Timur"
								bind:value={bulk.instansi_tujuan}
							/>
						</div>
					{/if}
				</div>
				<button
					type="button"
					class="btn btn-ghost mt-3 border border-slate-300 px-3 py-1.5 text-xs"
					disabled={bulk.jenis === 'dalam_polda' && !bulk.satker_tujuan_id}
					onclick={() => void terapkanBulk()}
				>
					Terapkan ke Semua Personel
				</button>
			</div>

			<div class="space-y-3">
				<div class="flex items-center justify-between">
					<p class="text-sm font-medium text-slate-700">
						Daftar Personel Mutasi ({formBaris.length})
					</p>
				</div>
				{#each formBaris as row (row.personel_id)}
					<div class="rounded-lg border border-slate-200 p-3">
						<div class="flex flex-wrap items-start justify-between gap-2">
							<div class="min-w-0">
								<p class="font-medium text-slate-800">{row.nama}</p>
								<p class="text-xs text-slate-500">
									{row.nrp} · {row.pangkat} · {row.satker_nama}
								</p>
								{#if row.unit || row.jabatan}
									<p class="text-xs text-slate-500">
										{row.unit ? `${row.unit} · ` : ''}{row.jabatan}
									</p>
								{/if}
							</div>
							<button
								type="button"
								class="btn btn-ghost px-2 py-1 text-xs text-rose-600"
								onclick={() => hapusBaris(row.personel_id)}
							>
								Hapus
							</button>
						</div>

						<div class="mt-3 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
							<div>
								<label class="label" for={`jenis-${row.personel_id}`}>Jenis Mutasi</label>
								<select
									id={`jenis-${row.personel_id}`}
									class="input"
									bind:value={row.jenis}
									onchange={() => resetTujuanBaris(row)}
								>
									<option value="dalam_polda">Dalam Polda (pindah satker)</option>
									<option value="keluar_polda">Keluar Polda (nonaktif)</option>
								</select>
							</div>

							{#if row.jenis === 'dalam_polda'}
								<div class="sm:col-span-2">
									<label class="label" for={`satker-${row.personel_id}`}>
										Satker Tujuan
									</label>
									<Combobox
										id={`satker-${row.personel_id}`}
										bind:value={row.satker_tujuan_id}
										options={opsiSatkerUntuk(row)}
										placeholder="Pilih satker tujuan"
										onchange={(nilai) => {
											row.atasan_tujuan_id = '';
											void muatAtasan(nilai);
										}}
									/>
								</div>
								<div>
									<label class="label" for={`unit-${row.personel_id}`}>
										Unit Baru (opsional)
									</label>
									<input
										id={`unit-${row.personel_id}`}
										class="input"
										placeholder={row.unit ?? 'Biarkan sama'}
										bind:value={row.unit_tujuan}
									/>
								</div>
								<div>
									<label class="label" for={`jabatan-${row.personel_id}`}>
										Jabatan Baru (opsional)
									</label>
									<input
										id={`jabatan-${row.personel_id}`}
										class="input"
										placeholder={row.jabatan}
										bind:value={row.jabatan_tujuan}
									/>
								</div>
								<div class="sm:col-span-2">
									<label class="label" for={`atasan-${row.personel_id}`}>
										Atasan Langsung Baru (opsional)
									</label>
									<Combobox
										id={`atasan-${row.personel_id}`}
										bind:value={row.atasan_tujuan_id}
										options={opsiAtasan(row.satker_tujuan_id)}
										placeholder={row.satker_tujuan_id
											? 'Pilih atasan tujuan'
											: 'Pilih satker tujuan dulu'}
										labelKosong="Belum ditetapkan"
										disabled={!row.satker_tujuan_id}
									/>
								</div>
							{:else}
								<div class="sm:col-span-3">
									<label class="label" for={`instansi-${row.personel_id}`}>
										Instansi Tujuan
									</label>
									<input
										id={`instansi-${row.personel_id}`}
										class="input"
										placeholder="mis. Polda Jawa Timur"
										bind:value={row.instansi_tujuan}
									/>
								</div>
							{/if}
						</div>
					</div>
				{/each}
			</div>
		{:else}
			<p class="rounded-lg bg-slate-50 px-3 py-4 text-center text-sm text-slate-500">
				Belum ada personel. Cari dan tambahkan personel di atas.
			</p>
		{/if}
	</div>
</Modal>

<Modal
	open={detailTerbuka}
	title="Detail Mutasi"
	lebar="max-w-5xl"
	onclose={() => (detailTerbuka = false)}
>
	{#if memuatDetail || !detail}
		<p class="text-sm text-slate-500">Memuat…</p>
	{:else}
		<div class="space-y-4">
			<div class="grid gap-3 rounded-lg border border-slate-200 p-3 sm:grid-cols-2 lg:grid-cols-4">
				<div>
					<p class="text-[11px] uppercase tracking-wide text-slate-400">Tanggal Mutasi</p>
					<p class="font-mono text-sm text-slate-800">
						{formatTanggal(detail.tanggal_mutasi)}
					</p>
				</div>
				<div>
					<p class="text-[11px] uppercase tracking-wide text-slate-400">Nomor SK</p>
					<p class="text-sm text-slate-800">{detail.nomor_sk ?? '—'}</p>
					{#if detail.tanggal_sk}
						<p class="text-xs text-slate-500">{formatTanggal(detail.tanggal_sk)}</p>
					{/if}
				</div>
				<div>
					<p class="text-[11px] uppercase tracking-wide text-slate-400">Status</p>
					<Badge tone={TONE_STATUS[detail.status]}>{LABEL_STATUS[detail.status]}</Badge>
					{#if detail.alasan_gagal}
						<p class="mt-1 text-xs text-rose-600">{detail.alasan_gagal}</p>
					{/if}
				</div>
				<div>
					<p class="text-[11px] uppercase tracking-wide text-slate-400">Dibuat / Diterapkan</p>
					<p class="text-xs text-slate-700">
						{formatWaktu(detail.dibuat_at)}{detail.dibuat_oleh_nama
							? ` oleh ${detail.dibuat_oleh_nama}`
							: ''}
					</p>
					<p class="text-xs text-slate-500">
						Diterapkan: {formatWaktu(detail.diterapkan_at)}
					</p>
				</div>
				{#if detail.keterangan}
					<div class="sm:col-span-2 lg:col-span-4">
						<p class="text-[11px] uppercase tracking-wide text-slate-400">Keterangan</p>
						<p class="text-sm text-slate-700">{detail.keterangan}</p>
					</div>
				{/if}
			</div>

			<div class="overflow-x-auto rounded-lg border border-slate-200">
				<table class="w-full">
					<thead class="bg-slate-50">
						<tr>
							<th class="th">Personel</th>
							<th class="th">Jenis</th>
							<th class="th">Asal</th>
							<th class="th">Tujuan</th>
						</tr>
					</thead>
					<tbody>
						{#each detail.personel as row (row.id)}
							<tr>
								<td class="td">
									<p class="text-sm font-medium text-slate-800">{row.personel_nama}</p>
									<p class="text-xs text-slate-500">
										{row.personel_nrp} · {row.personel_pangkat}
									</p>
									{#if !row.personel_is_active}
										<Badge tone="slate">Nonaktif</Badge>
									{/if}
								</td>
								<td class="td">
									<Badge tone={row.jenis === 'dalam_polda' ? 'blue' : 'amber'}>
										{LABEL_JENIS[row.jenis]}
									</Badge>
								</td>
								<td class="td text-xs text-slate-600">
									<p class="font-medium text-slate-700">{row.satker_asal_nama ?? '—'}</p>
									{#if row.unit_asal}<p>Unit: {row.unit_asal}</p>{/if}
									{#if row.jabatan_asal}<p>Jabatan: {row.jabatan_asal}</p>{/if}
								</td>
								<td class="td text-xs text-slate-600">
									{#if row.jenis === 'dalam_polda'}
										<p class="font-medium text-slate-700">
											{row.satker_tujuan_nama ?? '—'}
										</p>
										{#if row.unit_tujuan}<p>Unit: {row.unit_tujuan}</p>{/if}
										{#if row.jabatan_tujuan}<p>Jabatan: {row.jabatan_tujuan}</p>{/if}
										{#if row.atasan_tujuan_nama}
											<p>Atasan: {row.atasan_tujuan_nama}</p>
										{/if}
									{:else}
										<p class="font-medium text-slate-700">
											{row.instansi_tujuan ?? '—'}
										</p>
									{/if}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		</div>
	{/if}
</Modal>
