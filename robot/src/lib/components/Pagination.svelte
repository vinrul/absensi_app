<script lang="ts">
	import Icon from './Icon.svelte';

	let {
		page,
		perPage = $bindable(25),
		total,
		onchange,
		label = 'data',
		opsiPerHalaman = [25, 50, 100]
	}: {
		page: number;
		perPage?: number;
		total: number;
		onchange: (page: number) => void;
		label?: string;
		opsiPerHalaman?: number[];
	} = $props();

	const totalHalaman = $derived(Math.max(1, Math.ceil(total / perPage)));
	const halaman = $derived(Math.min(Math.max(1, page), totalHalaman));
	const mulai = $derived(total === 0 ? 0 : (halaman - 1) * perPage + 1);
	const sampai = $derived(Math.min(halaman * perPage, total));
	const pilihan = $derived(
		[...new Set([...opsiPerHalaman, perPage])].sort((a, b) => a - b)
	);

	function gantiPerHalaman(e: Event) {
		const nilai = Number((e.currentTarget as HTMLSelectElement).value);
		if (!Number.isFinite(nilai) || nilai <= 0 || nilai === perPage) return;
		perPage = nilai;
		onchange(1);
	}
</script>

<div
	class="flex flex-wrap items-center justify-between gap-x-4 gap-y-3 border-t border-slate-100 px-4 py-3 text-sm"
>
	<div class="flex flex-wrap items-center gap-x-4 gap-y-2">
		<span class="text-slate-500">
			Menampilkan {mulai}–{sampai} dari {total} {label}
		</span>
		<label class="flex items-center gap-2 text-slate-600">
			<span class="text-xs font-medium">Tampilkan</span>
			<select
				class="input w-auto min-w-20 py-2 pr-8 text-sm"
				value={perPage}
				onchange={gantiPerHalaman}
				aria-label="Jumlah data per halaman"
			>
				{#each pilihan as jumlah (jumlah)}
					<option value={jumlah}>{jumlah}</option>
				{/each}
			</select>
		</label>
	</div>
	<div class="flex items-center gap-2">
		<button
			type="button"
			class="btn btn-ghost border border-slate-300 px-3 py-2"
			disabled={halaman <= 1}
			onclick={() => onchange(halaman - 1)}
			aria-label="Halaman sebelumnya"
		>
			<Icon name="left" size={16} />
			<span class="hidden sm:inline">Sebelumnya</span>
		</button>
		<span
			class="rounded-lg bg-slate-50 px-3 py-2 text-xs font-medium text-slate-600 ring-1 ring-slate-200"
		>
			Halaman {halaman} / {totalHalaman}
		</span>
		<button
			type="button"
			class="btn btn-ghost border border-slate-300 px-3 py-2"
			disabled={halaman >= totalHalaman}
			onclick={() => onchange(halaman + 1)}
			aria-label="Halaman berikutnya"
		>
			<span class="hidden sm:inline">Berikutnya</span>
			<Icon name="right" size={16} />
		</button>
	</div>
</div>
