<script lang="ts">
	import { onDestroy, tick } from 'svelte';
	import Icon from './Icon.svelte';

	type Opsi = {
		value: string;
		label: string;
		keterangan?: string;
		grup?: string;
	};

	/** Hasil pencarian server-side; `ada_lagi` menandakan masih ada halaman berikutnya. */
	type HasilQuery = Opsi[] | { opsi: Opsi[]; ada_lagi?: boolean };

	let {
		id,
		value = $bindable(''),
		options = [],
		placeholder = 'Pilih',
		labelKosong = null,
		disabled = false,
		pilihan = null,
		petunjuk = null,
		onchange,
		onquery,
		onpilih
	}: {
		id?: string;
		value?: string;
		options?: Opsi[];
		placeholder?: string;
		labelKosong?: string | null;
		disabled?: boolean;
		/** Opsi terpilih untuk menampilkan label saat opsi tidak ada di daftar (mode `onquery`). */
		pilihan?: Opsi | null;
		/** Catatan kecil di bawah daftar pilihan (mode `onquery`). */
		petunjuk?: string | null;
		onchange?: (nilai: string) => void;
		/** Mode pencarian server-side: dipanggil saat panel dibuka, kata kunci berubah, atau halaman berikutnya diminta. */
		onquery?: (kataKunci: string, halaman: number) => Promise<HasilQuery>;
		onpilih?: (opsi: Opsi) => void;
	} = $props();

	const idUnik = $props.id();
	const idDaftar = `daftar-${idUnik}`;

	let terbuka = $state(false);
	let kataKunci = $state('');
	let aktif = $state(0);
	let akar = $state<HTMLDivElement | null>(null);
	let tombol = $state<HTMLButtonElement | null>(null);
	let panel = $state<HTMLDivElement | null>(null);
	let inputCari = $state<HTMLInputElement | null>(null);
	let posisi = $state({ kiri: 0, atas: 0, lebar: 0 });
	let hasilCari = $state<Opsi[] | null>(null);
	let memuatCari = $state(false);
	let memuatLagi = $state(false);
	let gagalCari = $state(false);
	let gagalLagi = $state(false);
	let halamanCari = 0;
	let adaLagiCari = $state(false);
	let kataKunciCari = '';
	let daftarEl = $state<HTMLUListElement | null>(null);
	let timerCari: ReturnType<typeof setTimeout> | null = null;
	let nomorCari = 0;

	const opsiSumber = $derived(onquery ? (hasilCari ?? []) : options);

	const labelTerpilih = $derived.by(() => {
		if (!value && labelKosong !== null) return labelKosong;
		const dariOpsi = opsiSumber.find((o) => o.value === value);
		if (dariOpsi) return dariOpsi.label;
		if (pilihan && pilihan.value === value) return pilihan.label;
		return value || null;
	});

	const keteranganTerpilih = $derived.by(() => {
		const dariOpsi = opsiSumber.find((o) => o.value === value);
		if (dariOpsi?.keterangan) return dariOpsi.keterangan;
		if (pilihan && pilihan.value === value) return pilihan.keterangan ?? '';
		return '';
	});

	const opsiTampil = $derived.by(() => {
		const daftar: Opsi[] = labelKosong !== null ? [{ value: '', label: labelKosong }] : [];
		if (onquery) {
			daftar.push(...(hasilCari ?? []));
			return daftar;
		}
		daftar.push(...options);
		const dicari = kataKunci.trim().toLowerCase();
		if (!dicari) return daftar;
		return daftar.filter((o) =>
			`${o.label} ${o.value} ${o.keterangan ?? ''} ${o.grup ?? ''}`
				.toLowerCase()
				.includes(dicari)
		);
	});

	const aktifAman = $derived(opsiTampil.length ? Math.min(aktif, opsiTampil.length - 1) : -1);

	function ukur(perkiraan = false) {
		if (!akar) return;
		const kotak = akar.getBoundingClientRect();
		const tinggi = perkiraan ? 280 : (panel?.offsetHeight ?? 280);
		const ruangBawah = window.innerHeight - kotak.bottom - 8;
		const ruangAtas = kotak.top - 8;
		const diAtas = ruangBawah < tinggi && ruangAtas > ruangBawah;
		const lebar = Math.min(kotak.width, window.innerWidth - 16);
		const kiri = Math.max(8, Math.min(kotak.left, window.innerWidth - lebar - 8));
		posisi = {
			kiri,
			lebar,
			atas: diAtas ? Math.max(8, kotak.top - tinggi - 4) : kotak.bottom + 4
		};
	}

	function gulirKeAktif() {
		if (!panel || aktifAman < 0) return;
		panel.querySelector<HTMLElement>(`[data-indeks="${aktifAman}"]`)?.scrollIntoView({
			block: 'nearest'
		});
	}

	async function jalankanCari(q: string, halaman = 1, tambah = false) {
		if (!onquery) return;
		const nomor = ++nomorCari;
		if (tambah) {
			memuatLagi = true;
			gagalLagi = false;
		} else {
			memuatCari = true;
			memuatLagi = false;
			gagalCari = false;
			gagalLagi = false;
			kataKunciCari = q;
		}
		try {
			const hasil = await onquery(q, halaman);
			if (nomor !== nomorCari || !terbuka) return;
			const daftar = Array.isArray(hasil) ? hasil : hasil.opsi;
			const ada = Array.isArray(hasil) ? false : Boolean(hasil.ada_lagi);
			if (tambah) {
				const lama = hasilCari ?? [];
				const dikenal = new Set(lama.map((o) => o.value));
				hasilCari = [...lama, ...daftar.filter((o) => !dikenal.has(o.value))];
			} else {
				hasilCari = daftar;
				void tick().then(() => {
					if (daftarEl) daftarEl.scrollTop = 0;
				});
			}
			halamanCari = halaman;
			adaLagiCari = ada;
		} catch {
			if (nomor !== nomorCari || !terbuka) return;
			if (tambah) {
				gagalLagi = true;
			} else {
				hasilCari = [];
				halamanCari = 0;
				adaLagiCari = false;
				gagalCari = true;
			}
		} finally {
			if (nomor === nomorCari) {
				if (tambah) memuatLagi = false;
				else memuatCari = false;
			}
		}
	}

	function muatLagi() {
		if (!onquery || !terbuka || memuatCari || memuatLagi || gagalCari || !adaLagiCari) return;
		void jalankanCari(kataKunciCari, halamanCari + 1, true);
	}

	function jadwalkanCari(q: string, langsung = false) {
		if (!onquery) return;
		if (timerCari) {
			clearTimeout(timerCari);
			timerCari = null;
		}
		if (langsung) {
			void jalankanCari(q);
			return;
		}
		timerCari = setTimeout(() => {
			timerCari = null;
			void jalankanCari(q);
		}, 250);
	}

	function buka() {
		if (disabled || terbuka) return;
		ukur(true);
		kataKunci = '';
		aktif = Math.max(0, opsiTampil.findIndex((o) => o.value === value));
		terbuka = true;
		gagalCari = false;
		gagalLagi = false;
		memuatLagi = false;
		halamanCari = 0;
		adaLagiCari = false;
		kataKunciCari = '';
		if (onquery) {
			hasilCari = null;
			void jalankanCari('', 1, false);
		}
		void tick().then(() => {
			ukur();
			gulirKeAktif();
			inputCari?.focus();
		});
	}

	function tutup(kembalikanFokus = false) {
		if (!terbuka) return;
		terbuka = false;
		kataKunci = '';
		if (timerCari) {
			clearTimeout(timerCari);
			timerCari = null;
		}
		nomorCari += 1;
		memuatCari = false;
		memuatLagi = false;
		gagalCari = false;
		gagalLagi = false;
		hasilCari = null;
		halamanCari = 0;
		adaLagiCari = false;
		kataKunciCari = '';
		if (kembalikanFokus) void tick().then(() => tombol?.focus());
	}

	function pilih(opsi: Opsi) {
		const berubah = opsi.value !== value;
		value = opsi.value;
		onpilih?.(opsi);
		tutup(true);
		if (berubah) onchange?.(value);
	}

	onDestroy(() => {
		if (timerCari) clearTimeout(timerCari);
		nomorCari += 1;
	});

	function padaTombolCari(e: KeyboardEvent) {
		if (e.key === 'ArrowDown') {
			e.preventDefault();
			if (opsiTampil.length) {
				aktif = (aktifAman + 1) % opsiTampil.length;
				void tick().then(gulirKeAktif);
			}
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			if (opsiTampil.length) {
				aktif = (aktifAman - 1 + opsiTampil.length) % opsiTampil.length;
				void tick().then(gulirKeAktif);
			}
		} else if (e.key === 'Enter') {
			e.preventDefault();
			if (onquery && memuatCari) return;
			const opsi = opsiTampil[aktifAman];
			if (opsi) pilih(opsi);
		} else if (e.key === 'Escape') {
			e.preventDefault();
			tutup(true);
		} else if (e.key === 'Tab') {
			tutup();
		}
	}

	$effect(() => {
		if (!terbuka) return;
		const ikuti = () => ukur();
		window.addEventListener('scroll', ikuti, true);
		window.addEventListener('resize', ikuti);
		return () => {
			window.removeEventListener('scroll', ikuti, true);
			window.removeEventListener('resize', ikuti);
		};
	});

	$effect(() => {
		if (!terbuka) return;
		void opsiTampil.length;
		void tick().then(() => ukur());
	});

	$effect(() => {
		if (!terbuka) return;
		const padaPointer = (e: PointerEvent) => {
			if (!akar || !(e.target instanceof Node) || akar.contains(e.target)) return;
			tutup();
		};
		document.addEventListener('pointerdown', padaPointer, true);
		return () => document.removeEventListener('pointerdown', padaPointer, true);
	});
