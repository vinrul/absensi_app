<script lang="ts">
	import { onMount } from 'svelte';
	import type { Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { adalahSuperuser, logout, pulihkanSesi, session } from '#lib/stores/session.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import JamServer from '#lib/components/JamServer.svelte';

	let { children }: { children?: Snippet } = $props();

	let siap = $state(false);

	const menu = [
		{ href: '/dashboard', label: 'Dashboard', icon: 'dashboard' },
		{ href: '/personel', label: 'Anggota Robot', icon: 'users' },
		{ href: '/jadwal', label: 'Jadwal Robot', icon: 'absensi' },
		{ href: '/absensi', label: 'Kelola Absensi', icon: 'clock' },
		{ href: '/aktivitas', label: 'Aktivitas Robot', icon: 'trend' }
	];

	function aktif(href: string) {
		return page.url.pathname === href || page.url.pathname.startsWith(href + '/');
	}

	const judulHalaman = $derived(
		menu.find((item) => aktif(item.href))?.label ?? 'Robot Absensi'
	);

	$effect(() => {
		if (!siap) return;
		if (!adalahSuperuser()) {
			void goto('/login', { replaceState: true });
		}
	});

	onMount(async () => {
		const masuk = await pulihkanSesi();
		if (!masuk) {
			await logout().catch(() => {});
			goto('/login', { replaceState: true });
			return;
		}
		siap = true;
	});

	async function keluar() {
		await logout();
		await goto('/login', { replaceState: true });
	}
</script>

{#if !siap}
	<div class="flex min-h-screen items-center justify-center text-sm text-slate-500">
		Memuat sesi…
	</div>
{:else}
	<div class="min-h-screen">
		<header
			class="sticky top-0 z-40 border-b border-indigo-100/70 bg-white/85 backdrop-blur-xl"
		>
			<div class="mx-auto flex max-w-7xl flex-col gap-2.5 px-4 py-3 lg:px-8">
				<div class="flex items-center gap-3">
					<a href="/dashboard" class="flex shrink-0 items-center gap-3">
						<span
							class="flex size-10 items-center justify-center rounded-2xl bg-gradient-to-br from-indigo-600 to-cyan-500 text-white shadow-lg shadow-indigo-500/25"
						>
							<Icon name="robot" size={21} />
						</span>
						<span class="leading-tight">
							<span class="block text-sm font-extrabold tracking-tight text-indigo-950">
								Robot Absensi
							</span>
							<span
								class="block text-[10px] font-semibold tracking-[0.18em] text-indigo-400 uppercase"
							>
								SIAP Bali · Superuser
							</span>
						</span>
					</a>

					<div class="ml-auto flex min-w-0 items-center gap-2 sm:gap-3">
						<JamServer />
						<div
							class="hidden items-center gap-2.5 rounded-full border border-slate-200 bg-white py-1 pr-3 pl-1 sm:flex"
						>
							<span
								class="flex size-8 items-center justify-center rounded-full bg-gradient-to-br from-indigo-600 to-violet-500 text-xs font-bold text-white"
							>
								{(session.user?.nama ?? 'S').slice(0, 1).toUpperCase()}
							</span>
							<span class="leading-tight">
								<span class="block max-w-32 truncate text-xs font-semibold text-slate-800">
									{session.user?.nama ?? '-'}
								</span>
								<span class="block max-w-32 truncate text-[10px] text-slate-400">
									{session.user?.username ?? 'Superuser'}
								</span>
							</span>
						</div>
						<button
							type="button"
							class="btn btn-ghost shrink-0 border border-slate-200 px-3 py-2 text-xs"
							onclick={keluar}
							title="Keluar"
						>
							<Icon name="logout" size={15} />
							<span class="hidden sm:inline">Keluar</span>
						</button>
					</div>
				</div>

				<nav
					class="flex items-center gap-1 overflow-x-auto border-t border-indigo-50 pt-2 pb-0.5"
					aria-label="Navigasi utama"
				>
					{#each menu as item (item.href)}
						<a
							href={item.href}
							aria-current={aktif(item.href) ? 'page' : undefined}
							class="flex shrink-0 items-center gap-2 rounded-full px-3.5 py-1.5 text-sm font-medium transition-colors {aktif(
								item.href
							)
								? 'bg-indigo-600 text-white shadow-md shadow-indigo-600/25'
								: 'text-slate-600 hover:bg-indigo-50 hover:text-indigo-700'}"
						>
							<Icon name={item.icon} size={16} />
							<span>{item.label}</span>
						</a>
					{/each}
				</nav>
			</div>
		</header>

		<main class="mx-auto w-full max-w-7xl px-4 py-6 lg:px-8 lg:py-8">
			<div class="mb-5 flex flex-wrap items-end justify-between gap-2">
				<div>
					<p class="text-[11px] font-bold tracking-[0.22em] text-cyan-600 uppercase">
						Panel Kendali
					</p>
					<h1 class="text-2xl font-extrabold tracking-tight text-indigo-950">
						{judulHalaman}
					</h1>
				</div>
				<p class="text-xs text-slate-500">
					Aplikasi Robot Absensi terpisah · hanya superuser
				</p>
			</div>
			{@render children?.()}
		</main>
	</div>
{/if}
