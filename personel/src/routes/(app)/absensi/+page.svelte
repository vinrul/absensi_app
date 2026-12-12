<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import Icon from '#lib/components/Icon.svelte';
	import Peta from '#lib/components/Peta.svelte';
	import Pesan from '#lib/components/Pesan.svelte';
	import PemindaiQr from '#lib/components/PemindaiQr.svelte';
	import {
		LABEL_STATUS_KEHADIRAN,
		meter,
		warnaStatus
	} from '#lib/format';
	import { ambilLokasi, fotoKeBase64, jarakMeter, type Posisi } from '#lib/lokasi';
	import { bacaAntreanAbsensi, sinkronkanAntrean, tambahAntreanAbsensi } from '#lib/offline';
	import { susunKodeQr, uraiKodeQr, type JenisKodeQr, type KodeQr } from '#lib/qr';
	import { session } from '#lib/stores/session.svelte';
	import type {
		Absensi,
		AbsensiAntrean,
		AbsensiHariIni,
		AbsensiRequest,
		AbsensiResponse,
		JenisAbsen,
		KonteksAbsensi,
		StatusKehadiran,
		TitikApel,
		TitikDinas,
		TitikTerdekatResponse
	} from '#lib/types';

	const OPSI_STATUS: { nilai: StatusKehadiran; label: string; ikon: string; ket?: string }[] = [
		{ nilai: 'dinas_kantor', label: 'Dinas Kantor', ikon: 'home' },
		{ nilai: 'dinas_luar', label: 'Dinas Luar', ikon: 'pin' },
		{ nilai: 'ph', label: 'PH', ikon: 'user', ket: 'Perintah Hadir' },
		{ nilai: 'piket', label: 'Piket / Shift', ikon: 'lock' },
		{ nilai: 'cuti', label: 'Cuti', ikon: 'calendar' },
		{ nilai: 'izin', label: 'Izin', ikon: 'file' },
		{ nilai: 'sakit', label: 'Sakit', ikon: 'shield' },
		{ nilai: 'tanpa_keterangan', label: 'Tanpa Keterangan', ikon: 'alert' }
	];

	let tahap = $state<'awal' | 'status' | 'scan' | 'lokasi' | 'foto'>('awal');
	let jenis = $state<JenisAbsen>('masuk');
	let checkoutTerkunci = $state(false);
	let statusPilihan = $state<StatusKehadiran | null>(null);
	let posisi = $state<Posisi | null>(null);
	let mengambilLokasi = $state(false);
	let titik = $state<TitikTerdekatResponse | null>(null);
	let galatLokasi = $state<string | null>(null);
	let fotoBase64 = $state<string | null>(null);
	let pratinjauFoto = $state<string | null>(null);
	let namaFoto = $state<string | null>(null);
	let memproses = $state(false);
	let memulai = $state(false);
	let pesan = $state<string | null>(null);
	let galat = $state<string | null>(null);
	let absensiHariIni = $state<AbsensiHariIni | null>(null);
	let konteks = $state<KonteksAbsensi | null>(null);
	let statusServerOffline = $state(false);
	let offline = $state(false);
	let gagalOnline = $state(false);
	let antrean = $state<AbsensiAntrean[]>([]);
	let riwayat = $state<Absensi[]>([]);
	let permintaanTersimpan = $state<AbsensiRequest | null>(null);
	let kodeTitik = $state<string | null>(null);
	let kodeApel = $state<string | null>(null);
	let titikApel = $state<TitikApel | null>(null);
	let apelKodeOffline = $state(false);
	let memuatApel = $state(false);
	let pindaiTerbuka = $state(false);
	let galatQr = $state<string | null>(null);
	let kodeManual = $state('');
	let jenisKodeManual = $state<JenisKodeQr>('titik');
	let permintaanApel = 0;

	const titikTerdekat = $derived(
		(titik?.titik ?? []).reduce<TitikDinas | null>(
			(terkecil, item) =>
				terkecil === null || (item.jarak_m ?? Infinity) < (terkecil.jarak_m ?? Infinity)
					? item
					: terkecil,
			null
		)
	);
	const jarakApel = $derived(
		posisi && titikApel
			? jarakMeter(posisi.latitude, posisi.longitude, titikApel.latitude, titikApel.longitude)
			: null
	);
	const apelDalamRadius = $derived(
		jarakApel !== null && titikApel !== null && jarakApel <= titikApel.radius_m
	);
	const dalamRadiusTitik = $derived(titik?.terdekat.dalam_radius === true);
	const dalamRadius = $derived(
		kodeApel !== null ? apelKodeOffline || apelDalamRadius : dalamRadiusTitik
	);
	const radiusTerverifikasi = $derived(
		statusPilihan === 'dinas_kantor' && kodeApel !== null
			? apelKodeOffline || apelDalamRadius
			: dalamRadiusTitik
	);
	const kodeQr = $derived(kodeApel ?? kodeTitik);
	const jenisQr = $derived<JenisKodeQr | null>(
		kodeApel !== null ? 'apel' : kodeTitik !== null ? 'titik' : null
	);
	const titikQr = $derived(
		kodeTitik === null
			? null
			: ((titik?.titik ?? []).find((item) => item.kode === kodeTitik) ?? null)
	);
	const qrValid = $derived(
		jenisQr === 'apel'
			? titikApel !== null || apelKodeOffline
			: jenisQr === 'titik'
				? titikTerdekat === null ||
					!titikTerdekat.kode ||
					titikTerdekat.kode === kodeTitik
				: false
	);
	const titikAktif = $derived<TitikDinas | null>(
		titikApel
			? {
					id: titikApel.id,
					nama: titikApel.nama,
					jenis: 'kantor',
					latitude: titikApel.latitude,
					longitude: titikApel.longitude,
					radius_m: titikApel.radius_m,
					jarak_m: jarakApel,
					is_active: titikApel.is_active,
					kode: titikApel.kode
				}
			: titikTerdekat
	);
	const butuhRadius = $derived(
		statusPilihan === 'dinas_kantor' || statusPilihan === 'piket'
	);
	const butuhLokasi = $derived(
		statusPilihan === null || !['cuti', 'izin', 'sakit'].includes(statusPilihan)
	);
	const perluQr = $derived(
		statusPilihan === 'dinas_kantor' && !offline && !statusServerOffline
	);
	const qrTidakCocok = $derived(
		jenisQr === 'titik' &&
			kodeTitik !== null &&
			titikTerdekat?.kode !== undefined &&
			titikTerdekat.kode !== kodeTitik
	);
	const bolehLanjutLokasi = $derived(
		!mengambilLokasi &&
			(posisi !== null || !butuhLokasi) &&
			(!butuhRadius || radiusTerverifikasi || offline || statusServerOffline) &&
			(!perluQr || qrValid)
	);
	const wajibSelfie = $derived(
		statusPilihan !== null && !['cuti', 'izin', 'sakit'].includes(statusPilihan)
	);
	const bolehKirim = $derived(
		statusPilihan !== null &&
			(posisi !== null || !butuhLokasi) &&
			!(butuhRadius && !radiusTerverifikasi && !offline && !statusServerOffline) &&
			(!perluQr || qrValid) &&
			(!wajibSelfie || fotoBase64 !== null)
	);

	async function muatAwal() {
		const user = session.user;
		if (!user) return;
		antrean = bacaAntreanAbsensi(user.id);
		try {
			absensiHariIni = await api<AbsensiHariIni>('/absensi/hari-ini');
			statusServerOffline = false;
		} catch {
			absensiHariIni = null;
			statusServerOffline = true;
		}
		try {
			konteks = await api<KonteksAbsensi>('/absensi/konteks');
		} catch {
			konteks = null;
		}
		try {
			riwayat = await api<Absensi[]>('/absensi/saya');
		} catch {
			riwayat = [];
		}
	}

	async function perbaruiLokasi() {
		mengambilLokasi = true;
		galatLokasi = null;
		try {
			posisi = await ambilLokasi();
			try {
				titik = await api<TitikTerdekatResponse>(
					`/absensi/titik-terdekat?latitude=${posisi.latitude}&longitude=${posisi.longitude}&akurasi_m=${posisi.akurasi ?? 0}`
				);
			} catch {
				titik = null;
			}
		} catch (err) {
			galatLokasi = err instanceof Error ? err.message : 'Gagal mengambil lokasi.';
		} finally {
			mengambilLokasi = false;
		}
	}

	async function mulai() {
		if (memulai) return;
		memulai = true;
		pesan = null;
		galat = null;
		gagalOnline = false;
		hapusFoto();
		bersihkanQr();
		posisi = null;
		titik = null;
		galatLokasi = null;
		statusPilihan = null;
		checkoutTerkunci = false;
		try {
			await muatAwal();
			offline = statusServerOffline;

			if (!statusServerOffline) {
				if (konteks) {
					if (konteks.aksi === 'selesai') {
						galat = konteks.catatan ?? 'Absensi hari ini sudah lengkap.';
						return;
					}
					if (konteks.aksi === 'checkout' && konteks.status_terkunci) {
						jenis = 'pulang';
						checkoutTerkunci = true;
						statusPilihan = konteks.status_terkunci;
						if (statusPilihan === 'dinas_kantor') {
							tahap = 'scan';
						} else {
							tahap = 'lokasi';
							void perbaruiLokasi();
						}
						return;
					}
				} else if (absensiHariIni?.masuk) {
					if (absensiHariIni.pulang) {
						galat = 'Absensi hari ini sudah lengkap (masuk dan pulang).';
						return;
					}
					const statusMasuk = absensiHariIni.masuk.status_kehadiran;
					if (['dinas_kantor', 'dinas_luar', 'piket', 'operasi'].includes(statusMasuk)) {
						jenis = 'pulang';
						checkoutTerkunci = true;
						statusPilihan = statusMasuk;
						if (statusMasuk === 'dinas_kantor') {
							tahap = 'scan';
						} else {
							tahap = 'lokasi';
							void perbaruiLokasi();
						}
						return;
					}
					galat = 'Absensi hari ini sudah tercatat.';
					return;
				}
			}

			jenis = 'masuk';
			tahap = 'status';
		} finally {
			memulai = false;
		}
	}

	function kembali() {
		galat = null;
		if (tahap === 'status') {
			tahap = 'awal';
		} else if (tahap === 'scan') {
			tahap = checkoutTerkunci ? 'awal' : 'status';
		} else if (tahap === 'lokasi') {
			if (perluQr) tahap = 'scan';
			else tahap = checkoutTerkunci ? 'awal' : 'status';
		} else if (tahap === 'foto') {
			tahap = 'lokasi';
		} else {
			tahap = 'awal';
		}
	}

	function bersihkanQr() {
		permintaanApel += 1;
		kodeTitik = null;
		kodeApel = null;
		titikApel = null;
		apelKodeOffline = false;
		memuatApel = false;
		galatQr = null;
		kodeManual = '';
		jenisKodeManual = 'titik';
		pindaiTerbuka = false;
	}

	function bukaPindai() {
		galatQr = null;
		pindaiTerbuka = true;
	}

	function tutupPindai() {
		pindaiTerbuka = false;
	}

	async function terapkanQr(hasil: KodeQr) {
		pindaiTerbuka = false;
		permintaanApel += 1;
		const token = permintaanApel;
		kodeTitik = null;
		kodeApel = null;
		titikApel = null;
		apelKodeOffline = false;
		memuatApel = false;
		galatQr = null;

		if (hasil.jenis === 'apel' && jenis === 'pulang') {
			galatQr = 'QR titik apel hanya untuk check-in. Check-out dilakukan di titik dinas.';
			return;
		}

		if (hasil.jenis === 'titik') {
			kodeTitik = hasil.kode;
			const terdekat = titikTerdekat;
			if (terdekat?.kode && terdekat.kode !== hasil.kode) {
				kodeTitik = null;
				galatQr = `QR bukan untuk titik dinas terdekat (${terdekat.nama}). Pindai QR yang terpasang di titik ini.`;
				return;
			}
			pesan = 'QR titik dinas terbaca.';
			return;
		}

		kodeApel = hasil.kode;
		memuatApel = true;
		try {
			const apel = await api<TitikApel>(`/titik-apel/kode/${hasil.kode}`);
			if (token !== permintaanApel) return;
			titikApel = apel;
			pesan = `QR titik apel ${apel.nama} terbaca.`;
		} catch (err) {
			if (token !== permintaanApel) return;
			if (err instanceof ApiError && err.status === 0) {
				apelKodeOffline = true;
				pesan = 'QR titik apel terbaca. Titik akan divalidasi server saat terhubung.';
			} else {
				kodeApel = null;
				galatQr =
					err instanceof ApiError
						? err.message
						: 'QR titik apel tidak dapat diverifikasi. Coba lagi.';
			}
		} finally {
			if (token === permintaanApel) memuatApel = false;
		}
	}

	function prosesIsiQr(isi: string) {
		pindaiTerbuka = false;
		const hasil = uraiKodeQr(isi);
		if (!hasil) {
			kodeTitik = null;
			kodeApel = null;
			titikApel = null;
			apelKodeOffline = false;
			galatQr = 'QR tidak dikenali. Pindai QR resmi titik dinas atau titik apel SIAP Bali.';
			return;
		}
		void terapkanQr(hasil);
	}

	function terapkanKodeManual() {
		const hasil = susunKodeQr(jenisKodeManual, kodeManual);
		if (!hasil) {
			galatQr = 'Kode QR harus 12 karakter heksadesimal (0-9, A-F).';
			return;
		}
		void terapkanQr(hasil);
	}

	function selesaikanAlur() {
		hapusFoto();
		bersihkanQr();
		statusPilihan = null;
		checkoutTerkunci = false;
		tahap = 'awal';
	}

	function lanjutScan() {
		galat = null;
		tahap = 'lokasi';
		void perbaruiLokasi();
	}

	function dalamJamKantor(k: KonteksAbsensi): boolean {
		return k.jam >= k.buka_kantor && k.jam <= k.tutup_kantor;
	}

	function statusAktif(nilai: StatusKehadiran): boolean {
		if (nilai === 'ph') return false;
		if (!konteks) return true;
		if (nilai === 'dinas_kantor') {
			return !konteks.ada_jadwal_strong_pagi && dalamJamKantor(konteks);
		}
		return true;
	}

	function alasanStatus(nilai: StatusKehadiran): string | null {
		if (nilai === 'ph') return 'Gunakan menu Strong Point';
		if (!konteks) return null;
		if (nilai === 'dinas_kantor') {
			if (konteks.ada_jadwal_strong_pagi) return 'Hari ini wajib strong point pagi';
			if (!dalamJamKantor(konteks)) {
				return `Di luar jam ${konteks.buka_kantor}–${konteks.tutup_kantor}`;
			}
		}
		return null;
	}

	function pilihStatus(nilai: StatusKehadiran) {
		if (!statusAktif(nilai)) {
			galat = alasanStatus(nilai) ?? 'Status ini tidak tersedia.';
			return;
		}
		bersihkanQr();
		statusPilihan = nilai;
		galat = null;
		if (nilai === 'dinas_kantor' && !offline && !statusServerOffline) {
			tahap = 'scan';
			return;
		}
		tahap = 'lokasi';
		void perbaruiLokasi();
	}

	async function pilihFoto(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const file = input.files?.[0];
		if (!file) return;
		galat = null;
		if (!file.type.startsWith('image/')) {
			galat = 'Foto harus berupa gambar JPG atau PNG.';
			input.value = '';
			return;
		}
		if (file.size > 5 * 1024 * 1024) {
			galat = 'Ukuran foto maksimal 5 MB.';
			input.value = '';
			return;
		}
		try {
			if (pratinjauFoto) URL.revokeObjectURL(pratinjauFoto);
			pratinjauFoto = URL.createObjectURL(file);
			namaFoto = file.name;
			fotoBase64 = await fotoKeBase64(file);
		} catch {
			galat = 'Foto tidak dapat diolah. Coba foto lain.';
		}
	}

	function hapusFoto() {
		if (pratinjauFoto) URL.revokeObjectURL(pratinjauFoto);
		pratinjauFoto = null;
		fotoBase64 = null;
		namaFoto = null;
	}

	function bangunPermintaan(): AbsensiRequest {
		return {
			client_uuid: crypto.randomUUID(),
			jenis,
			status_kehadiran: statusPilihan ?? 'dinas_luar',
			captured_at: new Date().toISOString(),
			latitude: posisi?.latitude ?? null,
			longitude: posisi?.longitude ?? null,
			akurasi_m: posisi?.akurasi ?? null,
			is_mock_suspect: false,
			is_offline: offline,
			device_id: 'web-personel',
			foto_base64: fotoBase64,
			kode_titik: statusPilihan === 'dinas_kantor' ? kodeTitik : null,
			kode_apel: statusPilihan === 'dinas_kantor' ? kodeApel : null
		};
	}

	async function kirim(modeOffline = offline) {
		const user = session.user;
		if (!user || !statusPilihan || memproses) return;
		memproses = true;
		galat = null;
		pesan = null;
		gagalOnline = false;

		const permintaan = bangunPermintaan();
		permintaanTersimpan = permintaan;

		if (modeOffline) {
			tambahAntreanAbsensi(user.id, { ...permintaan, is_offline: true, dibuat_pada: Date.now() });
			antrean = bacaAntreanAbsensi(user.id);
			memproses = false;
			pesan = 'Absensi disimpan di perangkat dan dapat dikirim saat sinyal tersedia.';
			selesaikanAlur();
			return;
		}

		try {
			const hasil = await api<AbsensiResponse>('/absensi', {
				method: 'POST',
				body: {
					...permintaan,
					is_offline: false,
					akurasi_m: permintaan.akurasi_m
				}
			});
			pesan = `Absen ${jenis} tercatat pukul ${hasil.data.jam}${
				hasil.geofence.jarak_m !== null ? ` (${meter(hasil.geofence.jarak_m)} dari titik dinas)` : ''
			}.`;
			selesaikanAlur();
			await muatAwal();
		} catch (err) {
			if (err instanceof ApiError && err.status === 0) {
				gagalOnline = true;
				galat = 'Server tidak terjangkau. Anda dapat menyimpan absensi secara offline.';
			} else {
				galat = err instanceof ApiError ? err.message : 'Gagal mengirim absensi.';
			}
		} finally {
			memproses = false;
		}
	}

	async function sinkronkan() {
		const user = session.user;
		if (!user || memproses) return;
		memproses = true;
		pesan = null;
		galat = null;
		try {
			const hasil = await sinkronkanAntrean(user.id);
			antrean = bacaAntreanAbsensi(user.id);
			await muatAwal();
			pesan =
				hasil.absensi > 0 && hasil.ditolak > 0
					? `${hasil.absensi} absensi terkirim, ${hasil.ditolak} ditolak karena lokasi tiruan.`
					: hasil.ditolak > 0
						? `${hasil.ditolak} absensi ditolak karena lokasi tiruan.`
						: hasil.absensi > 0
							? `${hasil.absensi} absensi berhasil dikirim.`
							: 'Tidak ada antrean absensi yang dapat dikirim.';
		} catch (err) {
			galat = err instanceof ApiError ? err.message : 'Gagal mengirim antrean.';
		} finally {
			memproses = false;
		}
	}

	onMount(muatAwal);

	onDestroy(() => {
		if (pratinjauFoto) URL.revokeObjectURL(pratinjauFoto);
	});
