<script lang="ts">
	import { onDestroy, onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		api,
		apiBlobUrl,
		ApiError,
		daftarFotoWajah,
		hapusFotoWajah,
		unggahFotoWajah
	} from '#lib/api/client';
	import Avatar from '#lib/components/Avatar.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import KameraFotoWajah from '#lib/components/KameraFotoWajah.svelte';
	import Pesan from '#lib/components/Pesan.svelte';
	import Sheet from '#lib/components/Sheet.svelte';
	import { kosongkanAntrean } from '#lib/offline';
	import { potongWajahDariFile } from '#lib/wajah';
	import {
		avatarVersi,
		hapusSesiLokal,
		logout,
		peranUtama,
		segarkanAvatar,
		simpanPengguna,
		session
	} from '#lib/stores/session.svelte';
	import { PANGKAT_ASN, PANGKAT_POLRI, PANGKAT_PPPK, PANGKAT_SEMUA, labelPangkat, type FotoWajah, type Pengguna } from '#lib/types';

	const MAKS_FOTO_WAJAH = 20;
	const MAKS_UNGGAH_WAJAH = 10;

	type StatusIzin = 'granted' | 'denied' | 'prompt' | 'unsupported';

	let memproses = $state(false);
	let pesan = $state<string | null>(null);
	let galat = $state<string | null>(null);

	let fotoWajah = $state<FotoWajah[]>([]);
	let urlFotoWajah = $state<Record<string, string>>({});
	let memuatFotoWajah = $state(true);
	let memprosesWajah = $state(false);
	let infoWajah = $state<string | null>(null);
	let galatWajah = $state<string | null>(null);
	let kameraWajahTerbuka = $state(false);
	let izinKamera = $state<StatusIzin>('prompt');
	let izinLokasi = $state<StatusIzin>('prompt');
	let izinNotifikasi = $state<StatusIzin>('prompt');
	let bukaPengaturanIzin = $state(false);
	let lepasPemantauIzin: (() => void) | null = null;

	let bukaEdit = $state(false);
	let bukaPassword = $state(false);
	let nama = $state('');
	let pangkat = $state('');
	let jabatan = $state('');
	let phone = $state('');
	let email = $state('');

	let lama = $state('');
	let baru = $state('');
	let ulang = $state('');
	let tampilLama = $state(false);
	let tampilBaru = $state(false);
	let tampilUlang = $state(false);

	const pengguna = $derived(session.user);
	const wajib = $derived(page.url.searchParams.get('wajib') === '1');

	async function muatProfil() {
		try {
			const user = await api<Pengguna>('/auth/me');
			simpanPengguna(user);
		} catch {
			// Layout menangani sesi berakhir.
		}
	}

	async function segarkanAvatarSetelahWajah() {
		await muatProfil();
		segarkanAvatar();
	}

	async function bacaStatusIzin() {
		if (typeof navigator === 'undefined') return;

		if (!navigator.mediaDevices?.getUserMedia) {
			izinKamera = 'unsupported';
		} else if (navigator.permissions?.query) {
			try {
				const hasil = await navigator.permissions.query({ name: 'camera' as PermissionName });
				izinKamera = hasil.state as StatusIzin;
			} catch {
				izinKamera = 'prompt';
			}
		} else {
			izinKamera = 'prompt';
		}

		if (typeof navigator.geolocation === 'undefined') {
			izinLokasi = 'unsupported';
		} else if (navigator.permissions?.query) {
			try {
				const hasil = await navigator.permissions.query({ name: 'geolocation' });
				izinLokasi = hasil.state as StatusIzin;
			} catch {
				izinLokasi = 'prompt';
			}
		} else {
			izinLokasi = 'prompt';
		}

		if (typeof Notification === 'undefined') {
			izinNotifikasi = 'unsupported';
		} else {
			izinNotifikasi =
				Notification.permission === 'granted'
					? 'granted'
					: Notification.permission === 'denied'
						? 'denied'
						: 'prompt';
		}
	}

	function labelIzin(status: StatusIzin) {
		if (status === 'granted') return 'Diizinkan';
		if (status === 'denied') return 'Ditolak';
		if (status === 'unsupported') return 'Tidak tersedia';
		return 'Belum diminta';
	}

	function warnaIzin(status: StatusIzin) {
		if (status === 'granted') return 'text-emerald-600';
		if (status === 'denied') return 'text-rose-600';
		if (status === 'unsupported') return 'text-ink-400';
		return 'text-amber-600';
	}

	function bukaPenjelasanIzin() {
		bukaPengaturanIzin = false;
		window.dispatchEvent(new CustomEvent('personel:buka-penjelasan-izin'));
	}

	function lepasUrlFotoWajah() {
		for (const url of Object.values(urlFotoWajah)) URL.revokeObjectURL(url);
		urlFotoWajah = {};
	}

	async function muatFotoWajah() {
		memuatFotoWajah = true;
		try {
			const daftar = await daftarFotoWajah();
			fotoWajah = daftar;
			const baru: Record<string, string> = {};
			await Promise.all(
				daftar.map(async (foto) => {
					try {
						baru[foto.id] = await apiBlobUrl(foto.foto_url);
					} catch {
						// Foto yang gagal dimuat ditampilkan sebagai placeholder.
					}
				})
			);
			lepasUrlFotoWajah();
			urlFotoWajah = baru;
		} catch (err) {
			galatWajah = err instanceof ApiError ? err.message : 'Gagal memuat foto wajah.';
		} finally {
			memuatFotoWajah = false;
		}
	}

	async function unggahBerkasWajahTerpotong(berkas: File[]) {
		memprosesWajah = true;
		galatWajah = null;
		infoWajah = null;
		try {
			await unggahFotoWajah(berkas);
			await muatFotoWajah();
			await segarkanAvatarSetelahWajah();
			infoWajah = `${berkas.length} foto wajah berhasil diunggah.`;
		} catch (err) {
			galatWajah = err instanceof ApiError ? err.message : 'Gagal mengunggah foto wajah.';
		} finally {
			memprosesWajah = false;
		}
	}

	async function pilihFotoWajah(event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const files = Array.from(input.files ?? []);
		input.value = '';
		if (files.length === 0) return;
		galatWajah = null;
		infoWajah = null;
		const sisa = MAKS_FOTO_WAJAH - fotoWajah.length;
		if (sisa <= 0) {
			galatWajah = `Maksimal ${MAKS_FOTO_WAJAH} foto wajah per personel.`;
			return;
		}
		const batas = Math.min(MAKS_UNGGAH_WAJAH, sisa);
		if (files.length > batas) {
			galatWajah = `Pilih maksimal ${batas} foto per unggahan (sisa kuota ${sisa} dari ${MAKS_FOTO_WAJAH}).`;
			return;
		}
		memprosesWajah = true;
		const berhasil: File[] = [];
		let dilewati = 0;
		let pesanGagal: string | null = null;
		try {
			for (const file of files) {
				try {
					berhasil.push(await potongWajahDariFile(file));
				} catch (err) {
					dilewati += 1;
					if (!pesanGagal) {
						pesanGagal = err instanceof Error ? err.message : 'Wajah tidak terdeteksi.';
					}
				}
			}
			if (berhasil.length === 0) {
				galatWajah = pesanGagal ?? 'Wajah tidak terdeteksi pada foto yang dipilih.';
				return;
			}
			await unggahFotoWajah(berhasil);
			await muatFotoWajah();
			await segarkanAvatarSetelahWajah();
			infoWajah =
				`${berhasil.length} foto wajah berhasil diunggah.` +
				(dilewati > 0
					? ` ${dilewati} foto dilewati: ${pesanGagal ?? 'wajah tidak terdeteksi.'}`
					: '');
		} catch (err) {
			galatWajah = err instanceof ApiError ? err.message : 'Gagal mengunggah foto wajah.';
		} finally {
			memprosesWajah = false;
		}
	}

	async function terimaDariKamera(file: File) {
		kameraWajahTerbuka = false;
		if (fotoWajah.length >= MAKS_FOTO_WAJAH) {
			galatWajah = `Maksimal ${MAKS_FOTO_WAJAH} foto wajah per personel.`;
			return;
		}
		await unggahBerkasWajahTerpotong([file]);
	}

	async function hapusSatuFotoWajah(id: string) {
		if (memprosesWajah) return;
		if (!window.confirm('Hapus foto wajah ini?')) return;
		memprosesWajah = true;
		galatWajah = null;
		infoWajah = null;
		try {
			await hapusFotoWajah(id);
			await muatFotoWajah();
			await segarkanAvatarSetelahWajah();
			infoWajah = 'Foto wajah dihapus.';
		} catch (err) {
			galatWajah = err instanceof ApiError ? err.message : 'Gagal menghapus foto wajah.';
		} finally {
			memprosesWajah = false;
		}
	}

	function isiForm(user: Pengguna | null) {
		nama = user?.nama ?? '';
		pangkat = user?.pangkat ?? PANGKAT_POLRI[0];
		jabatan = user?.jabatan ?? '';
		phone = user?.phone ?? '';
		email = user?.email ?? '';
	}

	function bukaFormEdit() {
		isiForm(session.user);
		galat = null;
		bukaEdit = true;
	}


	async function simpanProfil() {
		if (memproses) return;
		if (!nama.trim() || !jabatan.trim()) {
			galat = 'Nama dan jabatan wajib diisi.';
			return;
		}
		memproses = true;
		galat = null;
		try {
			const hasil = await api<Pengguna>('/auth/profile', {
				method: 'PATCH',
				body: {
					nama: nama.trim(),
					pangkat,
					jabatan: jabatan.trim(),
					phone: phone.trim() || null,
					email: email.trim() || null
				}
			});
			simpanPengguna(hasil);
			pesan = 'Profil berhasil diperbarui.';
			bukaEdit = false;
		} catch (err) {
			galat = err instanceof ApiError ? err.message : 'Profil gagal disimpan.';
		} finally {
			memproses = false;
		}
	}

	async function ubahPassword() {
		if (memproses) return;
		galat = null;
		pesan = null;
		if (baru.length < 8) {
			galat = 'Password baru minimal 8 karakter.';
			return;
		}
		if (!/[A-Za-z]/.test(baru) || !/\d/.test(baru)) {
			galat = 'Password baru harus mengandung huruf dan angka.';
			return;
		}
		if (baru !== ulang) {
			galat = 'Konfirmasi password baru tidak sama.';
			return;
		}
		if (baru === lama) {
			galat = 'Password baru harus berbeda dari password lama.';
			return;
		}
		memproses = true;
		try {
			const user = session.user;
			await api('/auth/change-password', {
				method: 'POST',
				body: { old_password: lama, new_password: baru }
			});
			if (user) kosongkanAntrean(user.id);
			hapusSesiLokal();
			await goto('/login?ubah=password', { replaceState: true });
		} catch (err) {
			galat = err instanceof ApiError ? err.message : 'Gagal mengubah password.';
		} finally {
			memproses = false;
		}
	}

	async function keluar() {
		const user = session.user;
		if (user) kosongkanAntrean(user.id);
		await logout();
		await goto('/login', { replaceState: true });
	}

	onMount(() => {
		isiForm(session.user);
		void muatProfil();
		void muatFotoWajah();
		void bacaStatusIzin();
		const segarkanIzin = () => {
			if (document.visibilityState === 'visible') void bacaStatusIzin();
		};
		window.addEventListener('focus', segarkanIzin);
		document.addEventListener('visibilitychange', segarkanIzin);
		lepasPemantauIzin = () => {
			window.removeEventListener('focus', segarkanIzin);
			document.removeEventListener('visibilitychange', segarkanIzin);
		};
	});

	onDestroy(() => {
		lepasUrlFotoWajah();
		lepasPemantauIzin?.();
		lepasPemantauIzin = null;
	});
