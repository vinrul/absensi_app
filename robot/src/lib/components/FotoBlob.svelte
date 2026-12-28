<script lang="ts">
	import { apiBlobUrl } from '#lib/api/client';

	let {
		src,
		alt = 'Foto',
		class: kelas = ''
	}: {
		src?: string | null;
		alt?: string;
		class?: string;
	} = $props();

	let url = $state<string | null>(null);
	let gagal = $state(false);

	$effect(() => {
		let batal = false;
		url = null;
		gagal = false;
		if (!src) return;
		apiBlobUrl(src)
			.then((hasil) => {
				if (!batal) url = hasil;
			})
			.catch(() => {
				if (!batal) gagal = true;
			});
		return () => {
			batal = true;
		};
	});
</script>

{#if url}
	<img {src} {alt} class={kelas} />
{:else if gagal}
	<div
		class="{kelas} flex items-center justify-center bg-slate-100 text-[10px] text-slate-400"
		title="Foto gagal dimuat"
	>
		Gagal
	</div>
{:else}
	<div
		class="{kelas} flex items-center justify-center bg-slate-100 text-[10px] text-slate-400"
	>
		…
	</div>
{/if}
