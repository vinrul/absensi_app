<script lang="ts">
	import Badge from './Badge.svelte';

	let {
		skor = null,
		lulus = null,
		model = null,
		ringkas = false,
		tampilKosong = false
	}: {
		skor?: number | null;
		lulus?: boolean | null;
		model?: string | null;
		/** Label pendek untuk sel matriks (FM 0.82 / FM gagal). */
		ringkas?: boolean;
		/** Tampilkan badge abu-abu bila data face match tidak tersedia. */
		tampilKosong?: boolean;
	} = $props();

	const angka = $derived(skor === null || skor === undefined ? '' : skor.toFixed(2));
	const judul = $derived.by(() => {
		if (lulus === true) {
			const bagian = ['Face match lulus'];
			if (angka) bagian.push(`skor cosine ${angka}`);
			if (model) bagian.push(`model ${model}`);
			return bagian.join(' · ');
		}
		if (lulus === false) {
			return angka
				? `Face match tidak cocok (skor cosine ${angka})`
				: 'Face match gagal atau selfie tanpa wajah terdeteksi';
		}
		return 'Face match belum tersedia (belum ada embedding referensi, sidecar mati, atau data lama)';
	});
</script>

{#if lulus === true}
	<span title={judul}>
		<Badge tone="green">
			{ringkas ? `FM ${angka || 'cocok'}` : `Face match ${angka || 'cocok'}`}
		</Badge>
	</span>
{:else if lulus === false}
	<span title={judul}>
		<Badge tone="red">
			{ringkas ? 'FM gagal' : `Face match gagal${angka ? ` ${angka}` : ''}`}
		</Badge>
	</span>
{:else if tampilKosong}
	<span title={judul}>
		<Badge tone="slate">{ringkas ? 'FM —' : 'Face match —'}</Badge>
	</span>
{:else}
	<span class="text-xs text-slate-400" title={judul}>-</span>
{/if}
