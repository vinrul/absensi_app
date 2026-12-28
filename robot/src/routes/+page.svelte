<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { logout, pulihkanSesi } from '#lib/stores/session.svelte';

	onMount(async () => {
		if (await pulihkanSesi()) {
			goto('/dashboard', { replaceState: true });
			return;
		}
		await logout().catch(() => {});
		goto('/login', { replaceState: true });
	});
</script>

<div class="flex min-h-screen items-center justify-center text-sm text-slate-500">Memuat…</div>
