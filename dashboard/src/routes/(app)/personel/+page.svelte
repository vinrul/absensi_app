<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { api, apiBlobUrl, ApiError } from '#lib/api/client';
	import { adalahAdmin, segarkanAvatar, session, type Pengguna } from '#lib/stores/session.svelte';
	import type { FaceStatus, FotoWajah, ListResponse, Personel, Role, RoleScope, Satker } from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Combobox from '#lib/components/Combobox.svelte';
	import FilterWilayah from '#lib/components/FilterWilayah.svelte';
	import { labelSemuaSatker, opsiSatkerWilayah, satkerEfektif } from '#lib/satker';
	import Icon from '#lib/components/Icon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import Pagination from '#lib/components/Pagination.svelte';

	type FormPersonel = {
		id: string | null;
		nrp: string;
		nama: string;
		pangkat: string;
		jabatan: string;
		satker_id: string;
		atasan_id: string;
		phone: string;
		password: string;
		is_active: boolean;
		sedang_pendidikan: boolean;
	};

	const ROLE_LABEL: Record<Role, string> = {
		admin_sistem: 'Admin Global',
		admin_polda: 'Admin Polda',
		admin_satker_polda: 'Admin Satker Polda',
		admin_polres: 'Admin Polres',
		admin_satker_polres: 'Admin Satker Polres',
		pimpinan: 'Pimpinan (Peta & Ringkasan)',
		pimpinan_polda: 'Pimpinan Polda',
		pimpinan_satker_polda: 'Pimpinan Satker Polda',
		pimpinan_polres: 'Pimpinan Polres',
		pimpinan_satker_polres: 'Pimpinan Satker Polres',
		atasan: 'Atasan Langsung',
		personel: 'Personel'
	};

	const LABEL_FACE: Record<FaceStatus, string> = {
		siap: 'Siap face verifikasi',
		ditolak: 'Foto ditolak',
		menunggu: 'Belum siap',
		belum: 'Belum ada foto'
	};

	const TONE_FACE: Record<FaceStatus, 'green' | 'red' | 'amber' | 'slate'> = {
		siap: 'green',
		ditolak: 'red',
		menunggu: 'amber',
		belum: 'slate'
	};

	const ROLE_ADMIN: Role[] = [
		'admin_sistem',
		'admin_polda',
		'admin_satker_polda',
		'admin_polres',
		'admin_satker_polres'
	];

	const PANGKAT_POLRI = [
		{ value: 'BHARADA', label: 'Bhayangkara Dua (Bharada)' },
		{ value: 'BHARATU', label: 'Bhayangkara Satu (Bharatu)' },
		{ value: 'BHARAKA', label: 'Bhayangkara Kepala (Bharaka)' },
		{ value: 'ABRIPDA', label: 'Ajun Brigadir Polisi Dua (Abripda)' },
		{ value: 'ABRIPTU', label: 'Ajun Brigadir Polisi Satu (Abriptu)' },
		{ value: 'ABRIPKA', label: 'Ajun Brigadir Polisi Kepala (Abripka)' },
		{ value: 'BRIPDA', label: 'Brigadir Polisi Dua (Bripda)' },
		{ value: 'BRIPTU', label: 'Brigadir Polisi Satu (Briptu)' },
		{ value: 'BRIGPOL', label: 'Brigadir Polisi (Brigpol)' },
		{ value: 'BRIPKA', label: 'Brigadir Polisi Kepala (Bripka)' },
		{ value: 'AIPDA', label: 'Ajun Inspektur Polisi Dua (Aipda)' },
		{ value: 'AIPTU', label: 'Ajun Inspektur Polisi Satu (Aiptu)' },
		{ value: 'IPDA', label: 'Inspektur Polisi Dua (Ipda)' },
		{ value: 'IPTU', label: 'Inspektur Polisi Satu (Iptu)' },
		{ value: 'AKP', label: 'Ajun Komisaris Polisi (AKP)' },
		{ value: 'KOMPOL', label: 'Komisaris Polisi (Kompol)' },
		{ value: 'AKBP', label: 'Ajun Komisaris Besar Polisi (AKBP)' },
		{ value: 'KOMBES POL', label: 'Komisaris Besar Polisi (Kombes Pol)' },
		{ value: 'BRIGJEN POL', label: 'Brigadir Jenderal Polisi (Brigjen Pol)' },
		{ value: 'IRJEN POL', label: 'Inspektur Jenderal Polisi (Irjen Pol)' },
		{ value: 'KOMJEN POL', label: 'Komisaris Jenderal Polisi (Komjen Pol)' },
		{ value: 'JENDERAL POL', label: 'Jenderal Polisi' }
	];

	const PANGKAT_ASN = [
		{ value: 'JURU MUDA (I/A)', label: 'Juru Muda (Gol. I/a)' },
		{ value: 'JURU MUDA TINGKAT I (I/B)', label: 'Juru Muda Tingkat I (Gol. I/b)' },
		{ value: 'JURU (I/C)', label: 'Juru (Gol. I/c)' },
		{ value: 'JURU TINGKAT I (I/D)', label: 'Juru Tingkat I (Gol. I/d)' },
		{ value: 'PENGATUR MUDA (II/A)', label: 'Pengatur Muda (Gol. II/a)' },
		{ value: 'PENGATUR MUDA TINGKAT I (II/B)', label: 'Pengatur Muda Tingkat I (Gol. II/b)' },
		{ value: 'PENGATUR (II/C)', label: 'Pengatur (Gol. II/c)' },
		{ value: 'PENGATUR TINGKAT I (II/D)', label: 'Pengatur Tingkat I (Gol. II/d)' },
		{ value: 'PENATA MUDA (III/A)', label: 'Penata Muda (Gol. III/a)' },
		{ value: 'PENATA MUDA TINGKAT I (III/B)', label: 'Penata Muda Tingkat I (Gol. III/b)' },
		{ value: 'PENATA (III/C)', label: 'Penata (Gol. III/c)' },
		{ value: 'PENATA TINGKAT I (III/D)', label: 'Penata Tingkat I (Gol. III/d)' },
		{ value: 'PEMBINA (IV/A)', label: 'Pembina (Gol. IV/a)' },
		{ value: 'PEMBINA TINGKAT I (IV/B)', label: 'Pembina Tingkat I (Gol. IV/b)' },
		{ value: 'PEMBINA UTAMA MUDA (IV/C)', label: 'Pembina Utama Muda (Gol. IV/c)' },
		{ value: 'PEMBINA UTAMA MADYA (IV/D)', label: 'Pembina Utama Madya (Gol. IV/d)' },
		{ value: 'PEMBINA UTAMA (IV/E)', label: 'Pembina Utama (Gol. IV/e)' }
	];

	const PANGKAT_PPPK = [
		{ value: 'PPPK/III', label: 'PPPK/III' },
		{ value: 'PPPK/V', label: 'PPPK/V' },
		{ value: 'PPPK/VII', label: 'PPPK/VII' },
		{ value: 'PPPK/IX', label: 'PPPK/IX' }
	];

	let data = $state<Personel[]>([]);
	let semuaPersonel = $state<Personel[]>([]);
	let atasanKandidat = $state<Personel[]>([]);
	let satkerList = $state<Satker[]>([]);
	let meta = $state({ page: 1, per_page: 25, total: 0 });
	let cari = $state('');
	let filterSatker = $state('');
	let poldaId = $state('');
	let polresId = $state('');
	let filterPangkat = $state('');
	let urutPersonel = $state('pangkat_desc');
	let memuat = $state(true);
	let error = $state<string | null>(null);
	let info = $state<string | null>(null);

	let formTerbuka = $state(false);
	let form = $state<FormPersonel>(kosong());
	let selectedRoles = $state<Role[]>(['personel']);
	let janjiPilihan: Promise<void> | null = null;
	let resetTarget = $state<Personel | null>(null);
	let resetPassword = $state('');
	let hapusTarget = $state<Personel | null>(null);
	let menghapus = $state(false);

	let fotoTarget = $state<Personel | null>(null);
	let fotoTerbuka = $state(false);
	let fotoWajah = $state<FotoWajah[]>([]);
	let urlFoto = $state<Record<string, string>>({});
	let urlWajahTabel = $state<Record<string, string>>({});
	let tokenWajahTabel = 0;
	let memuatFoto = $state(false);
	let mengunggahFoto = $state(false);
	let errorFoto = $state<string | null>(null);
	let berkasFoto = $state<FileList | null>(null);
	let inputFoto = $state<HTMLInputElement | undefined>();

	const admin = $derived(adalahAdmin());
	const globalAdmin = $derived(session.user?.roles.includes('admin_sistem') ?? false);
	const scopePolda = $derived(
		session.user?.role_scopes.find((r) => r.role === 'admin_polda')?.scope_satker_id ?? ''
	);
	const scopePolres = $derived(
		session.user?.role_scopes.find((r) => r.role === 'admin_polres')?.scope_satker_id ?? ''
	);
	const scopeSatker = $derived(
		session.user?.role_scopes.find((r) =>
			['admin_satker_polda', 'admin_satker_polres'].includes(r.role)
		)?.scope_satker_id ?? ''
	);

	const satkerOptions = $derived(
		satkerList.filter((s) => s.is_active && bolehKelolaSatker(s))
	);
	const satkerFilter = $derived(satkerEfektif(filterSatker, polresId, poldaId));
	const opsiFilterSatker = $derived(opsiSatkerWilayah(satkerList, poldaId, polresId));
	const labelFilterSatker = $derived(labelSemuaSatker(satkerList, poldaId, polresId));
	const satkerTerpilih = $derived(satkerList.find((s) => s.id === form.satker_id) ?? null);
	const atasanOptions = $derived(
		atasanKandidat.filter(
			(p) =>
				p.satker_id === form.satker_id &&
				p.is_active &&
				p.id !== form.id &&
				p.roles.some((r) => r.role === 'atasan' || r.role.startsWith('pimpinan'))
		)
	);
	const opsiPangkat = $derived.by(() => {
		const daftar = [
			...PANGKAT_POLRI.map((p) => ({ ...p, grup: 'Polri' })),
			...PANGKAT_ASN.map((p) => ({ ...p, grup: 'ASN (PNS)' })),
			...PANGKAT_PPPK.map((p) => ({ ...p, grup: 'PPPK' }))
		];
		if (form.pangkat && !daftar.some((p) => p.value === form.pangkat)) {
			daftar.push({ value: form.pangkat, label: form.pangkat, grup: 'Data lama' });
		}
		return daftar;
	});
	const opsiSatker = $derived.by(() => {
		const daftar: { value: string; label: string; keterangan?: string }[] = satkerOptions.map(
			(s) => ({ value: s.id, label: s.nama, keterangan: s.kode })
		);
		if (form.satker_id && !daftar.some((s) => s.value === form.satker_id)) {
			const satker = satkerList.find((s) => s.id === form.satker_id);
			daftar.push(
				satker
					? { value: satker.id, label: satker.nama, keterangan: satker.kode }
					: { value: form.satker_id, label: 'Satker tidak dikenal' }
			);
		}
		return daftar;
	});
	const opsiAtasan = $derived.by(() => {
		const daftar: { value: string; label: string; keterangan?: string }[] = atasanOptions.map((p) => ({
			value: p.id,
			label: p.nama,
			keterangan: `${p.nrp} · ${p.pangkat}`
		}));
		if (form.atasan_id && !daftar.some((p) => p.value === form.atasan_id)) {
			const atasan =
				atasanKandidat.find((p) => p.id === form.atasan_id) ??
				semuaPersonel.find((p) => p.id === form.atasan_id);
			daftar.push(
				atasan
					? { value: atasan.id, label: atasan.nama, keterangan: `${atasan.nrp} · ${atasan.pangkat}` }
					: { value: form.atasan_id, label: 'Atasan tidak dikenal' }
			);
		}
		return daftar;
	});

	function kosong(): FormPersonel {
		return {
			id: null,
			nrp: '',
			nama: '',
			pangkat: 'BRIPKA',
			jabatan: '',
			satker_id: '',
			atasan_id: '',
			phone: '',
			password: '',
			is_active: true,
			sedang_pendidikan: false
		};
	}


	function poldaDari(satker: Satker | null): string | null {
		if (!satker) return null;
		if (satker.level === 'polda') return satker.id;
		const induk = satkerList.find((s) => s.id === satker.parent_id);
		if (induk?.level === 'polda') return induk.id;
		if (induk?.level === 'polres') return induk.parent_id;
		return null;
	}

	function polresDari(satker: Satker | null): string | null {
		if (!satker) return null;
		if (satker.level === 'polres') return satker.id;
		const induk = satkerList.find((s) => s.id === satker.parent_id);
		return induk?.level === 'polres' ? induk.id : null;
	}

	/**
	 * Meniru aturan backend `boleh_kelola_personel`: admin ber-scope boleh
	 * menempatkan personel pada satker scope-nya sendiri atau satker anak
	 * langsung. Admin global boleh memilih satker mana pun.
	 */
	function bolehKelolaSatker(satker: Satker): boolean {
		if (globalAdmin) return true;
		return Boolean(
			(scopeSatker && satker.id === scopeSatker) ||
			(scopePolres &&
				(satker.id === scopePolres ||
					(satker.level === 'satker' && satker.parent_id === scopePolres))) ||
			(scopePolda &&
				(satker.id === scopePolda ||
					(satker.level === 'satker' && satker.parent_id === scopePolda)))
		);
	}

	function scopeUntuk(role: Role): string | null {
		const satker = satkerTerpilih;
		if (!satker) return null;
		const induk = satkerList.find((s) => s.id === satker.parent_id);
		switch (role) {
			case 'admin_sistem':
			case 'pimpinan':
			case 'personel':
			case 'atasan':
				return null;
			case 'admin_polda':
			case 'pimpinan_polda':
				return poldaDari(satker);
			case 'admin_polres':
			case 'pimpinan_polres':
				return polresDari(satker);
			case 'admin_satker_polda':
			case 'pimpinan_satker_polda':
				return satker.level === 'satker' && induk?.level === 'polda' ? satker.id : null;
			case 'admin_satker_polres':
			case 'pimpinan_satker_polres':
				return satker.level === 'satker' && induk?.level === 'polres' ? satker.id : null;
			default:
				return null;
		}
	}

	function roleBoleh(role: Role): boolean {
		if (!satkerTerpilih) return false;
		if (role === 'admin_sistem' || role === 'pimpinan') return globalAdmin;
		if (['personel', 'atasan'].includes(role)) return true;
		if (globalAdmin) return Boolean(scopeUntuk(role));
		if (role === 'admin_polda' || role === 'pimpinan_polda') {
			return Boolean(scopePolda && poldaDari(satkerTerpilih) === scopePolda);
		}
		if (role === 'admin_polres' || role === 'pimpinan_polres') {
			return Boolean(scopePolres && polresDari(satkerTerpilih) === scopePolres);
		}
		if (role === 'admin_satker_polda' || role === 'pimpinan_satker_polda') {
			const cakupan = scopeUntuk(role);
			return Boolean(
				cakupan &&
				((scopePolda && poldaDari(satkerTerpilih) === scopePolda) ||
					(scopeSatker && cakupan === scopeSatker))
			);
		}
		if (role === 'admin_satker_polres' || role === 'pimpinan_satker_polres') {
			const cakupan = scopeUntuk(role);
			return Boolean(
				cakupan &&
				((scopePolres && polresDari(satkerTerpilih) === scopePolres) ||
					(scopeSatker && cakupan === scopeSatker))
			);
		}
		return false;
	}

	const rolePilihan = $derived(
		(Object.keys(ROLE_LABEL) as Role[]).filter(
			(role) => !ROLE_ADMIN.includes(role) && roleBoleh(role)
		)
	);

	// Buang role yang tidak lagi valid saat satker berubah agar tidak ikut tersimpan.
	$effect(() => {
		if (!satkerTerpilih) return;
		const tersedia = rolePilihan;
		if (selectedRoles.some((role) => !tersedia.includes(role))) {
			selectedRoles = selectedRoles.filter((role) => tersedia.includes(role));
		}
	});



	function labelScope(role: Role): string {
		const id = scopeUntuk(role);
		if (!id) return '';
		return satkerList.find((s) => s.id === id)?.nama ?? '';
	}

	function roleBadge(row: Personel): string {
		return row.roles
			.map((r) => {
				const label = ROLE_LABEL[r.role] ?? r.role;
				return r.scope_satker_nama ? `${label} (${r.scope_satker_nama})` : label;
			})
			.join(', ');
	}

	async function muat(page = 1) {
		memuat = true;
		error = null;
		try {
			const params = new URLSearchParams({
				page: String(page),
				per_page: String(meta.per_page)
			});
			if (cari.trim()) params.set('q', cari.trim());
			if (satkerFilter) params.set('satker_id', satkerFilter);
			if (filterPangkat) params.set('pangkat', filterPangkat);
			if (urutPersonel) params.set('urut', urutPersonel);
			const hasil = await api<ListResponse<Personel>>(`/personel?${params}`);
			data = hasil.data;
			meta = hasil.meta;
			bersihkanUrlWajahTabel();
			void muatUrlWajahTabel(hasil.data);
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat personel';
		} finally {
			memuat = false;
		}
	}

	async function muatPilihan() {
		if (janjiPilihan) return janjiPilihan;
		const janji = (async () => {
			const [hasilSatker, hasilPersonel] = await Promise.allSettled([
				api<Satker[]>('/satker'),
				api<ListResponse<Personel>>('/personel?per_page=200')
			]);
			if (hasilSatker.status === 'rejected') {
				throw hasilSatker.reason instanceof Error
					? hasilSatker.reason
					: new Error('Gagal memuat daftar satker');
			}
			satkerList = hasilSatker.value;
			if (hasilPersonel.status === 'fulfilled') semuaPersonel = hasilPersonel.value.data;
			if (!form.satker_id) form.satker_id = satkerAwal();
		})();
		janjiPilihan = janji;
		try {
			await janji;
		} finally {
			janjiPilihan = null;
		}
	}

	async function muatKandidatAtasan(satkerId: string) {
		atasanKandidat = [];
		if (!satkerId) return;
		try {
			const perPage = 200;
			let page = 1;
			let total = 0;
			const hasil: Personel[] = [];
			do {
				const resp = await api<ListResponse<Personel>>(
					`/personel?satker_id=${satkerId}&tepat_satker=true&per_page=${perPage}&page=${page}`
				);
				hasil.push(...resp.data);
				total = resp.meta.total;
				if (resp.data.length === 0) break;
				page += 1;
			} while (hasil.length < total);
			atasanKandidat = hasil;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat atasan langsung';
		}
	}

	function satkerAwal(): string {
		if (scopeSatker && satkerOptions.some((s) => s.id === scopeSatker)) return scopeSatker;
		for (const scope of [scopePolres, scopePolda]) {
			if (!scope) continue;
			const anak = satkerOptions.find(
				(s) => s.level === 'satker' && s.parent_id === scope
			);
			if (anak) return anak.id;
			if (satkerOptions.some((s) => s.id === scope)) return scope;
		}
		return (
			satkerOptions.find((s) => s.level === 'satker')?.id ??
			satkerOptions[0]?.id ??
			''
		);
	}

	async function bukaTambah() {
		form = kosong();
		selectedRoles = ['personel'];
		formTerbuka = true;
		if (!satkerList.length) {
			try {
				await muatPilihan();
			} catch (err) {
				error = err instanceof ApiError ? err.message : 'Gagal memuat pilihan satker';
			}
		}
		if (!form.satker_id) form.satker_id = satkerAwal();
		await muatKandidatAtasan(form.satker_id);
	}

	function bukaEdit(row: Personel) {
		form = {
			id: row.id,
			nrp: row.nrp,
			nama: row.nama,
			pangkat: row.pangkat,
			jabatan: row.jabatan,
			satker_id: row.satker_id,
			atasan_id: row.atasan_id ?? '',
			phone: row.phone ?? '',
			password: '',
			is_active: row.is_active,
			sedang_pendidikan: row.sedang_pendidikan ?? false
		};
		selectedRoles = row.roles.map((r) => r.role);
		formTerbuka = true;
		void muatKandidatAtasan(row.satker_id);
	}

	async function simpan() {
		error = null;
		info = null;
		try {
			const roles: RoleScope[] = selectedRoles.map((role) => ({
				role,
				scope_satker_id: scopeUntuk(role),
				scope_satker_nama: null,
				scope_level: null
			}));
			if (
				selectedRoles.some(
					(role) =>
						!['personel', 'atasan', 'pimpinan'].includes(role) && !scopeUntuk(role)
				)
			) {
				throw new Error('Cakupan role tidak valid untuk satker yang dipilih.');
			}
			const body = {
				nama: form.nama,
				pangkat: form.pangkat,
				jabatan: form.jabatan,
				...(form.id ? {} : { satker_id: form.satker_id }),
				atasan_id: form.atasan_id || null,
				hapus_atasan: Boolean(form.id) && !form.atasan_id,
				phone: form.phone || null,
				is_active: form.is_active,
				sedang_pendidikan: form.sedang_pendidikan
			};
			if (form.id) {
				await api(`/personel/${form.id}`, { method: 'PATCH', body });
				await api(`/personel/${form.id}/roles`, {
					method: 'POST',
					body: { roles: roles.map(({ role, scope_satker_id }) => ({ role, scope_satker_id })) }
				});
				info = `Personel ${form.nama} diperbarui.`;
			} else {
				await api('/personel', {
					method: 'POST',
					body: {
						...body,
						nrp: form.nrp,
						password: form.password || undefined,
						roles: roles.map(({ role, scope_satker_id }) => ({ role, scope_satker_id }))
					}
				});
				info = `Personel ${form.nama} ditambahkan.`;
			}
			formTerbuka = false;
			await muat(1);
			await muatPilihan();
		} catch (err) {
			error = err instanceof ApiError || err instanceof Error ? err.message : 'Gagal menyimpan personel';
		}
	}

	async function hapusPersonel() {
		const target = hapusTarget;
		if (!target) return;
		menghapus = true;
		error = null;
		info = null;
		try {
			await api(`/personel/${target.id}`, { method: 'DELETE' });
			info = `Personel ${target.nama} dihapus.`;
			hapusTarget = null;
			const halaman = data.length === 1 && meta.page > 1 ? meta.page - 1 : meta.page;
			await muat(halaman);
			void muatPilihan().catch(() => {});
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal menghapus personel';
		} finally {
			menghapus = false;
		}
	}

	async function toggleAktif(row: Personel) {
		try {
			await api(`/personel/${row.id}`, {
				method: 'PATCH',
				body: { is_active: !row.is_active }
			});
			await muat(meta.page);
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal mengubah status';
		}
	}

	async function simpanReset() {
		if (!resetTarget) return;
		try {
			const hasil = await api<{ password_sementara?: string; message: string }>(
				`/personel/${resetTarget.id}/reset-password`,
				{ method: 'POST', body: { password: resetPassword || null } }
			);
			info = hasil.password_sementara
				? `Password sementara: ${hasil.password_sementara}`
				: hasil.message;
			resetTarget = null;
			resetPassword = '';
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal mereset password';
		}
	}

	function bersihkanUrlFoto() {
		for (const url of Object.values(urlFoto)) URL.revokeObjectURL(url);
		urlFoto = {};
	}

	function bersihkanUrlWajahTabel() {
		tokenWajahTabel += 1;
		for (const url of Object.values(urlWajahTabel)) URL.revokeObjectURL(url);
		urlWajahTabel = {};
	}

	async function muatUrlWajahTabel(rows: Personel[]) {
		const token = ++tokenWajahTabel;
		const perlu = rows.filter((row) => row.foto_wajah_url);
		if (!perlu.length) return;

		const hasil: Record<string, string> = {};
		await Promise.all(
			perlu.map(async (row) => {
				try {
					hasil[row.id] = await apiBlobUrl(row.foto_wajah_url!);
				} catch {
					// Thumbnail gagal dimuat; tabel tetap menampilkan placeholder.
				}
			})
		);

		if (token !== tokenWajahTabel) {
			for (const url of Object.values(hasil)) URL.revokeObjectURL(url);
			return;
		}
		urlWajahTabel = hasil;
	}

	async function siapkanUrlFoto() {
		bersihkanUrlFoto();
		const hasil: Record<string, string> = {};
		await Promise.all(
			fotoWajah.map(async (item) => {
				try {
					hasil[item.id] = await apiBlobUrl(item.foto_url);
				} catch {
					// Thumbnail gagal dimuat; kartu tetap tampil dengan placeholder.
				}
			})
		);
		urlFoto = hasil;
	}

	async function muatFotoWajah() {
		const target = fotoTarget;
		if (!target) return;
		memuatFoto = true;
		errorFoto = null;
		try {
			const hasil = await api<FotoWajah[]>(`/personel/${target.id}/foto-wajah`);
			if (fotoTarget?.id !== target.id) return;
			fotoWajah = hasil;
			await siapkanUrlFoto();
		} catch (err) {
			if (fotoTarget?.id !== target.id) return;
			fotoWajah = [];
			bersihkanUrlFoto();
			errorFoto = err instanceof ApiError ? err.message : 'Gagal memuat foto wajah';
		} finally {
			if (fotoTarget?.id === target.id) memuatFoto = false;
		}
	}

	async function bukaFoto(row: Personel) {
		fotoTarget = row;
		fotoWajah = [];
		bersihkanUrlFoto();
		berkasFoto = null;
		errorFoto = null;
		fotoTerbuka = true;
		await muatFotoWajah();
	}

	function tutupFoto() {
		fotoTerbuka = false;
		fotoTarget = null;
		fotoWajah = [];
		berkasFoto = null;
		errorFoto = null;
		bersihkanUrlFoto();
	}

	async function segarkanSesiSendiri(targetId: string) {
		if (session.user?.id !== targetId) return;
		try {
			session.user = await api<Pengguna>('/auth/me');
		} catch {
			// Avatar tetap dimuat ulang dengan data sesi terakhir.
		}
		segarkanAvatar();
	}

	async function unggahFoto() {
		const target = fotoTarget;
		if (!target) return;
		if (!berkasFoto?.length) {
			errorFoto = 'Pilih minimal satu foto wajah.';
			return;
		}
		mengunggahFoto = true;
		errorFoto = null;
		try {
			const data = new FormData();
			for (const file of berkasFoto) data.append('foto', file);
			const hasil = await api<FotoWajah[]>(`/personel/${target.id}/foto-wajah`, {
				method: 'POST',
				body: data
			});
			if (fotoTarget?.id !== target.id) return;
			fotoWajah = hasil;
			await siapkanUrlFoto();
			if (inputFoto) inputFoto.value = '';
			berkasFoto = null;
			info = `Foto wajah ${target.nama} diperbarui.`;
			await muat(meta.page);
			await segarkanSesiSendiri(target.id);
		} catch (err) {
			errorFoto = err instanceof ApiError ? err.message : 'Gagal mengunggah foto wajah';
		} finally {
			mengunggahFoto = false;
		}
	}

	async function hapusFotoWajah(item: FotoWajah) {
		const target = fotoTarget;
		if (!target) return;
		if (!confirm('Hapus foto wajah ini?')) return;
		errorFoto = null;
		try {
			await api(`/personel/${target.id}/foto-wajah/${item.id}`, { method: 'DELETE' });
			info = 'Foto wajah dihapus.';
			await muatFotoWajah();
			await muat(meta.page);
			await segarkanSesiSendiri(target.id);
		} catch (err) {
			errorFoto = err instanceof ApiError ? err.message : 'Gagal menghapus foto wajah';
		}
	}

	function waktuFoto(nilai: string) {
		return new Date(nilai).toLocaleString('id-ID', {
			day: '2-digit',
			month: 'short',
			year: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	onDestroy(() => {
		bersihkanUrlFoto();
		bersihkanUrlWajahTabel();
	});

	onMount(async () => {
		let galatPilihan: string | null = null;
		try {
			await muatPilihan();
		} catch (err) {
			galatPilihan = err instanceof ApiError ? err.message : 'Gagal memuat pilihan satker';
		}
		await muat(1);
		if (galatPilihan) error = galatPilihan;
	});
</script>

<svelte:head><title>Data Personel — Penilaian Kinerja</title></svelte:head>

<div class="space-y-4">
	<div class="card flex flex-wrap items-end justify-between gap-3 p-4">
		<div>
			<h2 class="text-sm font-semibold text-slate-800">Data Personel</h2>
			<p class="mt-1 text-xs text-slate-500">
				Kelola data, atasan langsung, role, dan status akun dalam cakupan Anda.
			</p>
		</div>
		{#if admin}
			<button class="btn btn-primary" onclick={bukaTambah}>
				<Icon name="plus" size={16} /> Tambah Personel
			</button>
		{/if}
	</div>

	{#if info}<p class="rounded-lg bg-emerald-50 px-4 py-2 text-sm text-emerald-700 ring-1 ring-emerald-200">{info}</p>{/if}
	{#if error}<p class="rounded-lg bg-rose-50 px-4 py-2 text-sm text-rose-700 ring-1 ring-rose-200">{error}</p>{/if}

	<div class="card overflow-hidden">
		<div class="flex flex-wrap items-end justify-between gap-2 border-b border-slate-200 px-4 py-3">
			<div class="flex flex-wrap items-end gap-2">
				<div class="min-w-56">
					<label class="label" for="cari">Cari</label>
					<input id="cari" class="input" placeholder="Nama / NRP" bind:value={cari} onkeydown={(e) => e.key === 'Enter' && muat(1)} />
				</div>
				<FilterWilayah
					satkerList={satkerList}
					bind:poldaId={poldaId}
					bind:polresId={polresId}
					idPrefix="personel"
					onchange={() => {
						filterSatker = '';
						void muat(1);
					}}
				/>
				<div class="min-w-56">
					<label class="label" for="fsatker">Satker (termasuk turunan)</label>
					<select id="fsatker" class="input" bind:value={filterSatker} onchange={() => muat(1)}>
						<option value="">{labelFilterSatker}</option>
						{#each opsiFilterSatker as s (s.id)}<option value={s.id}>{s.nama}</option>{/each}
					</select>
				</div>
				<div class="min-w-52">
					<label class="label" for="fpangkat">Pangkat</label>
					<select id="fpangkat" class="input" bind:value={filterPangkat} onchange={() => muat(1)}>
						<option value="">Semua Pangkat</option>
						<optgroup label="Polri">
							{#each PANGKAT_POLRI as p}<option value={p.value}>{p.label}</option>{/each}
						</optgroup>
						<optgroup label="ASN (PNS)">
							{#each PANGKAT_ASN as p}<option value={p.value}>{p.label}</option>{/each}
						</optgroup>
						<optgroup label="PPPK">
							{#each PANGKAT_PPPK as p}<option value={p.value}>{p.label}</option>{/each}
						</optgroup>
					</select>
				</div>
				<div class="min-w-56">
					<label class="label" for="urut">Urutkan</label>
					<select id="urut" class="input" bind:value={urutPersonel} onchange={() => muat(1)}>
						<option value="pangkat_desc">Pangkat tertinggi–terendah</option>
						<option value="nama">Nama A–Z</option>
						<option value="foto">Foto: sudah upload</option>
						<option value="siap_verifikasi">Siap face verifikasi lebih dulu</option>
					</select>
				</div>
				<button class="btn btn-ghost border border-slate-300" onclick={() => muat(1)}>
					<Icon name="search" size={16} />
				</button>
			</div>
			<span class="text-xs text-slate-500">{meta.total} personel</span>
		</div>

		<div class="overflow-x-auto">
			<table class="w-full">
				<thead class="bg-slate-50">
					<tr>
						<th class="th">NRP</th>
						<th class="th">Nama</th>
						<th class="th">Foto Wajah</th>
						<th class="th">Pangkat</th>
						<th class="th">Jabatan / Unit</th>
						<th class="th">Satker</th>
						<th class="th">Atasan</th>
						<th class="th">Role</th>
						<th class="th">Status</th>
						<th class="th no-print">Aksi</th>
					</tr>
				</thead>
				<tbody class="divide-y divide-slate-100">
					{#each data as row}
						<tr class="hover:bg-slate-50/70">
							<td class="td text-slate-600">{row.nrp}</td>
							<td class="td font-medium text-slate-800">{row.nama}</td>
							<td class="td">
								<div class="flex items-center gap-2">
									{#if urlWajahTabel[row.id]}
										<img
											src={urlWajahTabel[row.id]}
											alt={`Foto wajah ${row.nama}`}
											class="h-10 w-10 shrink-0 rounded-full object-cover ring-1 ring-slate-200"
											loading="lazy"
										/>
									{:else}
										<span
											class="flex h-10 w-10 shrink-0 items-center justify-center rounded-full bg-slate-100 text-slate-400 ring-1 ring-slate-200"
											title={row.foto_wajah_url ? 'Memuat foto wajah…' : 'Belum ada foto wajah'}
										>
											<Icon name="image" size={14} />
										</span>
									{/if}
									<div class="flex min-w-0 flex-col items-start gap-1">
										<Badge tone={TONE_FACE[row.face_status] ?? 'slate'}>
											{LABEL_FACE[row.face_status] ?? 'Belum ada foto'}
										</Badge>
										{#if row.face_status === 'ditolak' && row.face_status_alasan}
											<span
												class="max-w-40 truncate text-[10px] text-rose-600"
												title={row.face_status_alasan}
											>
												{row.face_status_alasan}
											</span>
										{/if}
									</div>
								</div>
							</td>
							<td class="td text-slate-600">{row.pangkat}</td>
							<td class="td text-slate-600">
								{row.jabatan}{row.unit ? ` · ${row.unit}` : ''}
							</td>
							<td class="td text-slate-600">{row.satker_nama}</td>
							<td class="td text-slate-600">{row.atasan_nama ?? '-'}</td>
							<td class="td max-w-56 text-xs text-slate-600">{roleBadge(row)}</td>
							<td class="td">
								<div class="flex flex-wrap gap-1">
									<Badge tone={row.is_active ? 'green' : 'slate'}>{row.is_active ? 'Aktif' : 'Nonaktif'}</Badge>
									{#if row.sedang_pendidikan}<Badge tone="blue">Pendidikan</Badge>{/if}
								</div>
							</td>
							<td class="td no-print">
								{#if admin}
									<div class="flex flex-wrap gap-1">
										<button class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs" onclick={() => bukaEdit(row)}>Edit</button>
										<button class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs" title="Foto wajah" onclick={() => bukaFoto(row)}>
											<Icon name="image" size={14} /> Foto
										</button>
										<button class="btn btn-ghost px-2 py-1 text-xs" onclick={() => { resetTarget = row; resetPassword = ''; }}>Reset</button>
										<button class="btn btn-ghost px-2 py-1 text-xs {row.is_active ? 'text-rose-600' : 'text-emerald-600'}" onclick={() => toggleAktif(row)}>
											{row.is_active ? 'Nonaktifkan' : 'Aktifkan'}
										</button>
										<button class="btn btn-ghost px-2 py-1 text-xs text-rose-700" onclick={() => (hapusTarget = row)}>Hapus</button>
									</div>
								{/if}
							</td>
						</tr>
					{:else}
						<tr><td class="td text-center text-slate-500" colspan="10">{memuat ? 'Memuat…' : 'Tidak ada data.'}</td></tr>
					{/each}
				</tbody>
			</table>
		</div>

		<Pagination
			page={meta.page}
			bind:perPage={meta.per_page}
			total={meta.total}
			label="personel"
			onchange={(p) => muat(p)}
		/>
	</div>
</div>

<Modal open={formTerbuka} title={form.id ? 'Edit Personel' : 'Tambah Personel'} lebar="max-w-3xl" onclose={() => (formTerbuka = false)}>
	<div class="grid gap-3 sm:grid-cols-2">
		<div><label class="label" for="nrp">NRP</label><input id="nrp" class="input" bind:value={form.nrp} disabled={Boolean(form.id)} /></div>
		<div><label class="label" for="nama">Nama</label><input id="nama" class="input" bind:value={form.nama} /></div>
		<div>
			<label class="label" for="pangkat">Pangkat</label>
			<Combobox id="pangkat" bind:value={form.pangkat} options={opsiPangkat} placeholder="Pilih pangkat" />
		</div>
		<div><label class="label" for="jabatan">Jabatan</label><input id="jabatan" class="input" bind:value={form.jabatan} /></div>
		<div>
			<label class="label" for="psatker">Satker</label>
			<Combobox
				id="psatker"
				bind:value={form.satker_id}
				options={opsiSatker}
				placeholder="Pilih satker"
				disabled={Boolean(form.id)}
				onchange={() => {
					form.atasan_id = '';
					void muatKandidatAtasan(form.satker_id);
				}}
			/>
			{#if form.id}
				<p class="mt-1 text-[11px] text-slate-500">
					Pindah satker melalui menu <strong>Mutasi Personel</strong>.
				</p>
			{/if}
		</div>
		<div>
			<label class="label" for="patasan">Atasan Langsung</label>
			<Combobox
				id="patasan"
				bind:value={form.atasan_id}
				options={opsiAtasan}
				placeholder="Pilih atasan langsung"
				labelKosong="Belum ditetapkan"
			/>
			<p class="mt-1 text-[11px] text-slate-500">
				Hanya akun dengan peran <strong>Atasan</strong> atau <strong>Pimpinan</strong> pada satker
				yang sama.
			</p>
		</div>
		<div><label class="label" for="phone">Telepon</label><input id="phone" class="input" bind:value={form.phone} /></div>
		{#if !form.id}
			<div><label class="label" for="pass">Password Awal (opsional)</label><input id="pass" class="input" placeholder="Default: Polri#2026" bind:value={form.password} /></div>
		{/if}
		<div class="sm:col-span-2">
			<span class="label">Role & Cakupan</span>
			{#if !satkerTerpilih}
				<p class="rounded-lg bg-amber-50 px-3 py-2 text-xs text-amber-700 ring-1 ring-amber-200">
					{satkerOptions.length === 0
						? 'Belum ada satker aktif dalam cakupan Anda. Hubungi Admin Polda untuk melengkapi data satker.'
						: 'Pilih satker terlebih dahulu untuk menampilkan pilihan role.'}
				</p>
			{:else}
				<div class="grid gap-2 rounded-lg border border-slate-200 p-3 sm:grid-cols-2">
					{#each rolePilihan as role}
						<label class="flex items-start gap-2 text-xs text-slate-700">
							<input type="checkbox" checked={selectedRoles.includes(role)} onchange={() => selectedRoles = selectedRoles.includes(role) ? selectedRoles.filter((r) => r !== role) : [...selectedRoles, role]} />
							<span>
								{ROLE_LABEL[role]}
								{#if labelScope(role)}<span class="block text-[11px] text-slate-500">{labelScope(role)}</span>{/if}
							</span>
						</label>
					{/each}
				</div>
			{/if}
			<p class="mt-2 text-[11px] text-slate-500">
				Peran admin (Admin Polda/Polres/Satker) tidak dapat diberikan dari halaman ini;
				hubungi Admin Polda bila diperlukan.
			</p>
		</div>
	</div>
	<div class="mt-4 flex items-center justify-between gap-2">
		<div class="flex flex-wrap items-center gap-4 text-xs text-slate-600">
			<label class="flex items-center gap-2">
				<input type="checkbox" bind:checked={form.is_active} /> Akun aktif
			</label>
			<label class="flex items-center gap-2" title="Membuka status absensi Pendidikan di aplikasi personel">
				<input type="checkbox" bind:checked={form.sedang_pendidikan} /> Sedang pendidikan
			</label>
		</div>
		<div class="flex gap-2">
			<button class="btn btn-ghost" onclick={() => (formTerbuka = false)}>Batal</button>
			<button class="btn btn-primary" disabled={!satkerTerpilih} onclick={simpan}>Simpan</button>
		</div>
	</div>
</Modal>

<Modal open={!!resetTarget} title="Reset Password" onclose={() => (resetTarget = null)}>
	{#if resetTarget}
		<div class="space-y-3 text-sm">
			<p class="text-slate-600">Reset password untuk <strong>{resetTarget.nama}</strong>?</p>
			<div>
				<label class="label" for="resetpass">Password Baru (opsional)</label>
				<input id="resetpass" class="input" placeholder="Kosongkan untuk Polri#2026" bind:value={resetPassword} />
			</div>
			<p class="text-xs text-slate-500">Personel wajib mengganti password saat login berikutnya.</p>
			<div class="flex justify-end gap-2">
				<button class="btn btn-ghost" onclick={() => (resetTarget = null)}>Batal</button>
				<button class="btn btn-gold" onclick={simpanReset}>Reset</button>
			</div>
		</div>
	{/if}
</Modal>

<Modal open={!!hapusTarget} title="Hapus Personel" onclose={() => { if (!menghapus) hapusTarget = null; }}>
	{#if hapusTarget}
		<div class="space-y-4 text-sm">
			<p class="text-slate-600">
				Hapus data personel <strong>{hapusTarget.nama}</strong> (NRP {hapusTarget.nrp})?
			</p>
			<p class="rounded-lg bg-rose-50 px-3 py-2 text-xs text-rose-700 ring-1 ring-rose-200">
				Personel akan hilang dari daftar dan tidak dapat login lagi. Riwayat absensi dan
				data lain tetap tersimpan.
			</p>
			<div class="flex justify-end gap-2">
				<button class="btn btn-ghost" disabled={menghapus} onclick={() => (hapusTarget = null)}>Batal</button>
				<button
					class="btn bg-rose-600 text-white hover:bg-rose-700"
					disabled={menghapus}
					onclick={hapusPersonel}
				>
					{menghapus ? 'Menghapus…' : 'Hapus'}
				</button>
			</div>
		</div>
	{/if}
</Modal>

<Modal
	open={fotoTerbuka}
	title={`Foto Wajah — ${fotoTarget?.nama ?? ''}`}
	lebar="max-w-4xl"
	onclose={tutupFoto}
>
	<div class="space-y-4 text-sm">
		<div class="rounded-lg bg-slate-50 px-3 py-2 text-xs leading-relaxed text-slate-600">
			Unggah beberapa foto wajah personel untuk kebutuhan pencocokan wajah (face
			classification) pada tahap berikutnya. Format JPG/PNG, maksimal 5 MB per foto,
			maksimal 20 foto per personel. Foto pertama yang diunggah dipakai sebagai foto
			profil/avatar personel.
		</div>

		<div class="flex flex-wrap items-center gap-2">
			<input
				bind:this={inputFoto}
				type="file"
				accept="image/jpeg,image/png"
				multiple
				class="block w-full max-w-md text-xs text-slate-500 file:mr-3 file:rounded-lg file:border-0 file:bg-navy-800 file:px-3 file:py-1.5 file:text-xs file:font-medium file:text-white hover:file:bg-navy-700"
				onchange={(e) => (berkasFoto = e.currentTarget.files)}
			/>
			<button
				class="btn btn-primary"
				disabled={mengunggahFoto || !berkasFoto?.length}
				onclick={unggahFoto}
			>
				<Icon name="upload" size={16} />
				{mengunggahFoto ? 'Mengunggah…' : 'Unggah Foto'}
			</button>
			<span class="text-xs text-slate-500">{fotoWajah.length} / 20 foto</span>
		</div>

		{#if berkasFoto?.length}
			<p class="text-xs text-slate-500">
				{berkasFoto.length} berkas dipilih. Maksimal 10 berkas per unggahan.
			</p>
		{/if}

		{#if errorFoto}
			<div class="rounded-lg bg-rose-50 px-3 py-2 text-xs text-rose-700 ring-1 ring-rose-200">
				{errorFoto}
			</div>
		{/if}

		{#if memuatFoto}
			<p class="rounded-lg bg-slate-50 px-3 py-6 text-center text-xs text-slate-500">
				Memuat foto wajah…
			</p>
		{:else if fotoWajah.length === 0}
			<div
				class="rounded-lg border border-dashed border-slate-300 px-3 py-8 text-center text-xs text-slate-500"
			>
				Belum ada foto wajah untuk personel ini.
			</div>
		{:else}
			<div class="grid grid-cols-2 gap-3 sm:grid-cols-3 md:grid-cols-4">
				{#each fotoWajah as item (item.id)}
					<div class="overflow-hidden rounded-xl border border-slate-200 bg-white">
						<div class="aspect-square bg-slate-100">
							{#if urlFoto[item.id]}
								<img
									src={urlFoto[item.id]}
									alt={`Foto wajah ${fotoTarget?.nama ?? ''}`}
									class="h-full w-full object-cover"
								/>
							{:else}
								<div
									class="flex h-full items-center justify-center text-[11px] text-slate-400"
								>
									Memuat…
								</div>
							{/if}
						</div>
						<div class="flex items-center justify-between gap-1 px-2 py-1.5">
							<span class="text-[10px] text-slate-500">{waktuFoto(item.created_at)}</span>
							<button
								class="text-[11px] font-medium text-rose-600 hover:underline"
								onclick={() => hapusFotoWajah(item)}
							>
								Hapus
							</button>
						</div>
					</div>
				{/each}
			</div>
		{/if}

		<div class="flex justify-end">
			<button class="btn btn-ghost" onclick={tutupFoto}>Tutup</button>
		</div>
	</div>
</Modal>
