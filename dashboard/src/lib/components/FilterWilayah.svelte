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
	const opsiPolres = $derived(daftarPolres(satkerList, ''));
	const adaOpsi = $derived(opsiPolda.length > 0 || opsiPolres.length > 0);
	const wilayahDipilih = $derived(polresId || poldaId);

	function gantiWilayah(event: Event) {
		const id = (event.currentTarget as HTMLSelectElement).value;
		const terpilih = satkerList.find((row) => row.id === id);
		if (terpilih?.level === 'polda') {
			poldaId = terpilih.id;
			polresId = '';
		} else if (terpilih?.level === 'polres') {
			poldaId = '';
			polresId = terpilih.id;
		} else {
			poldaId = '';
			polresId = '';
		}
		onchange?.();
	}
</script>

{#if tampil && adaOpsi}
	<div class="min-w-52">
		<label class="label" for="{idPrefix}-wilayah">Polda / Polres</label>
		<select
			id="{idPrefix}-wilayah"
			class="input"
			value={wilayahDipilih}
			onchange={gantiWilayah}
		>
			<option value="">Semua Polda / Polres</option>
			{#if opsiPolda.length > 0}
				<optgroup label="Polda">
					{#each opsiPolda as s (s.id)}
						<option value={s.id}>{s.nama}</option>
					{/each}
				</optgroup>
			{/if}
			{#if opsiPolres.length > 0}
				<optgroup label="Polres">
					{#each opsiPolres as s (s.id)}
						<option value={s.id}>{s.nama}</option>
					{/each}
				</optgroup>
			{/if}
		</select>
	</div>
{/if}
