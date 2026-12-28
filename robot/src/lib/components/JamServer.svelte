<script lang="ts">
	import { onMount } from 'svelte';

	type Waktu = { epoch_ms: number; palsu?: boolean };

	const BULAN = ['Jan', 'Feb', 'Mar', 'Apr', 'Mei', 'Jun', 'Jul', 'Agu', 'Sep', 'Okt', 'Nov', 'Des'];

	let teks = $state('--:--:--');
	let tanggal = $state('');
	let palsu = $state(false);
	let tersinkron = $state(false);

	let offsetMs = 0;
	let epochTerakhir: number | null = null;
	let sedangSinkron = false;

	function dua(angka: number) {
		return String(angka).padStart(2, '0');
	}

	function perbarui() {
		const wita = new Date(Date.now() + offsetMs + 8 * 60 * 60 * 1000);
		teks = `${dua(wita.getUTCHours())}:${dua(wita.getUTCMinutes())}:${dua(wita.getUTCSeconds())}`;
		tanggal = `${wita.getUTCDate()} ${BULAN[wita.getUTCMonth()]} ${wita.getUTCFullYear()}`;
	}

	async function sinkron() {
		if (sedangSinkron) return;
		sedangSinkron = true;
		const mulai = Date.now();
		try {
			const res = await fetch('/api/v1/waktu', {
				cache: 'no-store',
				signal: AbortSignal.timeout(10_000)
			});
			if (!res.ok) return;
			const data = (await res.json()) as Waktu;
			const selesai = Date.now();
			// Saat jam palsu dibekukan, pertahankan offset agar jam tetap berdetak.
			const epochBerubah = epochTerakhir === null || data.epoch_ms !== epochTerakhir;
			if (!data.palsu || epochBerubah) {
				offsetMs = data.epoch_ms - Math.round((mulai + selesai) / 2);
				epochTerakhir = data.epoch_ms;
			}
			palsu = Boolean(data.palsu);
			tersinkron = true;
			perbarui();
		} catch {
			// Biarkan jam lokal tetap berdetak sampai sinkronisasi berikutnya.
		} finally {
			sedangSinkron = false;
		}
	}

	onMount(() => {
		let batal = false;
		let timerSinkron: ReturnType<typeof setTimeout> | undefined;

		perbarui();
		void sinkron();
		const detak = setInterval(perbarui, 1000);

		const jadwalkanSinkron = () => {
			if (batal) return;
			timerSinkron = setTimeout(
				async () => {
					await sinkron();
					jadwalkanSinkron();
				},
				palsu ? 15_000 : 5 * 60_000
			);
		};
		jadwalkanSinkron();

		const saatTerlihat = () => {
			if (document.visibilityState === 'visible') void sinkron();
		};
		document.addEventListener('visibilitychange', saatTerlihat);
		window.addEventListener('focus', saatTerlihat);

		return () => {
			batal = true;
			clearInterval(detak);
			if (timerSinkron) clearTimeout(timerSinkron);
			document.removeEventListener('visibilitychange', saatTerlihat);
			window.removeEventListener('focus', saatTerlihat);
		};
	});
</script>

<div
	class="flex shrink-0 items-center gap-1.5 rounded-full border border-indigo-100 bg-indigo-50/80 px-2.5 py-1.5 text-indigo-900 sm:gap-2"
	title="Jam server (WITA): {tanggal} {teks}"
>
	<span
		class="size-1.5 rounded-full {tersinkron ? 'bg-cyan-500' : 'bg-amber-400'}"
		aria-hidden="true"
	></span>
	<span class="font-mono text-xs font-bold tabular-nums">{teks}</span>
	<span class="text-[9px] font-bold tracking-wide text-indigo-500">WITA</span>
	<span class="hidden text-[10px] text-indigo-400 xl:inline">{tanggal}</span>
	{#if palsu}
		<span class="rounded-full bg-amber-100 px-1.5 py-0.5 text-[8px] font-bold text-amber-700">
			PALSU
		</span>
	{/if}
</div>
