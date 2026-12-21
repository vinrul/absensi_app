<script lang="ts">
	import Badge from '#lib/components/Badge.svelte';
	import { labelKanal, nadaKanal } from '#lib/kanal';

	let { kanal, kecil = false }: { kanal?: string | null; kecil?: boolean } = $props();

	const label = $derived(labelKanal(kanal));
</script>

{#if label}
	<span class={kecil ? 'inline-flex scale-90 origin-left' : ''}>
		<Badge tone={nadaKanal(kanal)}>{label}</Badge>
	</span>
{/if}
