<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api, ApiError } from '#lib/api/client';
	import Icon from '#lib/components/Icon.svelte';
	import KameraLiveness from '#lib/components/KameraLiveness.svelte';
	import Peta from '#lib/components/Peta.svelte';
	import Pesan from '#lib/components/Pesan.svelte';
	import WizardHeader from '#lib/components/WizardHeader.svelte';
	import { geserTanggal, tanggalHariIni } from '#lib/format';
	import { LIVENESS_FALLBACK_UNGGAH, type LivenessMeta } from '#lib/liveness';
	import { adaInternet, alamatLokasi, ambilLokasi, fotoKeBase64, type Posisi } from '#lib/lokasi';
	import { bacaAntreanPh, tambahAntreanPh } from '#lib/offline';
	import { session } from '#lib/stores/session.svelte';
	import { keteranganJadwal, statusStrongPoint } from '#lib/strong';
	import type {
		AbsensiPh,
		AbsensiPhAntrean,
		AbsensiPhRequest,
		JadwalPhSaya
	} from '#lib/types';

	let memuat = $state(true);
	let memproses = $state(false);
	let galat = $state<string | null>(null);

	let jadwal = $state<JadwalPhSaya[]>([]);
	let absensi = $state<AbsensiPh[]>([]);
	let antrean = $state<AbsensiPhAntrean[]>([]);

	let langkah = $state(1);
	let jenis = $state<'masuk' | 'pulang'>('masuk');
	let lanjutStatus = $state<'selesai' | 'dinas_kantor' | 'dinas_luar'>('selesai');
	let clientUuid = $state('');
	let capturedAt = $state('');
	let offline = $state(false);
	let gagalKirim = $state(false);
	let permintaanTersimpan = $state<AbsensiPhRequest | null>(null);

	let posisi = $state<Posisi | null>(null);
	let mengambilLokasi = $state(false);
	let alamat = $state<string | null>(null);
	let memuatAlamat = $state(false);
	let daring = $state(true);

	let fotoBase64 = $state<string | null>(null);
	let pratinjauFoto = $state<string | null>(null);
	let namaFoto = $state<string | null>(null);
	let livenessMeta = $state<LivenessMeta | null>(null);
	let kameraLivenessTerbuka = $state(false);

	const pilihanLanjut = [
		{
			nilai: 'selesai' as const,
			label: 'Selesai',
			keterangan: 'Tidak melanjutkan dinas setelah strong point.'
		},
		{
			nilai: 'dinas_kantor' as const,
			label: 'Lanjut Dinas Kantor',
			keterangan: 'Tanpa check-in lagi; check-out di kantor di akhir hari.'
		},
		{
			nilai: 'dinas_luar' as const,
			label: 'Lanjut Dinas Luar',
			keterangan:
				'Check-out strong point menjadi awal Dinas Luar; check-out di akhir tugas.'
		}
	];

	const hariIni = $derived(tanggalHariIni());
	const daftarHariIni = $derived(jadwal.filter((item) => item.tanggal === hariIni));
	const jadwalHariIni = $derived(
		daftarHariIni.find((item) => item.id === page.url.searchParams.get('jadwal')) ??
			daftarHariIni[0] ??
			null
	);
	const status = $derived(statusStrongPoint(jadwalHariIni?.id, absensi, antrean));
	const sudahCheckIn = $derived(status.sesi.some((item) => item.jenis === 'masuk'));
	const labelSesi = $derived(
		jadwalHariIni
			? `${jadwalHariIni.sesi === 'sore' ? 'Sore' : 'Pagi'} ${jadwalHariIni.jam_mulai}–${jadwalHariIni.jam_selesai}`
			: '-'
	);
	const totalLangkah = 3;
	const sesiPagi = $derived(
		!!jadwalHariIni &&
			(jadwalHariIni.sesi === 'pagi' ||
				(jadwalHariIni.sesi === null && jadwalHariIni.jam_mulai < '12:00'))
	);
	const bisaLanjut = $derived(jenis === 'pulang' && sesiPagi);
	const nomorLangkah = $derived(langkah);
	const judul = $derived(
		langkah === 1
			? 'Lokasi Strong Point'
			: langkah === 2
				? 'Selfie Strong Point'
				: 'Kirim Strong Point'
	);
	const deskripsi = $derived(
		langkah === 1
			? 'Periksa lokasi saat ini. Titik strong point tidak ditampilkan pada peta.'
			: langkah === 2
				? 'Ambil selfie dengan verifikasi liveness. Selfie wajib untuk check-in dan check-out strong point.'
				: 'Periksa ringkasan data sebelum dikirim ke server.'
	);

	async function muat() {
		const user = session.user;
		if (!user) return;
		memuat = true;
		antrean = bacaAntreanPh(user.id);
		const dari = geserTanggal(hariIni, -1);
		const sampai = geserTanggal(hariIni, 1);
		try {
			[jadwal, absensi] = await Promise.all([
				api<JadwalPhSaya[]>(`/ph/jadwal/saya?dari=${dari}&sampai=${sampai}`),
				api<AbsensiPh[]>(`/ph/absensi/saya?dari=${dari}&sampai=${sampai}`)
			]);
		} catch (err) {
			galat = err instanceof ApiError ? err.message : 'Jadwal strong point tidak dapat dimuat.';
		} finally {
			memuat = false;
		}
		daring = adaInternet();
		if (jadwalHariIni) await perbaruiLokasi();
	}

	async function perbaruiLokasi() {
		mengambilLokasi = true;
		galat = null;
		try {
			posisi = await ambilLokasi();
			memuatAlamat = true;
			alamat = await alamatLokasi(posisi.latitude, posisi.longitude);
		} catch (err) {
			galat = err instanceof Error ? err.message : 'Gagal mengambil lokasi.';
		} finally {
			memuatAlamat = false;
			mengambilLokasi = false;
			daring = adaInternet();
		}
	}

	function mulai(jenisDipilih: 'masuk' | 'pulang', modeOffline: boolean) {
		if (!jadwalHariIni) return;
		galat = null;
		gagalKirim = false;
		jenis = jenisDipilih;
		offline = modeOffline;
		lanjutStatus = 'selesai';
		clientUuid = crypto.randomUUID();
		capturedAt = new Date().toISOString();
		fotoBase64 = null;
		hapusFoto();
		kameraLivenessTerbuka = false;
		langkah = 2;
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
			if (pratinjauFoto?.startsWith('blob:')) URL.revokeObjectURL(pratinjauFoto);
			pratinjauFoto = URL.createObjectURL(file);
			namaFoto = file.name;
			fotoBase64 = await fotoKeBase64(file);
			livenessMeta = LIVENESS_FALLBACK_UNGGAH;
		} catch {
			galat = 'Foto tidak dapat diolah. Coba foto lain.';
		}
	}

	function hapusFoto() {
		if (pratinjauFoto?.startsWith('blob:')) URL.revokeObjectURL(pratinjauFoto);
		pratinjauFoto = null;
		namaFoto = null;
		fotoBase64 = null;
		livenessMeta = null;
	}

	function terimaSelfieKamera(base64: string, meta: LivenessMeta) {
		if (pratinjauFoto?.startsWith('blob:')) URL.revokeObjectURL(pratinjauFoto);
		fotoBase64 = base64;
		pratinjauFoto = `data:image/jpeg;base64,${base64}`;
		namaFoto = 'selfie-kamera.jpg';
		livenessMeta = meta;
		kameraLivenessTerbuka = false;
		galat = null;
	}

	function bangunPermintaan(): AbsensiPhRequest | null {
		if (!jadwalHariIni) return null;
		return {
			client_uuid: clientUuid,
			jadwal_ph_id: jadwalHariIni.id,
			jenis,
			captured_at: capturedAt,
			latitude: posisi?.latitude ?? null,
			longitude: posisi?.longitude ?? null,
			akurasi_m: posisi?.akurasi ?? null,
			is_mock_suspect: false,
			is_offline: offline,
			foto_base64: fotoBase64,
			lanjut_status:
				jenis === 'pulang' && bisaLanjut && lanjutStatus !== 'selesai' ? lanjutStatus : null,
			liveness_passed: livenessMeta?.passed ?? null,
			liveness_challenge: livenessMeta?.challenge ?? null,
			liveness_skor: livenessMeta?.skor ?? null
		};
	}

	async function kirim(modeOffline = offline) {
		const user = session.user;
		const permintaan = bangunPermintaan();
		if (!user || !permintaan || memproses) return;
		if (!posisi) {
			galat = 'Lokasi belum tersedia. Perbarui lokasi terlebih dahulu.';
			return;
		}
		memproses = true;
		galat = null;
		gagalKirim = false;
		permintaanTersimpan = { ...permintaan, is_offline: modeOffline };

		if (modeOffline) {
			tambahAntreanPh(user.id, { ...permintaan, is_offline: true, dibuat_pada: Date.now() });
			await goto('/strong?pesan=Strong%20point%20disimpan%20di%20perangkat', {
				replaceState: true
			});
			return;
		}

		try {
			const hasil = await api<AbsensiPh>('/ph/absensi', {
				method: 'POST',
				body: { ...permintaan, is_offline: false }
			});
			const jarak = hasil.jarak_m !== null ? ` (${Math.round(hasil.jarak_m)} m dari strong point)` : '';
			const pesanLanjut =
				jenis === 'pulang' && lanjutStatus === 'dinas_kantor'
					? ' Lanjut Dinas Kantor: silakan check-out di kantor di akhir hari.'
					: jenis === 'pulang' && lanjutStatus === 'dinas_luar'
						? ' Lanjut Dinas Luar: silakan check-out Dinas Luar di akhir tugas.'
						: '';
			await goto(
				`/strong?pesan=${encodeURIComponent(`Strong point ${jenis} tercatat pukul ${hasil.jam}${jarak}.${pesanLanjut}`)}`,
				{ replaceState: true }
			);
		} catch (err) {
			if (err instanceof ApiError && err.status === 0) {
				gagalKirim = true;
				galat = 'Server tidak terjangkau. Anda dapat menyimpan strong point secara offline.';
			} else {
				galat = err instanceof ApiError ? err.message : 'Gagal mengirim strong point.';
			}
			memproses = false;
		}
	}

	function kembali() {
		galat = null;
		if (langkah === 1) goto('/strong');
		else langkah = langkah === 2 ? 1 : 2;
	}

	onMount(muat);

	onDestroy(() => {
		if (pratinjauFoto?.startsWith('blob:')) URL.revokeObjectURL(pratinjauFoto);
	});