</script>

<div class="relative" bind:this={akar}>
	<button
		bind:this={tombol}
		type="button"
		{id}
		class="input flex w-full items-center justify-between gap-2 text-left"
		class:text-slate-400={!labelTerpilih}
		{disabled}
		aria-haspopup="listbox"
		aria-expanded={terbuka}
		onclick={() => (terbuka ? tutup(true) : buka())}
		onkeydown={(e) => {
			if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
				e.preventDefault();
				buka();
			}
		}}
	>
		<span class="flex min-w-0 items-baseline gap-1.5">
			<span class="truncate">{labelTerpilih ?? placeholder}</span>
			{#if keteranganTerpilih}
				<span class="shrink-0 text-xs text-slate-400">· {keteranganTerpilih}</span>
			{/if}
		</span>
		<Icon name="down" size={15} class="shrink-0 text-slate-400" />
	</button>

	{#if terbuka}
		<div
			bind:this={panel}
			class="fixed z-[70] flex flex-col overflow-hidden rounded-lg border border-slate-200 bg-white shadow-xl"
			style:left="{posisi.kiri}px"
			style:top="{posisi.atas}px"
			style:width="{posisi.lebar}px"
			style:max-height="min(20rem, calc(100vh - 1rem))"
		>
			<div class="shrink-0 border-b border-slate-100 p-2">
				<div class="relative">
					<span
						class="pointer-events-none absolute inset-y-0 left-2.5 flex items-center text-slate-400"
					>
						<Icon name="search" size={14} />
					</span>
					<input
						bind:this={inputCari}
						class="input py-1.5 pl-8"
						placeholder="Cari…"
						autocomplete="off"
						spellcheck={false}
						role="combobox"
						aria-expanded="true"
						aria-controls={idDaftar}
						aria-autocomplete="list"
						aria-activedescendant={aktifAman >= 0 ? `${idDaftar}-${aktifAman}` : undefined}
						bind:value={kataKunci}
						oninput={(e) => {
							aktif = 0;
							jadwalkanCari(e.currentTarget.value);
						}}
						onkeydown={padaTombolCari}
					/>
				</div>
			</div>
			<ul
				bind:this={daftarEl}
				id={idDaftar}
				class="min-h-0 flex-1 overflow-y-auto py-1 text-sm"
				role="listbox"
				onscroll={(e) => {
					const el = e.currentTarget;
					if (el.scrollHeight - el.scrollTop - el.clientHeight <= 48) muatLagi();
				}}
			>
				{#if onquery && memuatCari}
					<li class="px-3 py-2 text-xs text-slate-500">Mencari…</li>
				{/if}
				{#if onquery && gagalCari}
					<li class="px-3 py-2 text-xs text-rose-600">
						Gagal memuat pilihan. Coba ketik ulang.
					</li>
				{/if}
				{#if opsiTampil.length === 0}
					{#if !gagalCari && !memuatCari}
						<li class="px-3 py-2 text-xs text-slate-500">
							{#if kataKunci.trim()}
								Tidak ada pilihan yang cocok dengan “{kataKunci.trim()}”.
							{:else if onquery}
								Ketik untuk mencari.
							{:else}
								Tidak ada pilihan.
							{/if}
						</li>
					{/if}
				{:else}
					{#each opsiTampil as opsi, i (opsi.value)}
						{#if opsi.grup && (i === 0 || opsiTampil[i - 1].grup !== opsi.grup)}
							<li
								class="px-3 pb-1 pt-2 text-[11px] font-semibold uppercase tracking-wide text-slate-400"
								role="presentation"
							>
								{opsi.grup}
							</li>
						{/if}
						<li role="presentation">
							<button
								type="button"
								id="{idDaftar}-{i}"
								data-indeks={i}
								role="option"
								tabindex={-1}
								aria-selected={opsi.value === value}
								class="flex w-full cursor-pointer items-center justify-between gap-2 px-3 py-1.5 text-left text-slate-700"
								class:bg-navy-50={i === aktifAman}
								class:text-navy-800={opsi.value === value}
								onclick={() => pilih(opsi)}
								onmouseenter={() => (aktif = i)}
							>
								<span class="flex min-w-0 items-baseline gap-1.5">
									<span class="truncate">{opsi.label}</span>
									{#if opsi.keterangan}
										<span class="shrink-0 text-xs text-slate-400">{opsi.keterangan}</span>
									{/if}
								</span>
								{#if opsi.value === value}
									<Icon name="check" size={14} class="shrink-0 text-navy-600" />
								{/if}
							</button>
						</li>
					{/each}
					{#if onquery && !memuatCari && !gagalCari && hasilCari !== null && hasilCari.length === 0 && kataKunci.trim()}
						<li class="px-3 py-2 text-xs text-slate-500">
							Tidak ada pilihan lain yang cocok dengan “{kataKunci.trim()}”.
						</li>
					{/if}
				{/if}
				{#if onquery && !memuatCari && !gagalCari}
					{#if memuatLagi}
						<li
							class="border-t border-slate-100 px-3 py-1.5 text-[11px] text-slate-500"
						>
							Memuat lainnya…
						</li>
					{:else if gagalLagi}
						<li
							class="border-t border-slate-100 px-3 py-1.5 text-[11px] text-rose-600"
						>
							Gagal memuat lanjutan. Gulir lagi untuk mencoba.
						</li>
					{:else if adaLagiCari}
						<li
							class="border-t border-slate-100 px-3 py-1.5 text-[11px] text-slate-400"
						>
							Gulir ke bawah untuk memuat lainnya…
						</li>
					{:else if petunjuk}
						<li
							class="border-t border-slate-100 px-3 py-1.5 text-[11px] text-slate-400"
						>
							{petunjuk}
						</li>
					{/if}
				{/if}
			</ul>
		</div>
	{/if}
</div>
