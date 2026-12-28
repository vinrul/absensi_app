<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { adalahSuperuser, login, logout, pulihkanSesi } from '#lib/stores/session.svelte';
	import { ApiError } from '#lib/api/client';
	import Icon from '#lib/components/Icon.svelte';

	let username = $state('');
	let password = $state('');
	let memuat = $state(false);
	let error = $state<string | null>(null);
	let tampilkanPassword = $state(false);

	const fitur = [
		{ icon: 'users', teks: 'Personel dipilih langsung dari data master personel' },
		{ icon: 'clock', teks: 'Jam absensi acak dalam rentang dinas kantor' },
		{ icon: 'pin', teks: 'Lokasi acak dalam radius titik dinas satker' },
		{ icon: 'image', teks: 'Foto referensi dipotong pas wajah dan divariasikan' }
	];

	onMount(async () => {
		if (await pulihkanSesi()) {
			goto('/dashboard', { replaceState: true });
		}
	});

	async function kirim(event: SubmitEvent) {
		event.preventDefault();
		error = null;
		memuat = true;
		try {
			const user = await login(username.trim(), password);
			if (!adalahSuperuser(user)) {
				await logout().catch(() => {});
				error = 'Aplikasi Robot Absensi hanya dapat diakses superuser (admin sistem).';
				return;
			}
			await goto('/dashboard', { replaceState: true });
		} catch (err) {
			error =
				err instanceof ApiError
					? err.message
					: 'Tidak dapat terhubung ke server. Periksa koneksi Anda.';
		} finally {
			memuat = false;
		}
	}
</script>

<svelte:head>
	<title>Masuk — Robot Absensi SIAP Bali</title>
</svelte:head>

<div
	class="relative flex min-h-screen items-center justify-center overflow-hidden bg-slate-950 px-4 py-8"
>
	<div
		class="pointer-events-none absolute -top-40 -left-32 size-[34rem] rounded-full bg-indigo-600/35 blur-3xl"
	></div>
	<div
		class="pointer-events-none absolute -right-24 -bottom-48 size-[32rem] rounded-full bg-cyan-500/25 blur-3xl"
	></div>
	<div
		class="pointer-events-none absolute inset-0 bg-[radial-gradient(circle_at_center,rgba(255,255,255,0.06)_1px,transparent_1px)] [background-size:26px_26px]"
	></div>

	<div
		class="relative grid w-full max-w-5xl overflow-hidden rounded-3xl border border-white/10 bg-white shadow-2xl shadow-indigo-950/50 lg:grid-cols-[1.05fr_0.95fr]"
	>
		<div
			class="relative hidden flex-col justify-between overflow-hidden bg-gradient-to-br from-indigo-950 via-indigo-900 to-cyan-900 p-10 text-white lg:flex"
		>
			<div class="pointer-events-none absolute inset-0 opacity-20">
				<div class="absolute -top-24 -right-20 size-80 rounded-full border-[22px] border-cyan-400"></div>
				<div class="absolute -bottom-32 -left-20 size-80 rounded-full border-[22px] border-indigo-400"></div>
			</div>

			<div class="relative">
				<div class="flex items-center gap-3">
					<span
						class="flex size-14 items-center justify-center rounded-2xl bg-white/10 ring-1 ring-white/20"
					>
						<img src="/siap_bali_rev.png" alt="Logo SIAP Bali" class="h-11 w-auto" />
					</span>
					<div>
						<p class="text-sm font-bold tracking-[0.22em] text-cyan-300 uppercase">
							Robot Absensi
						</p>
						<p class="text-xs text-indigo-200">SIAP Bali · Polda Bali</p>
					</div>
				</div>

				<h1 class="mt-12 max-w-md text-3xl leading-tight font-extrabold tracking-tight lg:text-4xl">
					Kendali Absensi Otomatis
				</h1>
				<p class="mt-4 max-w-md text-sm leading-relaxed text-indigo-100/85">
					Kelola personel yang absensinya dicatat otomatis oleh robot pada jam acak di
					rentang dinas kantor, serta susun jadwal PH, operasi, dan izin/cuti/sakit.
				</p>
				<ul class="mt-8 grid max-w-md gap-2.5 text-xs text-indigo-100">
					{#each fitur as item (item.teks)}
						<li class="flex items-center gap-2.5 rounded-xl bg-white/[0.07] px-3 py-2.5 ring-1 ring-white/10">
							<span
								class="flex size-6 shrink-0 items-center justify-center rounded-lg bg-cyan-400/20 text-cyan-200"
							>
								<Icon name={item.icon} size={14} />
							</span>
							<span>{item.teks}</span>
						</li>
					{/each}
				</ul>
			</div>

			<p class="relative mt-10 text-[11px] text-indigo-300/80">
				Data personel bersifat rahasia. Akses hanya untuk superuser berwenang.
			</p>
		</div>

		<div class="flex flex-col justify-center p-8 sm:p-10 lg:p-12">
			<div class="mb-8 flex items-center gap-3 lg:hidden">
				<img src="/siap_bali_rev.png" alt="Logo SIAP Bali" class="h-12 w-auto" />
				<div>
					<p class="text-xs font-bold tracking-[0.2em] text-indigo-600 uppercase">Robot Absensi</p>
					<p class="text-[11px] text-slate-500">SIAP Bali · Polda Bali</p>
				</div>
			</div>

			<form class="w-full" onsubmit={kirim}>
				<span
					class="inline-flex items-center gap-1.5 rounded-full bg-indigo-50 px-2.5 py-1 text-[10px] font-bold tracking-wider text-indigo-600 uppercase ring-1 ring-indigo-100"
				>
					<Icon name="robot" size={12} />
					Akses Superuser
				</span>
				<h2 class="mt-4 text-2xl font-extrabold tracking-tight text-slate-900">
					Masuk ke Panel Robot
				</h2>
				<p class="mt-1.5 text-sm text-slate-500">
					Gunakan username dan password superuser (admin sistem) yang sudah terdaftar.
				</p>

				{#if error}
					<div
						class="mt-5 flex items-start gap-2 rounded-xl bg-rose-50 px-3 py-2.5 text-sm text-rose-700 ring-1 ring-rose-200"
					>
						<Icon name="alert" size={16} class="mt-0.5 shrink-0" />
						<span>{error}</span>
					</div>
				{/if}

				<div class="mt-6">
					<label class="label" for="username">Username Superuser</label>
					<input
						id="username"
						class="input"
						autocomplete="username"
						placeholder="contoh: superuser"
						bind:value={username}
						required
					/>
				</div>

				<div class="mt-4">
					<label class="label" for="password">Password</label>
					<div class="relative">
						<input
							id="password"
							class="input pr-10"
							type={tampilkanPassword ? 'text' : 'password'}
							autocomplete="current-password"
							placeholder="••••••••"
							bind:value={password}
							required
						/>
						<button
							type="button"
							class="absolute top-1/2 right-2 -translate-y-1/2 rounded-lg p-1.5 text-slate-400 hover:bg-indigo-50 hover:text-indigo-600"
							onclick={() => (tampilkanPassword = !tampilkanPassword)}
							aria-label="Tampilkan password"
						>
							<Icon name={tampilkanPassword ? 'eyeOff' : 'eye'} size={16} />
						</button>
					</div>
				</div>

				<button class="btn btn-primary mt-6 w-full py-2.5" type="submit" disabled={memuat}>
					{memuat ? 'Memproses…' : 'Masuk'}
				</button>

				<p class="mt-6 text-center text-xs text-slate-400">
					Akun selain superuser akan ditolak oleh server.
				</p>
			</form>
		</div>
	</div>
</div>