</script>

<svelte:head><title>Profil &amp; Pengaturan — SIAP Bali</title></svelte:head>

<div class="space-y-3">
	<a href="/beranda" class="btn btn-hantu -ml-2 px-2 py-1"><Icon name="left" size={16} /> Kembali</a>

	{#if pesan}<Pesan jenis="sukses" pesan={pesan} />{/if}
	{#if galat && !bukaEdit && !bukaPassword}<Pesan jenis="galat" pesan={galat} />{/if}
	{#if wajib || pengguna?.must_change_password}
		<Pesan jenis="info" pesan="Anda diwajibkan mengganti password. Gunakan tombol Ganti Password di bawah." />
	{/if}

	<section class="kartu p-5">
		<div class="flex items-center gap-4">
			<Avatar pengguna={pengguna} size={76} versi={avatarVersi.nilai} class="ring-4 ring-brand-50" />
			<div class="min-w-0 flex-1">
				<h1 class="truncate text-lg font-bold text-ink-900">{pengguna?.nama ?? '-'}</h1>
				<p class="text-xs text-ink-500">{pengguna?.pangkat} · {pengguna?.jabatan}</p>
				<p class="text-[11px] text-ink-400">
					{pengguna?.nrp ? `NRP ${pengguna.nrp}` : `@${pengguna?.username ?? '-'}`} ·
					{pengguna?.satker_nama}
				</p>
				<span class="chip mt-1 bg-brand-50 text-brand-700">{peranUtama()}</span>
			</div>
		</div>

		<div class="mt-3">
			<button class="btn btn-kedua w-full" onclick={bukaFormEdit}>
				<Icon name="edit" size={16} /> Edit Profil
			</button>
		</div>
	</section>

	<section class="kartu px-4 py-3">
		<p class="text-[11px] leading-relaxed text-ink-500">
			Foto profil mengikuti foto wajah pertama yang diunggah.
		</p>
	</section>

	<section class="kartu p-4">
		<p class="judul-bagian">Izin Aplikasi</p>
		<p class="mt-1 text-[11px] leading-relaxed text-ink-500">
			Kamera dipakai untuk selfie absensi, pemindai QR, dan foto wajah. Lokasi dipakai saat
			absensi. Notifikasi untuk pengingat Strong Point.
		</p>

		<div class="mt-3 space-y-2">
			<div class="flex items-center gap-2.5">
				<span class={warnaIzin(izinKamera)}><Icon name="camera" size={17} /></span>
				<span class="text-sm font-medium text-ink-900">Kamera</span>
				<span class="ml-auto text-xs font-medium {warnaIzin(izinKamera)}">
					{labelIzin(izinKamera)}
				</span>
			</div>
			<div class="h-px bg-ink-100"></div>
			<div class="flex items-center gap-2.5">
				<span class={warnaIzin(izinLokasi)}><Icon name="pin" size={17} /></span>
				<span class="text-sm font-medium text-ink-900">Lokasi</span>
				<span class="ml-auto text-xs font-medium {warnaIzin(izinLokasi)}">
					{labelIzin(izinLokasi)}
				</span>
			</div>
			<div class="h-px bg-ink-100"></div>
			<div class="flex items-center gap-2.5">
				<span class={warnaIzin(izinNotifikasi)}><Icon name="bell" size={17} /></span>
				<span class="text-sm font-medium text-ink-900">Notifikasi</span>
				<span class="ml-auto text-xs font-medium {warnaIzin(izinNotifikasi)}">
					{labelIzin(izinNotifikasi)}
				</span>
			</div>
		</div>

		{#if izinKamera === 'denied' || izinLokasi === 'denied' || izinNotifikasi === 'denied'}
			<Pesan
				jenis="galat"
				pesan="Ada izin yang ditolak. Buka Pengaturan Browser lalu aktifkan izin yang diperlukan agar kamera, lokasi, dan notifikasi berfungsi."
				class="mt-3"
			/>
		{:else if izinKamera !== 'granted'}
			<Pesan
				jenis="info"
				pesan="Kamera belum diizinkan. Izinkan lewat tombol di bawah atau buka penjelasan izin."
				class="mt-3"
			/>
		{:else if izinLokasi !== 'granted' || izinNotifikasi !== 'granted'}
			<Pesan
				jenis="info"
				pesan="Lokasi atau notifikasi belum diizinkan. Buka pengaturan browser bila diperlukan."
				class="mt-3"
			/>
		{/if}

		<div class="mt-3 space-y-2">
			<button
				type="button"
				class="btn btn-kedua w-full"
				onclick={() => (bukaPengaturanIzin = true)}
			>
				<Icon name="info" size={16} /> Buka Pengaturan Browser
			</button>
			<button type="button" class="btn btn-kedua w-full" onclick={bukaPenjelasanIzin}>
				<Icon name="shield" size={16} /> Lihat Penjelasan Izin
			</button>
		</div>
	</section>

	<section class="kartu p-4">
		<div class="flex items-start justify-between gap-2">
			<div>
				<p class="judul-bagian">Foto Wajah (Face Match)</p>
				<p class="mt-1 text-[11px] leading-relaxed text-ink-500">
					Ambil foto langsung dari kamera atau pilih dari galeri. Wajah dideteksi dan foto
					dipotong otomatis ke area wajah sebelum diunggah (JPG/PNG, maks. 10 per unggahan
					dan total 20). Foto pertama yang diunggah dipakai sebagai foto profil/avatar.
				</p>
			</div>
			<span class="chip shrink-0 bg-brand-50 text-brand-700">{fotoWajah.length}/{MAKS_FOTO_WAJAH}</span>
		</div>

		{#if infoWajah}<Pesan jenis="sukses" pesan={infoWajah} class="mt-2" />{/if}
		{#if galatWajah}<Pesan jenis="galat" pesan={galatWajah} class="mt-2" />{/if}

		{#if memuatFotoWajah}
			<p class="mt-3 text-xs text-ink-500">Memuat foto wajah…</p>
		{:else if fotoWajah.length === 0}
			<p
				class="mt-3 rounded-xl border border-dashed border-ink-200 p-3 text-center text-xs text-ink-500"
			>
				Belum ada foto wajah. Unggah minimal satu foto referensi.
			</p>
		{:else}
			<div class="mt-3 grid grid-cols-3 gap-2">
				{#each fotoWajah as foto (foto.id)}
					<figure class="overflow-hidden rounded-xl ring-1 ring-ink-200">
						{#if urlFotoWajah[foto.id]}
							<img
								src={urlFotoWajah[foto.id]}
								alt="Foto wajah"
								class="aspect-square w-full object-cover"
							/>
						{:else}
							<div
								class="flex aspect-square items-center justify-center bg-ink-50 text-[10px] text-ink-400"
							>
								Tidak dapat dimuat
							</div>
						{/if}
						<figcaption class="flex items-center justify-between gap-1 bg-ink-50 px-2 py-1">
							<span class="text-[10px] text-ink-500">
								{new Date(foto.created_at).toLocaleDateString('id-ID', {
									day: '2-digit',
									month: 'short',
									year: 'numeric'
								})}
							</span>
							<button
								type="button"
								class="text-[10px] font-medium text-rose-600 disabled:opacity-50"
								disabled={memprosesWajah}
								onclick={() => hapusSatuFotoWajah(foto.id)}
							>
								Hapus
							</button>
						</figcaption>
					</figure>
				{/each}
			</div>
		{/if}

		<div class="mt-3 grid grid-cols-2 gap-2">
			<button
				type="button"
				class="btn btn-kedua w-full"
				disabled={memprosesWajah || fotoWajah.length >= MAKS_FOTO_WAJAH}
				onclick={() => (kameraWajahTerbuka = true)}
			>
				<Icon name="camera" size={16} />
				{memprosesWajah ? 'Memproses…' : 'Ambil dari Kamera'}
			</button>
			<label
				class="btn btn-kedua w-full cursor-pointer {memprosesWajah ||
				fotoWajah.length >= MAKS_FOTO_WAJAH
					? 'pointer-events-none opacity-50'
					: ''}"
			>
				<Icon name="image" size={16} />
				{memprosesWajah ? 'Memproses…' : 'Pilih dari Galeri'}
				<input
					type="file"
					accept="image/jpeg,image/png"
					multiple
					class="sr-only"
					disabled={memprosesWajah || fotoWajah.length >= MAKS_FOTO_WAJAH}
					onchange={pilihFotoWajah}
				/>
			</label>
		</div>
	</section>

	<section class="kartu p-4">
		<p class="judul-bagian">Data Profil</p>
		<dl class="mt-1">
			<div class="baris-info"><dt>Nama</dt><dd>{pengguna?.nama ?? '-'}</dd></div>
			<div class="baris-info"><dt>Pangkat</dt><dd>{pengguna?.pangkat ?? '-'}</dd></div>
			<div class="baris-info"><dt>Jabatan</dt><dd>{pengguna?.jabatan ?? '-'}</dd></div>
			<div class="baris-info"><dt>NRP</dt><dd>{pengguna?.nrp ?? '-'}</dd></div>
			<div class="baris-info"><dt>Satker</dt><dd>{pengguna?.satker_nama ?? '-'}</dd></div>
			<div class="baris-info"><dt>Telepon</dt><dd>{pengguna?.phone ?? '-'}</dd></div>
			<div class="baris-info"><dt>Email</dt><dd>{pengguna?.email ?? '-'}</dd></div>
		</dl>
	</section>

	<section class="kartu space-y-2 p-4">
		<button class="btn btn-kedua w-full" onclick={() => { galat = null; bukaPassword = true; }}>
			<Icon name="lock" size={16} /> Ganti Password
		</button>
		<button class="btn btn-hantu w-full text-rose-600" onclick={keluar}>
			<Icon name="logout" size={16} /> Keluar
		</button>
	</section>

	<p class="px-1 text-center text-[10px] leading-relaxed text-ink-400">
		Sesi ini terhubung ke server absensi Polda Bali. Jangan bagikan password kepada siapa pun.
	</p>
</div>

{#if kameraWajahTerbuka}
	<KameraFotoWajah
		onhasil={terimaDariKamera}
		ontutup={() => (kameraWajahTerbuka = false)}
	/>
{/if}

{#if bukaEdit}
	<Sheet judul="Edit Profil" onTutup={() => (bukaEdit = false)}>
		<div class="space-y-3">
			{#if galat}<Pesan jenis="galat" pesan={galat} />{/if}
			<div>
				<label class="label" for="p-nama">Nama</label>
				<input id="p-nama" class="input" bind:value={nama} />
			</div>
			<div>
				<label class="label" for="p-pangkat">Pangkat</label>
				<select id="p-pangkat" class="input" bind:value={pangkat}>
					<optgroup label="Polri">
						{#each PANGKAT_POLRI as item (item)}
							<option value={item}>{labelPangkat(item)}</option>
						{/each}
					</optgroup>
					<optgroup label="ASN (PNS)">
						{#each PANGKAT_ASN as item (item)}
							<option value={item}>{labelPangkat(item)}</option>
						{/each}
					</optgroup>
					<optgroup label="PPPK">
						{#each PANGKAT_PPPK as item (item)}
							<option value={item}>{labelPangkat(item)}</option>
						{/each}
					</optgroup>
					{#if !PANGKAT_SEMUA.includes(pangkat)}
						<option value={pangkat}>{pangkat} (data lama)</option>
					{/if}
				</select>
			</div>
			<div>
				<label class="label" for="p-jabatan">Jabatan</label>
				<input id="p-jabatan" class="input" bind:value={jabatan} />
			</div>
			<div>
				<label class="label" for="p-phone">Telepon</label>
				<input id="p-phone" class="input" inputmode="tel" bind:value={phone} placeholder="Opsional" />
			</div>
			<div>
				<label class="label" for="p-email">Email</label>
				<input id="p-email" type="email" class="input" bind:value={email} placeholder="Opsional" />
			</div>
		</div>

		{#snippet footer()}
			<div class="flex gap-2">
				<button class="btn btn-kedua flex-1" onclick={() => (bukaEdit = false)}>Batal</button>
				<button class="btn btn-utama flex-1" disabled={memproses} onclick={simpanProfil}>
					{memproses ? 'Menyimpan…' : 'Simpan'}
				</button>
			</div>
		{/snippet}
	</Sheet>
{/if}

{#if bukaPengaturanIzin}
	<Sheet
		judul="Pengaturan Izin Browser"
		onTutup={() => {
			bukaPengaturanIzin = false;
			void bacaStatusIzin();
		}}
	>
		<div class="space-y-3 text-sm text-ink-700">
			<p>
				Buka ikon gembok atau menu browser di bilah alamat, lalu pilih
				<strong>Izin situs</strong> / <strong>Pengaturan situs</strong>.
			</p>
			<ol class="list-decimal space-y-1 pl-5 text-xs leading-relaxed">
				<li>Aktifkan <strong>Kamera</strong> untuk selfie, pemindai QR, dan foto wajah.</li>
				<li>Aktifkan <strong>Lokasi</strong> untuk validasi radius absensi.</li>
				<li>Aktifkan <strong>Notifikasi</strong> untuk pengingat Strong Point.</li>
			</ol>
			<p class="rounded-xl bg-brand-50 p-3 text-xs leading-relaxed text-brand-900">
				Di Chrome Android: ketuk ikon gembok di kiri alamat → <strong>Izin</strong> → aktifkan izin
				yang dibutuhkan. Setelah kembali ke halaman ini, status izin diperbarui otomatis.
			</p>
			<button
				type="button"
				class="btn btn-kedua w-full"
				onclick={() => {
					bukaPengaturanIzin = false;
					void bacaStatusIzin();
				}}
			>
				Tutup &amp; Perbarui Status
			</button>
		</div>
	</Sheet>
{/if}

{#if bukaPassword}
	<Sheet judul="Ganti Password" onTutup={() => (bukaPassword = false)}>
		<div class="space-y-3">
			{#if galat}<Pesan jenis="galat" pesan={galat} />{/if}
			<Pesan
				jenis="info"
				pesan="Minimal 8 karakter dan mengandung huruf serta angka. Setelah berhasil, semua sesi dicabut dan Anda harus login kembali."
			/>

			<div>
				<label class="label" for="pw-lama">Password Lama</label>
				<div class="relative">
					<input
						id="pw-lama"
						class="input pr-11"
						type={tampilLama ? 'text' : 'password'}
						autocomplete="current-password"
						bind:value={lama}
					/>
					<button
						type="button"
						class="absolute top-1/2 right-2 -translate-y-1/2 rounded-lg p-1.5 text-ink-400"
						aria-label={tampilLama ? 'Sembunyikan password lama' : 'Tampilkan password lama'}
						onclick={() => (tampilLama = !tampilLama)}
					>
						<Icon name={tampilLama ? 'eyeOff' : 'eye'} size={17} />
					</button>
				</div>
			</div>

			<div>
				<label class="label" for="pw-baru">Password Baru</label>
				<div class="relative">
					<input
						id="pw-baru"
						class="input pr-11"
						type={tampilBaru ? 'text' : 'password'}
						autocomplete="new-password"
						bind:value={baru}
					/>
					<button
						type="button"
						class="absolute top-1/2 right-2 -translate-y-1/2 rounded-lg p-1.5 text-ink-400"
						aria-label={tampilBaru ? 'Sembunyikan password baru' : 'Tampilkan password baru'}
						onclick={() => (tampilBaru = !tampilBaru)}
					>
						<Icon name={tampilBaru ? 'eyeOff' : 'eye'} size={17} />
					</button>
				</div>
			</div>

			<div>
				<label class="label" for="pw-ulang">Ulangi Password Baru</label>
				<div class="relative">
					<input
						id="pw-ulang"
						class="input pr-11"
						type={tampilUlang ? 'text' : 'password'}
						autocomplete="new-password"
						bind:value={ulang}
					/>
					<button
						type="button"
						class="absolute top-1/2 right-2 -translate-y-1/2 rounded-lg p-1.5 text-ink-400"
						aria-label={tampilUlang ? 'Sembunyikan konfirmasi' : 'Tampilkan konfirmasi'}
						onclick={() => (tampilUlang = !tampilUlang)}
					>
						<Icon name={tampilUlang ? 'eyeOff' : 'eye'} size={17} />
					</button>
				</div>
			</div>
		</div>

		{#snippet footer()}
			<button class="btn btn-utama w-full" disabled={memproses} onclick={ubahPassword}>
				{memproses ? 'Menyimpan…' : 'Simpan Password Baru'}
			</button>
		{/snippet}
	</Sheet>
{/if}
