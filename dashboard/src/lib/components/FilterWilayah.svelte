<script lang="ts">
	import { adalahAdminPenuh } from '#lib/stores/session.svelte';
	import { daftarPolda, daftarPolres } from '#lib/satker';
	import type { Satker } from '#lib/types';

	let {
		satkerList,
		poldaId = $bindable(''),
		polresId = $bindable(''),
		idPrefix = 'wilayah',
		onchange
	}: {
		satkerList: Satker[];
		poldaId?: string;
		polresId?: string;
		idPrefix?: string;
		onchange?: () => void;
	} = $props();

	const tampil = $derived(adalahAdminPenuh());
	const opsiPolda = $derived(daftarPolda(satkerList));
	const opsiPolres = $derived(daftarPolres(satkerList, poldaId));

	function gantiPolda() {
		if (polresId && !opsiPolres.some((s) => s.id === polresId)) polresId = '';
		onchange?.();
	}

	function gantiPolres() {
		onchange?.();
	}
</script>

{#if tampil && opsiPolda.length > 0}
	<div class="min-w-44">
		<label class="label" for="{idPrefix}-polda">Polda</label>
		<select id="{idPrefix}-polda" class="input" bind:value={poldaId} onchange={gantiPolda}>
			<option value="">Semua Polda</option>
			{#each opsiPolda as s (s.id)}
				<option value={s.id}>{s.nama}</option>
			{/each}
		</select>
	</div>
	{#if opsiPolres.length > 0}
		<div class="min-w-48">
			<label class="label" for="{idPrefix}-polres">Polres</label>
			<select id="{idPrefix}-polres" class="input" bind:value={polresId} onchange={gantiPolres}>
				<option value="">Semua Polres</option>
				{#each opsiPolres as s (s.id)}
					<option value={s.id}>{s.nama}</option>
				{/each}
			</select>
		</div>
	{/if}
{/if}
