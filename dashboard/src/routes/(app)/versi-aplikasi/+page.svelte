<script lang="ts">
	import { onMount } from 'svelte';
	import { api, ApiError } from '#lib/api/client';
	import { adalahAdminGlobal } from '#lib/stores/session.svelte';
	import type { KanalAplikasi, PlatformAplikasi, UploadApkHasil, VersiAplikasi } from '#lib/types';
	import Icon from '#lib/components/Icon.svelte';

	type FormVersi = {
		kunci: string;
		platform: PlatformAplikasi;
		channel: KanalAplikasi;
		judul: string;
		min_version_code: string;
		min_version_name: string;
		latest_version_code: string;
		latest_version_name: string;
		store_url: string;
		apk_url: string;
		apk_sha256: string;
		apk_size_bytes: string;
		catatan_rilis: string;
		aktif: boolean;
		diubah_oleh_nama: string | null;
		diubah_at: string | null;
	};

	const JUDUL: Record<string, string> = {
		'android/play': 'Android — Play Store',
		'android/apk': 'Android — APK (Sideload)',
		'ios/appstore': 'iOS — App Store'
	};

	let daftar = $state<FormVersi[]>([]);
	const asliMin = new Map<string, number>();
	let memuat = $state(true);
	let menyimpanKunci = $state<string | null>(null);
	let mengunggahKunci = $state<string | null>(null);
	let error = $state<string | null>(null);
	let info = $state<string | null>(null);

	const superuser = $derived(adalahAdminGlobal());

	function pesan(err: unknown) {
		return err instanceof ApiError ? err.message : 'Terjadi kesalahan';
	}

	function keForm(item: VersiAplikasi): FormVersi {
		const kunci = `${item.platform}/${item.channel}`;
		return {
			kunci,
			platform: item.platform,
			channel: item.channel,
			judul: JUDUL[kunci] ?? kunci,
			min_version_code: String(item.min_version_code),
			min_version_name: item.min_version_name,
			latest_version_code: String(item.latest_version_code),
			latest_version_name: item.latest_version_name,
			store_url: item.store_url ?? '',
			apk_url: item.apk_url ?? '',
			apk_sha256: item.apk_sha256 ?? '',
			apk_size_bytes: item.apk_size_bytes != null ? String(item.apk_size_bytes) : '',
			catatan_rilis: item.catatan_rilis ?? '',
			aktif: item.aktif,
			diubah_oleh_nama: item.diubah_oleh_nama,
			diubah_at: item.diubah_at
		};
	}

	function formatWaktu(iso: string | null) {
		if (!iso) return '—';
		return new Date(iso).toLocaleString('id-ID', {
			timeZone: 'Asia/Makassar',
			dateStyle: 'medium',
			timeStyle: 'short'
		});
	}

	function urlHttps(nilai: string) {
		return /^https:\/\/\S+$/i.test(nilai);
	}

	function urlApkSah(nilai: string) {
		return (
			urlHttps(nilai) || /^\/api\/v1\/aplikasi\/apk\/[A-Za-z0-9._-]+\.apk$/i.test(nilai)
		);
	}

	function formatBytes(nilai: number) {
		if (!Number.isFinite(nilai) || nilai <= 0) return '0 B';
		const satuan = ['B', 'KB', 'MB', 'GB'];
		const indeks = Math.min(Math.floor(Math.log(nilai) / Math.log(1024)), satuan.length - 1);
		return `${(nilai / 1024 ** indeks).toFixed(indeks === 0 ? 0 : 1)} ${satuan[indeks]}`;
	}

	async function muat() {
		memuat = true;
		error = null;
		if (!adalahAdminGlobal()) {
			error = 'Halaman ini hanya dapat diakses oleh superuser (admin sistem).';
			memuat = false;
			return;
		}
		try {
			const data = await api<VersiAplikasi[]>('/pengaturan/versi-aplikasi');
			daftar = data.map(keForm);
			asliMin.clear();
			for (const item of data) {
				asliMin.set(`${item.platform}/${item.channel}`, item.min_version_code);
			}
		} catch (err) {
			error = pesan(err);
		} finally {
			memuat = false;
		}
	}

	async function simpan(item: FormVersi) {
		error = null;
		info = null;

		const min = Number(item.min_version_code);
		const latest = Number(item.latest_version_code);
		if (!Number.isInteger(min) || min < 1) {
			error = `${item.judul}: versi minimum harus bilangan bulat minimal 1.`;
			return;
		}
		if (!Number.isInteger(latest) || latest < 1) {
			error = `${item.judul}: versi terbaru harus bilangan bulat minimal 1.`;
			return;
		}
		if (min > latest) {
			error = `${item.judul}: versi minimum tidak boleh lebih tinggi dari versi terbaru.`;
			return;
		}
		if (!item.min_version_name.trim() || !item.latest_version_name.trim()) {
			error = `${item.judul}: nama versi minimum dan terbaru wajib diisi.`;
			return;
		}
		if (item.store_url.trim() && !urlHttps(item.store_url.trim())) {
			error = `${item.judul}: URL toko harus diawali https://.`;
			return;
		}
		if (item.channel === 'apk') {
			if (!item.apk_url.trim()) {
				error = `${item.judul}: URL APK wajib diisi.`;
				return;
			}
			if (!urlApkSah(item.apk_url.trim())) {
				error = `${item.judul}: URL APK harus diawali https:// atau unggah berkas APK.`;
				return;
			}
			const sha = item.apk_sha256.trim();
			if (sha && !/^[0-9a-fA-F]{64}$/.test(sha)) {
				error = `${item.judul}: SHA-256 APK harus 64 karakter heksadesimal.`;
				return;
			}
			const ukuranTeks = item.apk_size_bytes.trim();
			if (ukuranTeks && (!Number.isInteger(Number(ukuranTeks)) || Number(ukuranTeks) <= 0)) {
				error = `${item.judul}: ukuran APK harus bilangan bulat lebih besar dari 0.`;
				return;
			}
		}

		const minSebelumnya = asliMin.get(item.kunci) ?? min;
		if (
			min > minSebelumnya &&
			!window.confirm(
				`Versi minimum akan dinaikkan dari ${minSebelumnya} ke ${min}. Personel dengan versi di bawah ${item.min_version_name} akan langsung ditolak login dan absen saat penegakan aktif. Lanjutkan?`
			)
		) {
			return;
		}

		menyimpanKunci = item.kunci;
		try {
			const body = {
				min_version_code: min,
				min_version_name: item.min_version_name.trim(),
				latest_version_code: latest,
				latest_version_name: item.latest_version_name.trim(),
				store_url: item.store_url.trim() || null,
				apk_url: item.channel === 'apk' ? item.apk_url.trim() : null,
				apk_sha256:
					item.channel === 'apk' ? item.apk_sha256.trim().toLowerCase() || null : null,
				apk_size_bytes:
					item.channel === 'apk' && item.apk_size_bytes.trim()
						? Number(item.apk_size_bytes)
						: null,
				catatan_rilis: item.catatan_rilis.trim() || null,
				aktif: item.aktif
			};
			const hasil = await api<VersiAplikasi>(
				`/pengaturan/versi-aplikasi/${item.platform}/${item.channel}`,
				{ method: 'PUT', body }
			);
			const baru = keForm(hasil);
			daftar = daftar.map((baris) => (baris.kunci === item.kunci ? baru : baris));
			asliMin.set(item.kunci, hasil.min_version_code);
			info = `${item.judul} berhasil disimpan.`;
		} catch (err) {
			error = pesan(err);
		} finally {
			menyimpanKunci = null;
		}
	}

	async function unggahApk(item: FormVersi, event: Event) {
		const input = event.currentTarget as HTMLInputElement;
		const berkas = input.files?.[0];
		if (!berkas) return;
		error = null;
		info = null;
		if (!berkas.name.toLowerCase().endsWith('.apk')) {
			error = 'Pilih berkas dengan ekstensi .apk.';
			input.value = '';
			return;
		}
		if (berkas.size > 128 * 1024 * 1024) {
			error = 'Ukuran APK maksimal 128 MB.';
			input.value = '';
			return;
		}
		mengunggahKunci = item.kunci;
		try {
			const form = new FormData();
			form.append('file', berkas);
			const hasil = await api<UploadApkHasil>('/pengaturan/versi-aplikasi/upload-apk', {
				method: 'POST',
				body: form
			});
			item.apk_url = hasil.apk_url;
			item.apk_sha256 = hasil.apk_sha256;
			item.apk_size_bytes = String(hasil.apk_size_bytes);
			info = `APK ${berkas.name} (${formatBytes(hasil.apk_size_bytes)}) terunggah. Klik Simpan untuk menerapkan kebijakan kanal APK.`;
		} catch (err) {
			error = pesan(err);
		} finally {
			mengunggahKunci = null;
			input.value = '';
		}
	}

	onMount(muat);
