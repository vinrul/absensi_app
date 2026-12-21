<script lang="ts">
	import { onMount } from 'svelte';
	import QRCode from 'qrcode';
	import { api, ApiError } from '#lib/api/client';
	import type { Satker, TitikDinas } from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Combobox from '#lib/components/Combobox.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import PetaPicker from '#lib/components/PetaPicker.svelte';
	import FilterWilayah from '#lib/components/FilterWilayah.svelte';
	import { labelSemuaSatker, opsiSatkerWilayah, satkerEfektif } from '#lib/satker';
	import { adalahAdminPenuh } from '#lib/stores/session.svelte';

	type FormTitik = {
		id: string | null;
		satker_id: string;
		nama: string;
		jenis: 'kantor' | 'luar';
		latitude: string;
		longitude: string;
		radius: string;
		is_active: boolean;
	};

	let satkerList = $state<Satker[]>([]);
	let data = $state<TitikDinas[]>([]);
	let satkerId = $state('');
	let poldaId = $state('');
	let polresId = $state('');
	let memuat = $state(true);
	let error = $state<string | null>(null);
	let info = $state<string | null>(null);
	let formTerbuka = $state(false);
	let form = $state<FormTitik>(kosong());
	let halaman = $state(1);
	let cetakTerbuka = $state(false);
	let cetakSatkerId = $state('');
	let cetakNonaktif = $state(false);
	let mencetak = $state(false);
	let perPage = $state(25);

	const totalHalaman = $derived(Math.max(1, Math.ceil(data.length / perPage)));
	const halamanAman = $derived(Math.min(halaman, totalHalaman));
	const dataHalaman = $derived(data.slice((halamanAman - 1) * perPage, halamanAman * perPage));

	const latPeta = $derived(angka(form.latitude));
	const lngPeta = $derived(angka(form.longitude));
	const radiusPeta = $derived(angka(form.radius) ?? 20);
	const bolehUbahRadius = $derived(adalahAdminPenuh());
	const opsiSatkerCetak = $derived(
		satkerList.map((s) => ({ value: s.id, label: s.nama, keterangan: s.kode }))
	);
	const satkerFilter = $derived(satkerEfektif(satkerId, polresId, poldaId));
	const opsiSatker = $derived(opsiSatkerWilayah(satkerList, poldaId, polresId));
	const labelSatker = $derived(labelSemuaSatker(satkerList, poldaId, polresId));

	function angka(nilai: string): number | null {
		const teks = nilai.trim();
		if (!teks) return null;
		const hasil = Number(teks);
		return Number.isFinite(hasil) ? hasil : null;
	}

	function kosong(): FormTitik {
		return {
			id: null,
			satker_id: '',
			nama: '',
			jenis: 'kantor',
			latitude: '',
			longitude: '',
			radius: '20',
			is_active: true
		};
	}

	function pesan(err: unknown): string {
		return err instanceof ApiError ? err.message : 'Terjadi kesalahan';
	}

	function esc(nilai: string) {
		return nilai.replace(
			/[&<>"']/g,
			(karakter) =>
				({
					'&': '&amp;',
					'<': '&lt;',
					'>': '&gt;',
					'"': '&quot;',
					"'": '&#39;'
				})[karakter] ?? karakter
		);
	}

	/** Kode 12 karakter dari backend; fallback ke 12 karakter terakhir UUID. */
	function kodeMentah(row: TitikDinas) {
		const kode = (row.kode || row.id.replace(/-/g, '')).toUpperCase();
		return kode.slice(-12).padStart(12, '0');
	}

	function kodeTampil(kode: string) {
		return `SB-TD-${kode.slice(0, 4)}-${kode.slice(4, 8)}-${kode.slice(8, 12)}`;
	}

	function bukaCetak() {
		error = null;
		info = null;
		cetakSatkerId = satkerId || opsiSatker[0]?.id || satkerList[0]?.id || '';
		cetakNonaktif = false;
		cetakTerbuka = true;
	}

	function bukaJendelaCetak(): Window | null {
		const win = window.open('', '_blank', 'width=1000,height=760');
		if (!win) {
			error = 'Jendela cetak diblokir peramban. Izinkan pop-up untuk situs ini.';
			return null;
		}
		win.document.write(
			'<!doctype html><html lang="id"><head><meta charset="utf-8"><title>Menyiapkan kartu…</title></head><body style="font-family:Segoe UI,Arial,sans-serif;padding:24px;color:#0f172a">Menyiapkan kartu QR…</body></html>'
		);
		win.document.close();
		return win;
	}

	async function tulisKartu(
		win: Window,
		rows: TitikDinas[],
		namaSatker: string
	): Promise<boolean> {
		try {
			const kartu = await Promise.all(
				rows.map(async (row) => {
					const kode = kodeMentah(row);
					const qr = await QRCode.toString(`SIAPBALI:TITIK:${kode}`, {
						type: 'svg',
						errorCorrectionLevel: 'H',
						margin: 4,
						width: 512,
						color: { dark: '#0f172a', light: '#ffffff' }
					});
					return { row, kode, qr };
				})
			);

			const logo = `${window.location.origin}/logo-siap-bali.png`;
			const isi = kartu
				.map(
					({ row, kode, qr }) => `
				<div class="kartu">
					<div class="kop">
						<img src="${logo}" alt="Logo SIAP Bali" />
						<div class="nama"><b>SIAP Bali</b><span>${esc(namaSatker)}</span></div>
					</div>
					<div class="badge ${row.is_active ? '' : 'nonaktif'}">Titik Dinas${row.is_active ? '' : ' · Nonaktif'}</div>
					<h1>${esc(row.nama)}</h1>
					<div class="jenis">${row.jenis === 'kantor' ? 'Kantor' : 'Luar'}</div>
					<div class="qr">${qr}</div>
					<div class="kode-label">Kode titik</div>
					<div class="kode">${esc(kodeTampil(kode))}</div>
					<div class="instruksi">Pindai melalui aplikasi SIAP Bali</div>
					<div class="catatan">Kehadiran tetap divalidasi berdasarkan lokasi.</div>
				</div>`
				)
				.join('');

			const html = `<!doctype html>
<html lang="id">
<head>
<meta charset="utf-8" />
<title>Kartu Titik Dinas</title>
<style>
@page { size: A4; margin: 8mm; }
* { box-sizing: border-box; }
html, body { margin: 0; padding: 0; background: #fff; }
body { font-family: 'Segoe UI', Arial, sans-serif; color: #0f172a; -webkit-print-color-adjust: exact; print-color-adjust: exact; }
.toolbar { padding: 0 8mm 4mm; text-align: right; }
.toolbar button { font: inherit; font-size: 11pt; padding: 2mm 6mm; border: 1px solid #0f172a; background: #0f172a; color: #fff; border-radius: 2mm; cursor: pointer; }
.grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 6mm; padding: 0 8mm 8mm; }
.kartu { position: relative; height: 130mm; border: 1.5px solid #0f172a; border-radius: 4mm; padding: 5mm; display: flex; flex-direction: column; align-items: center; text-align: center; page-break-inside: avoid; break-inside: avoid; }
.kop { display: flex; align-items: center; gap: 3mm; width: 100%; border-bottom: 1px solid #cbd5e1; padding-bottom: 2mm; }
.kop img { height: 10mm; width: auto; object-fit: contain; }
.kop .nama { text-align: left; min-width: 0; }
.kop .nama b { display: block; font-size: 11pt; line-height: 1.1; }
.kop .nama span { display: block; font-size: 7.5pt; color: #475569; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 62mm; }
.badge { margin-top: 2.5mm; font-size: 7.5pt; letter-spacing: .12em; font-weight: 700; background: #0f172a; color: #fff; padding: 1mm 4mm; border-radius: 999px; text-transform: uppercase; }
.badge.nonaktif { background: #9f1239; }
h1 { font-size: 14pt; line-height: 1.15; margin: 2.5mm 0 0; max-height: 11mm; overflow: hidden; }
.jenis { font-size: 8pt; color: #475569; margin-top: 1mm; text-transform: capitalize; }
.qr { margin-top: 2.5mm; width: 56mm; height: 56mm; }
.qr svg { display: block; width: 100%; height: 100%; }
.kode-label { margin-top: 1.5mm; font-size: 7pt; letter-spacing: .12em; text-transform: uppercase; color: #64748b; }
.kode { font-family: ui-monospace, Consolas, monospace; font-weight: 700; font-size: 10.5pt; letter-spacing: .06em; }
.instruksi { margin-top: 2mm; font-size: 8.5pt; font-weight: 600; }
.catatan { margin-top: .8mm; font-size: 7pt; color: #64748b; }
@media print { .toolbar { display: none; } }
</style>
</head>
<body>
<div class="toolbar"><button onclick="window.print()">Cetak</button></div>
<div class="grid">${isi}</div>
</body>
</html>`;

			win.document.open();
			win.document.write(html);
			win.document.close();
			win.focus();
			setTimeout(() => {
				try {
					win.print();
				} catch {
					// Biarkan pengguna menekan tombol Cetak di jendela baru.
				}
			}, 1200);
			info = `${rows.length} kartu titik dinas disiapkan untuk dicetak.`;
			return true;
		} catch (err) {
			win.document.open();
			win.document.write(
				`<!doctype html><html lang="id"><body style="font-family:Segoe UI,Arial,sans-serif;padding:24px;color:#b91c1c">Gagal membuat kartu QR: ${esc(
					err instanceof Error ? err.message : 'kesalahan tidak dikenal'
				)}</body></html>`
			);
			win.document.close();
			error = 'Gagal membuat kartu QR.';
			return false;
		}
	}

	function cetakSatu(row: TitikDinas) {
		error = null;
		const win = bukaJendelaCetak();
		if (!win) return;
		const nama = satkerList.find((s) => s.id === row.satker_id)?.nama ?? '';
		void tulisKartu(win, [row], nama);
	}

	async function cetakMassal() {
		error = null;
		if (!cetakSatkerId) {
			error = 'Pilih satker terlebih dahulu.';
			return;
		}
		const win = bukaJendelaCetak();
		if (!win) return;
		mencetak = true;
		try {
			const rows = await api<TitikDinas[]>(`/titik-dinas?satker_id=${cetakSatkerId}`);
			const pilihan = cetakNonaktif ? rows : rows.filter((row) => row.is_active);
			if (!pilihan.length) {
				win.close();
				error = 'Tidak ada titik dinas untuk dicetak pada satker ini.';
				return;
			}
			const nama = satkerList.find((s) => s.id === cetakSatkerId)?.nama ?? '';
			const berhasil = await tulisKartu(win, pilihan, nama);
			if (berhasil) cetakTerbuka = false;
		} catch (err) {
			win.close();
			error = pesan(err);
		} finally {
			mencetak = false;
		}
	}

	async function muat() {
		memuat = true;
		error = null;
		halaman = 1;
		try {
			const params = new URLSearchParams();
			if (satkerFilter) params.set('satker_id', satkerFilter);
			data = await api<TitikDinas[]>(`/titik-dinas?${params}`);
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
		form.satker_id = satkerId || opsiSatker[0]?.id || satkerList[0]?.id || '';
		formTerbuka = true;
	}

	function bukaEdit(row: TitikDinas) {
		error = null;
		info = null;
		form = {
			id: row.id,
			satker_id: row.satker_id,
			nama: row.nama,
			jenis: row.jenis,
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

		if (!nama) {
			error = 'Nama titik wajib diisi.';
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

		try {
			if (form.id) {
				await api(`/titik-dinas/${form.id}`, {
					method: 'PATCH',
					body: {
						nama,
						jenis: form.jenis,
						latitude: lat,
						longitude: lng,
						...(bolehUbahRadius ? { radius_m: radius } : {}),
						is_active: form.is_active
					}
				});
				info = 'Titik dinas diperbarui.';
			} else {
				await api('/titik-dinas', {
					method: 'POST',
					body: {
						satker_id: form.satker_id,
						nama,
						jenis: form.jenis,
						latitude: lat,
						longitude: lng,
						...(bolehUbahRadius ? { radius_m: radius } : {})
					}
				});
				info = 'Titik dinas ditambahkan.';
			}
			formTerbuka = false;
			await muat();
		} catch (err) {
			error = pesan(err);
		}
	}

	async function nonaktifkan(row: TitikDinas) {
		try {
			await api(`/titik-dinas/${row.id}`, {
				method: 'PATCH',
				body: { is_active: !row.is_active }
			});
			await muat();
		} catch (err) {
			error = pesan(err);
		}
	}

	async function hapus(row: TitikDinas) {
		if (!confirm(`Hapus titik dinas "${row.nama}"?`)) return;
		try {
			await api(`/titik-dinas/${row.id}`, { method: 'DELETE' });
			await muat();
		} catch (err) {
			error = pesan(err);
		}
	}

	onMount(async () => {
		satkerList = await api<Satker[]>('/satker');
		await muat();
	});
</script>

<svelte:head><title>Titik Dinas — Penilaian Kinerja</title></svelte:head>

<div class="space-y-4">
	<div class="card flex flex-wrap items-end justify-between gap-3 p-4">
		<FilterWilayah
			satkerList={satkerList}
			bind:poldaId={poldaId}
			bind:polresId={polresId}
			idPrefix="titik-dinas"
			onchange={() => {
				satkerId = '';
				void muat();
			}}
		/>
		<div class="min-w-48">
			<label class="label" for="satker">Satker</label>
			<select id="satker" class="input" bind:value={satkerId} onchange={muat}>
				<option value="">{labelSatker}</option>
				{#each opsiSatker as s (s.id)}<option value={s.id}>{s.nama}</option>{/each}
			</select>
		</div>
		<div class="flex flex-wrap gap-2">
			<button class="btn btn-ghost border border-slate-300" onclick={bukaCetak}>
				<Icon name="print" size={16} /> Cetak Kartu
			</button>
			<button class="btn btn-primary" onclick={bukaTambah}>
				<Icon name="plus" size={16} /> Tambah Titik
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
		<table class="w-full">
			<thead class="bg-slate-50">
				<tr>
					<th class="th">Nama Titik</th>
					<th class="th">Kode QR</th>
					<th class="th">Jenis</th>
					<th class="th">Koordinat</th>
					<th class="th text-center">Radius</th>
					<th class="th">Status</th>
					<th class="th no-print">Aksi</th>
				</tr>
			</thead>
			<tbody class="divide-y divide-slate-100">
				{#each dataHalaman as row}
					<tr class="hover:bg-slate-50/70">
						<td class="td font-medium text-slate-800">{row.nama}</td>
						<td class="td font-mono text-[11px] text-slate-600">
							{kodeTampil(kodeMentah(row))}
						</td>
						<td class="td capitalize text-slate-600">{row.jenis}</td>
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
									title="Cetak kartu QR"
									onclick={() => cetakSatu(row)}
								>
									<Icon name="print" size={14} /> QR
								</button>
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
							{memuat ? 'Memuat…' : 'Belum ada titik dinas.'}
						</td>
					</tr>
				{/each}
			</tbody>
		</table>
		<Pagination
			page={halamanAman}
			bind:perPage={perPage}
			total={data.length}
			label="titik dinas"
			onchange={(p) => (halaman = p)}
		/>
	</div>
</div>

<Modal
	open={formTerbuka}
	title={form.id ? 'Edit Titik Dinas' : 'Tambah Titik Dinas'}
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
			<label class="label" for="fsatker">Satker</label>
			<select id="fsatker" class="input" bind:value={form.satker_id} disabled={Boolean(form.id)}>
				{#each satkerList as s}<option value={s.id}>{s.nama}</option>{/each}
			</select>
			{#if form.id}
				<p class="mt-1 text-[11px] text-slate-500">Satker tidak dapat diubah saat edit.</p>
			{/if}
		</div>
		<div>
			<label class="label" for="fnama">Nama Titik</label>
			<input
				id="fnama"
				class="input"
				placeholder="Markas Polresta Denpasar"
				bind:value={form.nama}
			/>
		</div>
		<div class="grid grid-cols-2 gap-3">
			<div>
				<label class="label" for="fjenis">Jenis</label>
				<select id="fjenis" class="input" bind:value={form.jenis}>
					<option value="kantor">Kantor</option>
					<option value="luar">Luar</option>
				</select>
			</div>
			<div>
				<label class="label" for="fradius">Radius (meter)</label>
				<input
					id="fradius"
					class="input"
					inputmode="numeric"
					bind:value={form.radius}
					disabled={!bolehUbahRadius}
				/>
				{#if !bolehUbahRadius}
					<p class="mt-1 text-[11px] text-slate-500">
						Radius hanya dapat diubah oleh superuser/admin global atau admin Polda.
					</p>
				{/if}
			</div>
		</div>
		<div class="grid grid-cols-2 gap-3">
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
		</div>

		<PetaPicker
			latitude={latPeta}
			longitude={lngPeta}
			radius={radiusPeta}
			onchange={pilihDariPeta}
		/>

		{#if form.id}
			<label class="flex items-center gap-2 text-sm text-slate-700">
				<input type="checkbox" bind:checked={form.is_active} /> Aktif
			</label>
		{/if}

		<div class="flex justify-end gap-2 pt-2">
			<button type="button" class="btn btn-ghost" onclick={() => (formTerbuka = false)}>
				Batal
			</button>
			<button type="submit" class="btn btn-primary">
				<Icon name="check" size={16} /> Simpan
			</button>
		</div>
	</form>
</Modal>

<Modal
	open={cetakTerbuka}
	title="Cetak Kartu Titik Dinas"
	lebar="max-w-lg"
	onclose={() => (cetakTerbuka = false)}
>
	<div class="space-y-3 text-sm">
		<div>
			<label class="label" for="csatker">Satker</label>
			<Combobox
				id="csatker"
				bind:value={cetakSatkerId}
				options={opsiSatkerCetak}
				placeholder="Pilih satker"
				labelKosong={null}
			/>
		</div>
		<label class="flex items-center gap-2 text-xs text-slate-600">
			<input type="checkbox" bind:checked={cetakNonaktif} /> Sertakan titik nonaktif
		</label>
		<p class="rounded-lg bg-slate-50 px-3 py-2 text-xs leading-relaxed text-slate-600">
			Kartu dicetak 4 per halaman A4. QR memakai kode titik yang stabil; kehadiran tetap
			divalidasi berdasarkan lokasi.
		</p>
		{#if error}
			<p class="rounded-lg bg-rose-50 px-3 py-2 text-xs text-rose-700 ring-1 ring-rose-200">
				{error}
			</p>
		{/if}
		<div class="flex justify-end gap-2">
			<button class="btn btn-ghost" onclick={() => (cetakTerbuka = false)}>Batal</button>
			<button class="btn btn-primary" disabled={mencetak} onclick={cetakMassal}>
				<Icon name="print" size={16} />
				{mencetak ? 'Menyiapkan…' : 'Cetak'}
			</button>
		</div>
	</div>
</Modal>