</script>

<svelte:head><title>Absensi — SIAP Bali</title></svelte:head>

<div class="space-y-3">
	{#if pesan}<Pesan jenis="sukses" pesan={pesan} />{/if}
	{#if galat}<Pesan jenis="galat" pesan={galat} />{/if}

	{#if tahap === 'awal'}
		<button
			type="button"
			class="relative w-full overflow-hidden rounded-3xl bg-gradient-to-br from-brand-800 via-brand-700 to-brand-500 p-5 text-left text-white shadow-lg"
			onclick={() => mulai()}
			disabled={memulai}
		>
			<div class="pointer-events-none absolute -right-8 -bottom-10 size-40 rounded-full bg-white/10 blur-2xl"></div>
			<div class="relative flex items-center gap-4">
				<span class="flex size-14 items-center justify-center rounded-2xl bg-white/15 ring-1 ring-white/20">
					<Icon name="pin" size={28} />
				</span>
				<div>
					<p class="text-lg font-bold">
						{konteks?.aksi === 'checkout' ? 'Check-out Sekarang' : 'Absensi'}
					</p>
					<p class="text-xs text-brand-100">
						{memulai
							? 'Memeriksa status…'
							: konteks?.aksi === 'checkout'
								? 'Lanjutkan absensi pulang hari ini'
								: 'Pilih status, scan QR, validasi lokasi, lalu selfie'}
					</p>
				</div>
				<Icon name="right" size={20} class="ml-auto text-white/70" />
			</div>
		</button>

		<section class="kartu p-4">
			<p class="judul-bagian">Status Hari Ini</p>
			<p class="teks-kecil">
				{#if statusServerOffline}
					Status tidak dapat diambil dari server (offline)
				{:else if absensiHariIni?.masuk && absensiHariIni?.pulang}
					Absensi hari ini sudah lengkap
				{:else if absensiHariIni?.masuk}
					Sudah absen masuk pukul {absensiHariIni.masuk.jam}
				{:else}
					Belum absen masuk hari ini
				{/if}
			</p>

			<div class="mt-3 grid grid-cols-2 gap-2">
				{#each [
					{ label: 'Masuk', item: absensiHariIni?.masuk ?? null },
					{ label: 'Pulang', item: absensiHariIni?.pulang ?? null }
				] as kolom (kolom.label)}
					<div class="rounded-xl bg-ink-50 px-3 py-2 ring-1 ring-ink-100">
						<p class="text-[10px] font-bold uppercase tracking-wider text-ink-400">{kolom.label}</p>
						{#if kolom.item}
							<p class="text-base font-bold text-ink-900">{kolom.item.jam}</p>
							<span class="chip {warnaStatus(kolom.item.status_kehadiran)}">
								{LABEL_STATUS_KEHADIRAN[kolom.item.status_kehadiran]}
							</span>
						{:else}
							<p class="text-sm font-semibold text-ink-300">Belum</p>
						{/if}
					</div>
				{/each}
			</div>
		</section>

		<section class="kartu p-4">
			<p class="judul-bagian">Riwayat Bulan Ini</p>
			<p class="teks-kecil">{riwayat.length} catatan absensi</p>
			<a href="/absensi/riwayat" class="btn btn-kedua mt-3 w-full">
				<Icon name="clock" size={17} />
				Riwayat Absensi
			</a>
		</section>

		{#if antrean.length > 0}
			<section class="kartu border-amber-200 bg-amber-50/60 p-4">
				<p class="judul-bagian text-amber-900">Antrean Offline</p>
				<p class="text-xs text-amber-800">{antrean.length} absensi menunggu dikirim ke server</p>
				<button
					class="btn btn-kedua mt-3 w-full border-amber-200 bg-amber-100 text-amber-900"
					onclick={sinkronkan}
					disabled={memproses}
				>
					<Icon name="refresh" size={16} />
					{memproses ? 'Mengirim…' : 'Kirim Antrean Sekarang'}
				</button>
			</section>
		{/if}
	{:else if tahap === 'lokasi'}
		<button type="button" class="btn btn-hantu -ml-2 px-2 py-1" onclick={kembali}>
			<Icon name="left" size={16} /> Kembali
		</button>

		<div>
			<h1 class="text-xl font-bold tracking-tight text-ink-900">Validasi Lokasi (GPS)</h1>
			<p class="text-xs text-ink-500">Lokasi hanya diambil saat Anda membuka halaman ini.</p>
		</div>

		<div class="kartu space-y-3 p-4">
			<Peta
				latitude={posisi?.latitude ?? null}
				longitude={posisi?.longitude ?? null}
				akurasi={posisi?.akurasi ?? null}
				titik={titikAktif}
				warna="hijau"
				tinggi="h-60"
			/>

			{#if mengambilLokasi}
				<div class="flex items-center gap-2 text-xs text-ink-500">
					<span class="size-4 animate-spin rounded-full border-2 border-brand-200 border-t-brand-600"></span>
					Mengambil lokasi…
				</div>
			{/if}

			<dl>
				<div class="baris-info">
					<dt>Koordinat Anda</dt>
					<dd>
						{posisi
							? `${posisi.latitude.toFixed(6)}, ${posisi.longitude.toFixed(6)}`
							: '-'}
					</dd>
				</div>
				<div class="baris-info">
					<dt>Akurasi GPS</dt>
					<dd>{posisi?.akurasi ? `± ${Math.round(posisi.akurasi)} m` : '-'}</dd>
				</div>
				<div class="baris-info">
					<dt>Status</dt>
					<dd>{statusPilihan ? LABEL_STATUS_KEHADIRAN[statusPilihan] : '-'}</dd>
				</div>
				{#if perluQr}
					<div class="baris-info">
						<dt>QR {jenisQr === 'apel' ? 'Titik Apel' : 'Titik Dinas'}</dt>
						<dd>{kodeQr ?? 'Belum dipindai'}</dd>
					</div>
				{/if}
				<div class="baris-info">
					<dt>{titikApel ? 'Jarak ke Titik Apel' : 'Jarak ke Titik Dinas'}</dt>
					<dd>
						{titikApel
							? jarakApel !== null
								? meter(jarakApel)
								: '-'
							: titik?.terdekat.jarak_m !== null && titik
								? meter(titik.terdekat.jarak_m)
								: 'Menghitung…'}
					</dd>
				</div>
				<div class="baris-info">
					<dt>{titikApel ? 'Titik Apel' : 'Titik Dinas'}</dt>
					<dd>{titikAktif?.nama ?? titik?.terdekat.titik_nama ?? '-'}</dd>
				</div>
			</dl>

			<button class="btn btn-kedua w-full" onclick={perbaruiLokasi} disabled={mengambilLokasi}>
				<Icon name="refresh" size={16} />
				{posisi ? 'Perbarui Lokasi' : 'Ambil Lokasi'}
			</button>

			{#if galatLokasi}
				<Pesan jenis="galat" pesan={galatLokasi} />
			{/if}
		</div>

		{#if posisi}
			<div
				class="rounded-2xl p-4 ring-1 {!butuhRadius
					? 'bg-sky-50 ring-sky-200'
					: dalamRadius
						? 'bg-emerald-50 ring-emerald-200'
						: statusServerOffline
							? 'bg-amber-50 ring-amber-200'
							: 'bg-rose-50 ring-rose-200'}"
			>
				<div class="flex items-center gap-2">
					<Icon
						name={!butuhRadius || dalamRadius ? 'checkCircle' : 'alert'}
						size={22}
						class={!butuhRadius || dalamRadius
							? 'text-emerald-600'
							: statusServerOffline
								? 'text-amber-600'
								: 'text-rose-600'}
					/>
					<p class="text-sm font-bold {!butuhRadius || dalamRadius
						? 'text-emerald-900'
						: statusServerOffline
							? 'text-amber-900'
							: 'text-rose-900'}">
						{!butuhRadius
							? 'Lokasi Tercatat'
							: dalamRadius
								? 'Lokasi Terverifikasi'
								: statusServerOffline
									? 'Lokasi Belum Terverifikasi'
									: 'Di Luar Radius'}
					</p>
				</div>
				<p class="mt-1 text-xs leading-relaxed {!butuhRadius || dalamRadius
					? 'text-emerald-800'
					: statusServerOffline
						? 'text-amber-800'
						: 'text-rose-800'}">
					{#if !butuhRadius}
						Status ini tidak mewajibkan absensi di dalam radius kantor.
					{:else if dalamRadius}
						Anda berada dalam radius {titikApel?.radius_m ?? titik?.terdekat.radius_m ?? 20} meter
						dari {titikAktif?.nama ?? 'titik absensi'}.
					{:else if statusServerOffline}
						Titik dinas belum dapat diverifikasi karena server tidak terjangkau. Absensi akan
						disimpan offline dan diverifikasi saat sinkronisasi.
					{:else}
						Absensi wajib di dalam radius {titikAktif?.nama ?? 'titik absensi'}. Dekati lokasi
						lalu perbarui.
					{/if}
				</p>
			</div>
		{/if}

		{#if qrTidakCocok}
			<Pesan
				jenis="galat"
				pesan={`QR bukan untuk titik dinas terdekat (${titikTerdekat?.nama ?? 'titik lain'}). Pindai QR yang terpasang di titik ini.`}
			/>
			<button type="button" class="btn btn-kedua w-full" onclick={() => (tahap = 'scan')}>
				<Icon name="scan" size={16} /> Scan Ulang
			</button>
		{/if}

		{#if !posisi && butuhLokasi}
			<Pesan jenis="info" pesan="Ambil lokasi terlebih dahulu untuk melanjutkan absensi." />
		{:else if !posisi}
			<Pesan jenis="info" pesan="Status ini tidak mewajibkan lokasi. Anda dapat melanjutkan ke selfie." />
		{/if}

		<button
			class="btn btn-utama w-full py-3"
			disabled={!bolehLanjutLokasi}
			onclick={() => (tahap = 'foto')}
		>
			<Icon name="camera" size={17} /> Lanjut ke Selfie
		</button>
	{:else if tahap === 'scan'}
		<button type="button" class="btn btn-hantu -ml-2 px-2 py-1" onclick={kembali}>
			<Icon name="left" size={16} /> Kembali
		</button>

		<div>
			<h1 class="text-xl font-bold tracking-tight text-ink-900">
				Scan QR {jenis === 'masuk' ? 'Check-in' : 'Check-out'}
			</h1>
			<p class="text-xs text-ink-500">
				Pindai QR titik dinas atau titik apel. Lokasi GPS diambil setelah QR terbaca.
			</p>
		</div>

		<div class="kartu space-y-3 p-4">
			<div class="flex items-start justify-between gap-3">
				<div>
					<p class="judul-bagian">QR Terbaca</p>
					<p class="teks-kecil">
						{#if memuatApel}
							Memverifikasi QR titik apel…
						{:else if kodeQr}
							{jenisQr === 'apel' ? 'Titik Apel' : 'Titik Dinas'} · {kodeQr}
						{:else}
							Belum ada QR yang dipindai
						{/if}
					</p>
				</div>
				{#if qrValid}
					<span class="chip bg-emerald-100 text-emerald-700">Terbaca</span>
				{/if}
			</div>

			{#if titikApel}
				<dl>
					<div class="baris-info">
						<dt>Titik Apel</dt>
						<dd>{titikApel.nama}</dd>
					</div>
					<div class="baris-info">
						<dt>Jarak / Radius</dt>
						<dd>{jarakApel !== null ? meter(jarakApel) : '-'} / {titikApel.radius_m} m</dd>
					</div>
				</dl>
				{#if posisi && !apelDalamRadius}
					<Pesan
						jenis="galat"
						pesan={`Anda berada di luar radius titik apel (${titikApel.radius_m} m). Absensi Dinas Kantor via apel tidak dapat dikirim dari lokasi ini.`}
					/>
				{/if}
			{:else if titikQr}
				<dl>
					<div class="baris-info">
						<dt>Titik Dinas</dt>
						<dd>{titikQr.nama}</dd>
					</div>
					<div class="baris-info">
						<dt>Jarak</dt>
						<dd>{meter(titikQr.jarak_m)}</dd>
					</div>
				</dl>
			{/if}

			{#if galatQr}
				<Pesan jenis="galat" pesan={galatQr} />
			{/if}

			<button
				type="button"
				class="btn btn-utama w-full py-3"
				onclick={bukaPindai}
				disabled={memuatApel}
			>
				<Icon name="scan" size={18} />
				{kodeQr ? 'Scan Ulang' : 'Buka Kamera Scan'}
			</button>

			<details class="rounded-xl bg-ink-50 p-3">
				<summary class="cursor-pointer text-xs font-bold text-ink-700">Masukkan kode manual</summary>
				<div class="mt-3 space-y-2">
					<div class="grid grid-cols-2 gap-2">
						<button
							type="button"
							class="btn px-2 py-1.5 text-xs {jenisKodeManual === 'titik'
								? 'bg-brand-600 text-white'
								: 'bg-white text-ink-700 ring-1 ring-ink-200'}"
							onclick={() => (jenisKodeManual = 'titik')}
						>
							Titik Dinas
						</button>
						<button
							type="button"
							class="btn px-2 py-1.5 text-xs {jenisKodeManual === 'apel'
								? 'bg-brand-600 text-white'
								: 'bg-white text-ink-700 ring-1 ring-ink-200'}"
							onclick={() => (jenisKodeManual = 'apel')}
						>
							Titik Apel
						</button>
					</div>
					<input
						class="input font-mono uppercase"
						maxlength="12"
						placeholder="12 karakter, mis. A1B2C3D4E5F6"
						bind:value={kodeManual}
					/>
					<button
						type="button"
						class="btn btn-kedua w-full"
						onclick={terapkanKodeManual}
						disabled={memuatApel}
					>
						Gunakan Kode
					</button>
				</div>
			</details>

			{#if qrValid && !memuatApel}
				<button type="button" class="btn btn-utama w-full py-3" onclick={lanjutScan}>
					<Icon name="right" size={17} /> Lanjut ke Lokasi
				</button>
			{/if}
		</div>
	{:else if tahap === 'status'}
		<button type="button" class="btn btn-hantu -ml-2 px-2 py-1" onclick={kembali}>
			<Icon name="left" size={16} /> Kembali
		</button>

		<div>
			<h1 class="text-xl font-bold tracking-tight text-ink-900">Pilih Status Kehadiran</h1>
			<p class="text-xs text-ink-500">
				{jenis === 'masuk' ? 'Absen masuk' : 'Absen pulang'} · pilih alasan kehadiran hari ini.
			</p>
		</div>

		<div class="grid grid-cols-2 gap-2">
			{#each OPSI_STATUS as opsi (opsi.nilai)}
				{@const aktif = statusAktif(opsi.nilai)}
				{@const alasan = alasanStatus(opsi.nilai)}
				<button
					type="button"
					class="flex flex-col items-start gap-1 rounded-2xl border p-3 text-left transition-colors {aktif
						? statusPilihan === opsi.nilai
							? 'border-brand-500 bg-brand-50 ring-2 ring-brand-500/20'
							: 'border-ink-200 bg-white hover:border-brand-300'
						: 'cursor-not-allowed border-ink-100 bg-ink-50 opacity-60'}"
					disabled={!aktif}
					onclick={() => pilihStatus(opsi.nilai)}
				>
					<span class="flex size-8 items-center justify-center rounded-lg bg-ink-50 text-ink-600">
						<Icon name={opsi.ikon} size={16} />
					</span>
					<span class="text-xs font-bold text-ink-800">{opsi.label}</span>
					{#if !aktif && alasan}
						<span class="text-[10px] text-rose-500">{alasan}</span>
					{:else if opsi.ket}
						<span class="text-[10px] text-ink-400">{opsi.ket}</span>
					{/if}
				</button>
			{/each}
		</div>

		{#if statusServerOffline}
			<div class="kartu p-4">
				<p class="judul-bagian">Jenis Absensi</p>
				<p class="teks-kecil">
					Server tidak terjangkau. Tentukan check-in atau check-out secara manual.
				</p>
				<div class="mt-3 grid grid-cols-2 gap-2">
					<button
						type="button"
						class="btn py-3 {jenis === 'masuk' ? 'bg-emerald-600 text-white' : 'btn-kedua'}"
						onclick={() => (jenis = 'masuk')}
					>
						Check-in
					</button>
					<button
						type="button"
						class="btn py-3 {jenis === 'pulang' ? 'btn-bahaya' : 'btn-kedua'}"
						onclick={() => (jenis = 'pulang')}
					>
						Check-out
					</button>
				</div>
			</div>
		{/if}

		<Pesan
			jenis="info"
			pesan={statusServerOffline
				? 'Server tidak terjangkau. Pilih jenis absen dan status; data akan disimpan offline.'
				: 'Setelah status dipilih: scan QR (Dinas Kantor), validasi lokasi GPS, lalu selfie dan kirim.'}
		/>
	{:else}
		<button type="button" class="btn btn-hantu -ml-2 px-2 py-1" onclick={kembali}>
			<Icon name="left" size={16} /> Kembali
		</button>

		<div>
			<h1 class="text-xl font-bold tracking-tight text-ink-900">Selfie &amp; Kirim</h1>
			<p class="text-xs text-ink-500">
				{jenis === 'masuk' ? 'Konfirmasi check-in' : 'Konfirmasi check-out'} · periksa data sebelum
				mengirim.
			</p>
		</div>

		<div class="kartu p-4">
			<dl>
				<div class="baris-info">
					<dt>Aksi</dt>
					<dd>{jenis === 'masuk' ? 'Check-in' : 'Check-out'}</dd>
				</div>
				<div class="baris-info">
					<dt>Status</dt>
					<dd>{statusPilihan ? LABEL_STATUS_KEHADIRAN[statusPilihan] : '-'}</dd>
				</div>
				{#if titikAktif}
					<div class="baris-info">
						<dt>{titikApel ? 'Titik Apel' : 'Titik Dinas'}</dt>
						<dd>{titikAktif.nama}</dd>
					</div>
				{/if}
				{#if perluQr}
					<div class="baris-info">
						<dt>QR</dt>
						<dd>{jenisQr === 'apel' ? 'Titik Apel' : 'Titik Dinas'} · {kodeQr ?? '-'}</dd>
					</div>
				{/if}
				<div class="baris-info">
					<dt>Lokasi</dt>
					<dd>
						{posisi
							? `${posisi.latitude.toFixed(6)}, ${posisi.longitude.toFixed(6)}`
							: 'Tidak dilampirkan'}
					</dd>
				</div>
			</dl>
		</div>

		<div class="kartu p-4">
			<div class="flex items-center justify-between gap-3">
				<div>
					<p class="judul-bagian">Selfie Wajib</p>
					<p class="teks-kecil">
						{wajibSelfie
							? 'Selfie wajib untuk status presensi. Pastikan wajah terlihat jelas.'
							: 'Selfie opsional untuk status ini. Maksimal 5 MB.'}
					</p>
				</div>
				{#if fotoBase64}
					<span class="chip bg-emerald-100 text-emerald-700">Siap</span>
				{/if}
			</div>

			{#if pratinjauFoto}
				<div class="mt-3 overflow-hidden rounded-xl ring-1 ring-ink-100">
					<img src={pratinjauFoto} alt="Pratinjau dokumentasi" class="h-40 w-full object-cover" />
				</div>
				<p class="mt-1 truncate text-[10px] text-ink-400">{namaFoto}</p>
			{/if}

			<div class="mt-3 flex gap-2">
				<label class="btn btn-kedua flex-1 cursor-pointer">
					<Icon name="camera" size={16} />
					{fotoBase64 ? 'Ganti Selfie' : 'Ambil Selfie'}
					<input
						type="file"
						accept="image/*"
						capture="user"
						class="sr-only"
						onchange={pilihFoto}
					/>
				</label>
				{#if fotoBase64}
					<button class="btn btn-hantu text-rose-600" type="button" onclick={hapusFoto}>
						<Icon name="trash" size={16} />
					</button>
				{/if}
			</div>
		</div>

		{#if statusServerOffline}
			<label class="kartu flex items-center justify-between gap-3 p-4">
				<span>
					<span class="block text-sm font-bold text-ink-800">Mode offline</span>
					<span class="block text-[11px] text-ink-500">
						Absensi disimpan di perangkat lalu dikirim saat ada sinyal
					</span>
				</span>
				<input type="checkbox" class="size-5 accent-brand-600" bind:checked={offline} />
			</label>
		{/if}

		<button
			class="btn btn-utama w-full py-3"
			disabled={!bolehKirim || memproses}
			onclick={() => kirim()}
		>
			{#if memproses}
				<span class="size-4 animate-spin rounded-full border-2 border-white/40 border-t-white"></span>
				Mengirim…
			{:else}
				<Icon name="send" size={17} />
				{offline ? 'Simpan Absensi (Offline)' : 'Kirim Absensi'}
			{/if}
		</button>

		{#if gagalOnline && permintaanTersimpan}
			<button class="btn btn-kedua w-full" onclick={() => kirim(true)}>
				<Icon name="wifiOff" size={16} />
				Simpan Secara Offline
			</button>
		{/if}
	{/if}

	{#if pindaiTerbuka}
		<PemindaiQr onhasil={prosesIsiQr} ontutup={tutupPindai} />
	{/if}
</div>