</script>

<svelte:head><title>Versi Aplikasi — SIAP Bali</title></svelte:head>

<div class="space-y-4">
	<div class="card flex items-start gap-3 p-4">
		<div class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-navy-100 text-navy-800">
			<Icon name="pengaturan" size={20} />
		</div>
		<div>
			<h1 class="text-sm font-semibold text-slate-800">Pengaturan Versi Aplikasi</h1>
			<p class="mt-1 text-xs leading-relaxed text-slate-500">
				Atur versi minimum dan versi terbaru aplikasi Android (Play Store / APK) dan iOS (App
				Store). Hanya dapat diubah oleh <strong>superuser</strong> (admin sistem). Personel
				dengan versi di bawah minimum akan ditolak login, refresh, absensi, strong point, dan
				tracking saat penegakan aktif.
			</p>
		</div>
	</div>

	<p class="rounded-lg bg-sky-50 px-4 py-2 text-xs text-sky-700 ring-1 ring-sky-200">
		Penegakan mengikuti saklar server <code>APP__VERSION_GATE_ENABLED</code> (default
		<code>false</code>). Bila saklar masih <code>false</code>, klien baru hanya menerima
		informasi versi dan belum ada penolakan HTTP 426; isi versi minimum dan pastikan semua kanal
		sudah merilis aplikasi yang mengenali header versi sebelum saklar dinyalakan.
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

	{#if memuat}
		<p class="card p-4 text-sm text-slate-500">Memuat kebijakan versi…</p>
	{:else if superuser}
		{#if daftar.length === 0}
			<p class="card p-4 text-sm text-slate-500">
				Belum ada kebijakan versi. Pastikan migrasi database terbaru sudah dijalankan.
			</p>
		{/if}

		{#each daftar as item (item.kunci)}
			<section class="card space-y-4 p-4">
				<div class="flex flex-wrap items-start justify-between gap-2">
					<div>
						<h2 class="text-sm font-semibold text-slate-800">{item.judul}</h2>
						<p class="mt-1 text-xs text-slate-500">
							Platform <code>{item.platform}</code> · kanal <code>{item.channel}</code>
						</p>
					</div>
					<label class="flex items-center gap-2 text-xs font-medium text-slate-700">
						<input type="checkbox" bind:checked={item.aktif} />
						<span
							class={item.aktif
								? 'rounded-full bg-emerald-100 px-2 py-0.5 text-emerald-700'
								: 'rounded-full bg-slate-100 px-2 py-0.5 text-slate-500'}
						>
							{item.aktif ? 'Penegakan aktif' : 'Penegakan nonaktif'}
						</span>
					</label>
				</div>

				<div class="grid gap-3 md:grid-cols-2">
					<div>
						<label class="label" for={`min-code-${item.kunci}`}>Versi minimum (code)</label>
						<input
							id={`min-code-${item.kunci}`}
							type="number"
							min="1"
							step="1"
							class="input w-full"
							bind:value={item.min_version_code}
						/>
					</div>
					<div>
						<label class="label" for={`min-name-${item.kunci}`}>Versi minimum (nama)</label>
						<input
							id={`min-name-${item.kunci}`}
							type="text"
							class="input w-full"
							placeholder="1.6.0"
							bind:value={item.min_version_name}
						/>
					</div>
					<div>
						<label class="label" for={`latest-code-${item.kunci}`}>Versi terbaru (code)</label>
						<input
							id={`latest-code-${item.kunci}`}
							type="number"
							min="1"
							step="1"
							class="input w-full"
							bind:value={item.latest_version_code}
						/>
					</div>
					<div>
						<label class="label" for={`latest-name-${item.kunci}`}>Versi terbaru (nama)</label>
						<input
							id={`latest-name-${item.kunci}`}
							type="text"
							class="input w-full"
							placeholder="1.6.0"
							bind:value={item.latest_version_name}
						/>
					</div>
				</div>

				{#if item.channel === 'apk'}
					<div class="space-y-3">
						<div class="rounded-lg border border-dashed border-slate-300 bg-slate-50 p-3">
							<p class="text-xs font-medium text-slate-700">Unggah APK langsung</p>
							<p class="mt-1 text-[11px] leading-relaxed text-slate-500">
								Pilih berkas <code>.apk</code> (maks. 128 MB). Server menyimpan berkas,
								menghitung SHA-256 dan ukuran, lalu mengisi URL APK otomatis. Klik
								<strong>Simpan</strong> untuk menerapkan.
							</p>
							<div class="mt-2 flex flex-wrap items-center gap-2">
								<label
									class="btn btn-ghost cursor-pointer border border-slate-300"
									class:pointer-events-none={mengunggahKunci === item.kunci}
									class:opacity-60={mengunggahKunci === item.kunci}
								>
									<Icon name={mengunggahKunci === item.kunci ? 'clock' : 'upload'} size={16} />
									{mengunggahKunci === item.kunci ? 'Mengunggah APK…' : 'Pilih & Unggah APK'}
									<input
										type="file"
										accept=".apk,application/vnd.android.package-archive"
										class="sr-only"
										disabled={mengunggahKunci === item.kunci}
										onchange={(event) => unggahApk(item, event)}
									/>
								</label>
								{#if item.apk_url}
									<a
										class="text-xs font-medium text-navy-700 underline"
										href={item.apk_url}
										target="_blank"
										rel="noreferrer"
									>
										Buka berkas APK
									</a>
								{/if}
							</div>
						</div>
						<div>
							<label class="label" for={`apk-url-${item.kunci}`}>URL APK (HTTPS atau hasil unggahan)</label>
							<input
								id={`apk-url-${item.kunci}`}
								type="url"
								class="input w-full"
								placeholder="https://absensi.jagradewata.id/download/siap-bali-1.6.0.apk"
								bind:value={item.apk_url}
							/>
						</div>
						<div class="grid gap-3 md:grid-cols-2">
							<div>
								<label class="label" for={`apk-sha-${item.kunci}`}>SHA-256 APK (64 hex)</label>
								<input
									id={`apk-sha-${item.kunci}`}
									type="text"
									class="input w-full font-mono text-xs"
									placeholder="Opsional; 64 karakter heksadesimal"
									bind:value={item.apk_sha256}
								/>
							</div>
							<div>
								<label class="label" for={`apk-size-${item.kunci}`}>Ukuran APK (byte)</label>
								<input
									id={`apk-size-${item.kunci}`}
									type="number"
									min="1"
									step="1"
									class="input w-full"
									placeholder="65500000"
									bind:value={item.apk_size_bytes}
								/>
							</div>
						</div>
					</div>
				{:else}
					<div>
						<label class="label" for={`store-url-${item.kunci}`}>URL toko aplikasi (HTTPS)</label>
						<input
							id={`store-url-${item.kunci}`}
							type="url"
							class="input w-full"
							placeholder="https://play.google.com/store/apps/details?id=..."
							bind:value={item.store_url}
						/>
					</div>
				{/if}

				<div>
					<label class="label" for={`catatan-${item.kunci}`}>Catatan rilis</label>
					<textarea
						id={`catatan-${item.kunci}`}
						class="input min-h-20 w-full"
						placeholder="Perbaikan yang wajib diketahui personel sebelum memperbarui"
						bind:value={item.catatan_rilis}
					></textarea>
				</div>

				<div class="flex flex-wrap items-center justify-between gap-3 border-t border-slate-100 pt-3">
					<p class="text-xs text-slate-500">
						{#if item.diubah_at}
							Terakhir diubah oleh {item.diubah_oleh_nama ?? 'Superuser'} · {formatWaktu(
								item.diubah_at
							)} WITA
						{:else}
							Belum pernah diubah.
						{/if}
					</p>
					<button
						class="btn btn-primary"
						disabled={menyimpanKunci === item.kunci}
						onclick={() => simpan(item)}
					>
						<Icon name="check" size={16} />
						{menyimpanKunci === item.kunci ? 'Menyimpan…' : 'Simpan'}
					</button>
				</div>
			</section>
		{/each}
	{/if}
</div>
