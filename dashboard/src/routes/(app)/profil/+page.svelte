<script lang="ts">
	import { goto } from '$app/navigation';
	import { api, ApiError } from '#lib/api/client';
	import { avatarVersi, logout, session } from '#lib/stores/session.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Avatar from '#lib/components/Avatar.svelte';

	let lama = $state('');
	let baru = $state('');
	let ulang = $state('');
	let tampilLama = $state(false);
	let tampilBaru = $state(false);
	let tampilUlang = $state(false);
	let menyimpan = $state(false);
	let infoPassword = $state<string | null>(null);
	let errorPassword = $state<string | null>(null);

	const pengguna = $derived(session.user);

	const LABEL_PERAN: Record<string, string> = {
		admin_sistem: 'Admin Sistem',
		admin_polda: 'Admin Polda',
		admin_satker_polda: 'Admin Satker Polda',
		admin_polres: 'Admin Polres',
		admin_satker_polres: 'Admin Satker Polres',
		pimpinan: 'Pimpinan',
		pimpinan_polda: 'Pimpinan Polda',
		pimpinan_satker_polda: 'Pimpinan Satker Polda',
		pimpinan_polres: 'Pimpinan Polres',
		pimpinan_satker_polres: 'Pimpinan Satker Polres',
		atasan: 'Atasan Langsung',
		personel: 'Personel'
	};

	function labelPeran(peran: string) {
		return LABEL_PERAN[peran] ?? peran;
	}


	async function ubahPassword(event: SubmitEvent) {
		event.preventDefault();
		errorPassword = null;
		infoPassword = null;

		if (baru.length < 8) {
			errorPassword = 'Password baru minimal 8 karakter.';
			return;
		}
		if (!/[A-Za-z]/.test(baru) || !/\d/.test(baru)) {
			errorPassword = 'Password baru harus mengandung huruf dan angka.';
			return;
		}
		if (baru !== ulang) {
			errorPassword = 'Konfirmasi password baru tidak sama.';
			return;
		}
		if (baru === lama) {
			errorPassword = 'Password baru harus berbeda dari password lama.';
			return;
		}

		menyimpan = true;
		try {
			await api('/auth/change-password', {
				method: 'POST',
				body: { old_password: lama, new_password: baru }
			});
			infoPassword = 'Password berhasil diubah. Silakan login kembali.';
			await logout().catch(() => {});
			await goto('/login?ubah=password', { replaceState: true });
		} catch (err) {
			errorPassword = err instanceof ApiError ? err.message : 'Gagal mengubah password';
		} finally {
			menyimpan = false;
		}
	}

</script>

<svelte:head><title>Profil Saya — Penilaian Kinerja</title></svelte:head>

<div class="space-y-4">
	<div class="card p-5">
		<div class="flex flex-wrap items-center gap-5">
			<div class="shrink-0">
				<Avatar
					pengguna={pengguna}
					size={96}
					versi={avatarVersi.nilai}
					class="ring-4 ring-white shadow"
				/>
			</div>
			<div class="min-w-0 flex-1">
				<h2 class="text-lg font-semibold text-slate-800">{pengguna?.nama ?? '-'}</h2>
				<p class="text-sm text-slate-500">
					{pengguna?.pangkat ?? '-'} · {pengguna?.jabatan ?? '-'}
				</p>
				<p class="text-xs text-slate-500">
					{pengguna?.nrp ? `NRP ${pengguna.nrp}` : `Username ${pengguna?.username ?? '-'}`} ·
					{pengguna?.satker_nama ?? '-'}
				</p>
				<div class="mt-2 flex flex-wrap gap-1">
					{#each pengguna?.roles ?? [] as peran}
						<span class="rounded-full bg-slate-100 px-2 py-0.5 text-[11px] text-slate-600">
							{labelPeran(peran)}
						</span>
					{/each}
				</div>
				<p class="mt-3 text-xs text-slate-500">
					Foto profil/avatar mengikuti foto wajah pertama yang diunggah melalui Data Personel atau
					aplikasi mobile.
				</p>
			</div>
		</div>

		{#if pengguna?.must_change_password}
			<p class="mt-4 rounded-lg bg-amber-50 px-3 py-2 text-sm text-amber-800 ring-1 ring-amber-200">
				Anda diwajibkan mengganti password.
			</p>
		{/if}
	</div>

	<div class="max-w-2xl">
		<div class="card space-y-3 p-5">
			<div>
				<h3 class="text-sm font-semibold text-slate-800">Ganti Password</h3>
				<p class="text-xs text-slate-500">
					Minimal 8 karakter dan mengandung huruf serta angka. Setelah berhasil, Anda akan
					diminta login kembali.
				</p>
			</div>

			{#if infoPassword}
				<p class="rounded-lg bg-emerald-50 px-3 py-2 text-sm text-emerald-700 ring-1 ring-emerald-200">
					{infoPassword}
				</p>
			{/if}
			{#if errorPassword}
				<p class="rounded-lg bg-rose-50 px-3 py-2 text-sm text-rose-700 ring-1 ring-rose-200">
					{errorPassword}
				</p>
			{/if}

			<form class="space-y-3" onsubmit={ubahPassword}>
				<div>
					<label class="label" for="pass-lama">Password Lama</label>
					<div class="relative">
						<input
							id="pass-lama"
							class="input pr-10"
							type={tampilLama ? 'text' : 'password'}
							autocomplete="current-password"
							bind:value={lama}
							required
						/>
						<button
							type="button"
							class="absolute top-1/2 right-2 -translate-y-1/2 rounded p-1 text-slate-400 hover:text-slate-600"
							onclick={() => (tampilLama = !tampilLama)}
							aria-label={tampilLama ? 'Sembunyikan password lama' : 'Tampilkan password lama'}
						>
							<Icon name={tampilLama ? 'eyeOff' : 'eye'} size={16} />
						</button>
					</div>
				</div>

				<div>
					<label class="label" for="pass-baru">Password Baru</label>
					<div class="relative">
						<input
							id="pass-baru"
							class="input pr-10"
							type={tampilBaru ? 'text' : 'password'}
							autocomplete="new-password"
							bind:value={baru}
							required
						/>
						<button
							type="button"
							class="absolute top-1/2 right-2 -translate-y-1/2 rounded p-1 text-slate-400 hover:text-slate-600"
							onclick={() => (tampilBaru = !tampilBaru)}
							aria-label={tampilBaru ? 'Sembunyikan password baru' : 'Tampilkan password baru'}
						>
							<Icon name={tampilBaru ? 'eyeOff' : 'eye'} size={16} />
						</button>
					</div>
				</div>

				<div>
					<label class="label" for="pass-ulang">Ulangi Password Baru</label>
					<div class="relative">
						<input
							id="pass-ulang"
							class="input pr-10"
							type={tampilUlang ? 'text' : 'password'}
							autocomplete="new-password"
							bind:value={ulang}
							required
						/>
						<button
							type="button"
							class="absolute top-1/2 right-2 -translate-y-1/2 rounded p-1 text-slate-400 hover:text-slate-600"
							onclick={() => (tampilUlang = !tampilUlang)}
							aria-label={tampilUlang ? 'Sembunyikan konfirmasi password' : 'Tampilkan konfirmasi password'}
						>
							<Icon name={tampilUlang ? 'eyeOff' : 'eye'} size={16} />
						</button>
					</div>
				</div>

				<button class="btn btn-primary w-full" type="submit" disabled={menyimpan}>
					<Icon name="check" size={16} />
					{menyimpan ? 'Menyimpan…' : 'Simpan Password Baru'}
				</button>
			</form>
		</div>
	</div>
</div>