</script>

<svelte:head><title>Wizard Strong Point — SIAP Bali</title></svelte:head>

<div class="space-y-4">
	<WizardHeader
		langkah={nomorLangkah}
		total={totalLangkah}
		judul={judul}
		deskripsi={deskripsi}
		onkembali={kembali}
		labelKembali={langkah === 1 ? 'Batal' : 'Kembali'}
	/>

	{#if galat}<Pesan jenis="galat" pesan={galat} />{/if}

	{#if memuat}
		<div class="kartu p-6 text-center text-sm text-ink-400">Memuat jadwal strong point…</div>
	{:else if !jadwalHariIni}
		<Pesan
			jenis="info"
			pesan="Tidak ada jadwal strong point untuk Anda hari ini. Hubungi admin satker bila jadwal belum tersedia."
		/>
		<button class="btn btn-utama w-full" onclick={() => goto('/strong')}>Tutup</button>
	{:else if langkah === 1}
		<div class="kartu space-y-3 p-4">
			<Peta
				latitude={posisi?.latitude ?? null}
				longitude={posisi?.longitude ?? null}
				akurasi={posisi?.akurasi ?? null}
				warna="hijau"
				tinggi="h-60"
			/>

			{#if mengambilLokasi}
				<div class="flex items-center gap-2 text-xs text-ink-500">
					<span class="size-4 animate-spin rounded-full border-2 border-brand-200 border-t-brand-600"></span>
					Mengambil lokasi terkini…
				</div>
			{/if}

			<dl>
				<div class="baris-info">
					<dt>Koordinat saat ini</dt>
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
					<dt>Alamat</dt>
					<dd>
						{memuatAlamat ? 'Mencari alamat…' : (alamat ?? 'Alamat tidak tersedia')}
					</dd>
				</div>
			</dl>

			<button class="btn btn-kedua w-full" onclick={perbaruiLokasi} disabled={mengambilLokasi}>
				<Icon name="refresh" size={16} /> Perbarui Lokasi
			</button>
		</div>

		<div class="kartu p-4">
			<p class="judul-bagian">Jadwal Hari Ini</p>
			<p class="teks-kecil">
				{labelSesi} · {keteranganJadwal(jadwalHariIni.regu, jadwalHariIni.strong_point_nama)}
			</p>
			<dl class="mt-2">
				<div class="baris-info">
					<dt>Status</dt>
					<dd>
						{#if status.sesi.length === 0}
							Belum check-in
						{:else if status.terbuka}
							Check-in {status.masukTerakhir?.jam} · belum check-out
						{:else}
							Sudah check-out {status.pulangTerakhir?.jam}
						{/if}
					</dd>
				</div>
			</dl>
		</div>

		{#if !daring}
			<Pesan
				jenis="info"
				pesan="Tidak ada koneksi internet. Pilih check-in atau check-out; data disimpan di perangkat."
			/>
			<div class="grid grid-cols-2 gap-2">
				{#if !sudahCheckIn}
					<button class="btn btn-utama bg-emerald-600 py-4 hover:bg-emerald-700" onclick={() => mulai('masuk', true)}>
						CHECK-IN <span class="text-[10px] font-medium">(Offline)</span>
					</button>
				{/if}
				{#if status.terbuka}
					<button class="btn btn-bahaya py-4" onclick={() => mulai('pulang', true)}>
						CHECK-OUT <span class="text-[10px] font-medium">(Offline)</span>
					</button>
				{/if}
			</div>
		{:else if status.terbuka}
			<button class="btn btn-bahaya w-full py-4" onclick={() => mulai('pulang', false)}>
				CHECK-OUT <span class="text-[10px] font-medium">(Check Out)</span>
			</button>
		{:else if !sudahCheckIn}
			<button class="btn btn-utama w-full bg-emerald-600 py-4 hover:bg-emerald-700" onclick={() => mulai('masuk', false)}>
				CHECK-IN <span class="text-[10px] font-medium">(Check In)</span>
			</button>
		{:else}
			<Pesan jenis="sukses" pesan="Sesi strong point ini sudah selesai." />
		{/if}
	{:else if langkah === 2}
		<div class="kartu p-4">
			<p class="judul-bagian">Selfie Strong Point</p>
			<p class="teks-kecil">
				{fotoBase64
					? 'Selfie siap dikirim bersama strong point.'
					: 'Ambil selfie dengan verifikasi liveness sebelum melanjutkan.'}
			</p>

			{#if pratinjauFoto}
				<img
					src={pratinjauFoto}
					alt="Selfie strong point"
					class="mt-3 h-52 w-full rounded-xl object-cover ring-1 ring-ink-100"
				/>
				<p class="mt-1 truncate text-[10px] text-ink-400">{namaFoto}</p>
			{:else}
				<div class="mt-3 flex h-40 items-center justify-center rounded-xl bg-ink-100 text-xs text-ink-400">
					Belum ada selfie
				</div>
			{/if}

			{#if livenessMeta}
				<p
					class="mt-2 rounded-lg px-3 py-2 text-[11px] leading-relaxed ring-1 {livenessMeta.passed
						? 'bg-emerald-50 text-emerald-700 ring-emerald-200'
						: 'bg-amber-50 text-amber-800 ring-amber-200'}"
				>
					{livenessMeta.passed
						? 'Liveness terverifikasi (kedip + tengok).'
						: 'Foto diunggah tanpa liveness — strong point akan ditandai perlu verifikasi atasan.'}
				</p>
			{/if}

			<div class="mt-3 flex gap-2">
				<button
					type="button"
					class="btn btn-utama flex-1"
					onclick={() => (kameraLivenessTerbuka = true)}
				>
					<Icon name="camera" size={16} />
					{fotoBase64 ? 'Ambil Ulang Selfie' : 'Ambil Selfie (Liveness)'}
				</button>
				{#if fotoBase64}
					<button class="btn btn-hantu text-rose-600" type="button" onclick={hapusFoto}>
						<Icon name="trash" size={16} />
					</button>
				{/if}
			</div>

			<details class="mt-2 rounded-xl bg-ink-50 p-3">
				<summary class="cursor-pointer text-[11px] font-bold text-ink-600">
					Kamera atau liveness tidak tersedia? Unggah foto
				</summary>
				<label class="btn btn-kedua mt-2 w-full cursor-pointer">
					<Icon name="file" size={16} /> Pilih Foto dari Perangkat
					<input
						type="file"
						accept="image/*"
						capture="user"
						class="sr-only"
						onchange={pilihFoto}
					/>
				</label>
				<p class="mt-1 text-[10px] leading-relaxed text-ink-500">
					Foto yang diunggah tanpa verifikasi liveness akan ditandai perlu verifikasi oleh atasan.
				</p>
			</details>
		</div>

		<button
			class="btn btn-utama w-full py-3"
			disabled={!fotoBase64}
			onclick={() => (langkah = 3)}
		>
			Lanjut ke Kirim <Icon name="right" size={16} />
		</button>
	{:else}
		<div class="kartu p-4">
			<p class="judul-bagian">
				{jenis === 'masuk' ? 'Check-in dengan selfie' : 'Check-out dengan selfie'}
			</p>
			<dl class="mt-2">
				<div class="baris-info">
					<dt>Jadwal</dt>
					<dd>{keteranganJadwal(jadwalHariIni.regu, jadwalHariIni.strong_point_nama)}</dd>
				</div>
				<div class="baris-info">
					<dt>Waktu</dt>
					<dd>
						{new Intl.DateTimeFormat('id-ID', {
							hour: '2-digit',
							minute: '2-digit',
							hour12: false,
							timeZone: 'Asia/Makassar'
						}).format(new Date(capturedAt))}
					</dd>
				</div>
				<div class="baris-info">
					<dt>Koordinat</dt>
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
					<dt>Alamat</dt>
					<dd>{alamat ?? 'Alamat tidak tersedia'}</dd>
				</div>
			</dl>

			{#if pratinjauFoto}
				<img
					src={pratinjauFoto}
					alt="Selfie strong point"
					class="mt-3 h-44 w-full rounded-xl object-cover ring-1 ring-ink-100"
				/>
			{/if}

			{#if livenessMeta}
				<p
					class="mt-2 rounded-lg px-3 py-2 text-[11px] leading-relaxed ring-1 {livenessMeta.passed
						? 'bg-emerald-50 text-emerald-700 ring-emerald-200'
						: 'bg-amber-50 text-amber-800 ring-amber-200'}"
				>
					{livenessMeta.passed
						? 'Liveness terverifikasi (kedip + tengok).'
						: 'Foto diunggah tanpa liveness — strong point akan ditandai perlu verifikasi atasan.'}
				</p>
			{/if}

			{#if bisaLanjut}
				<div class="mt-4 border-t border-ink-100 pt-3">
					<p class="judul-bagian">Lanjutan setelah Strong Point</p>
					<p class="mt-1 text-[11px] text-ink-500">
						Pilih kegiatan setelah check-out strong point pagi.
					</p>
					<div class="mt-2 space-y-2">
						{#each pilihanLanjut as opsi (opsi.nilai)}
							<button
								type="button"
								class="w-full rounded-2xl p-3 text-left transition {lanjutStatus === opsi.nilai
									? 'bg-brand-50 ring-2 ring-brand-500'
									: 'bg-white ring-1 ring-ink-100'}"
								onclick={() => (lanjutStatus = opsi.nilai)}
							>
								<span class="block text-sm font-semibold text-ink-800">{opsi.label}</span>
								<span class="mt-0.5 block text-[11px] text-ink-500">{opsi.keterangan}</span>
							</button>
						{/each}
					</div>
				</div>
			{/if}

			{#if offline}
				<Pesan
					jenis="info"
					pesan="Mode offline: data strong point disimpan di perangkat lalu dikirim saat sinyal tersedia."
					class="mt-3"
				/>
			{/if}
		</div>

		<button
			class="btn btn-utama w-full py-3"
			disabled={memproses || !posisi || !fotoBase64}
			onclick={() => kirim(offline)}
		>
			{#if memproses}
				<span class="size-4 animate-spin rounded-full border-2 border-white/40 border-t-white"></span>
				Mengirim…
			{:else}
				<Icon name="send" size={17} />
				{offline ? 'Kirim Strong Point (Offline)' : gagalKirim ? 'Coba Kirim Lagi' : 'Kirim Strong Point'}
			{/if}
		</button>

		{#if gagalKirim && !offline && permintaanTersimpan}
			<button class="btn btn-kedua w-full" onclick={() => kirim(true)}>
				<Icon name="wifiOff" size={16} /> Kirim Secara Offline
			</button>
		{/if}
	{/if}
</div>

{#if kameraLivenessTerbuka}
	<KameraLiveness onhasil={terimaSelfieKamera} ontutup={() => (kameraLivenessTerbuka = false)} />
{/if}
