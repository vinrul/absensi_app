<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '#lib/components/Icon.svelte';
	import { deteksiKotakWajah, muatDetektorWajah, potongWajahDariSumber } from '#lib/wajah';

	let {
		onhasil,
		ontutup
	}: {
		onhasil: (file: File) => void;
		ontutup: () => void;
	} = $props();

	let video: HTMLVideoElement | undefined;
	let galat = $state<string | null>(null);
	let siapKamera = $state(false);
	let modelSiap = $state(false);
	let wajahTerlihat = $state(false);
	let memproses = $state(false);

	let stream: MediaStream | null = null;
	let animasi: number | null = null;
	let berhenti = false;
	let sedangDeteksi = false;
	let terakhirDeteksi = 0;
	let kanvasDeteksi: HTMLCanvasElement | null = null;

	const teksPetunjuk = $derived.by(() => {
		if (galat) return galat;
		if (!siapKamera || !modelSiap) return 'Menyiapkan kamera dan deteksi wajah…';
		if (memproses) return 'Memotong foto ke area wajah…';
		if (!wajahTerlihat) return 'Posisikan wajah di tengah kamera';
		return 'Wajah terdeteksi — tekan tombol untuk mengambil foto';
	});

	function hentikan() {
		berhenti = true;
		if (animasi !== null) cancelAnimationFrame(animasi);
		animasi = null;
		stream?.getTracks().forEach((track) => track.stop());
		stream = null;
		if (video) video.srcObject = null;
	}

	function tutup() {
		hentikan();
		ontutup();
	}

	function pesanKamera(err: unknown): string {
		const nama = err instanceof DOMException ? err.name : '';
		switch (nama) {
			case 'NotAllowedError':
			case 'SecurityError':
				return 'Izin kamera ditolak. Izinkan akses kamera atau gunakan pilihan galeri.';
			case 'NotFoundError':
			case 'OverconstrainedError':
				return 'Kamera depan tidak ditemukan. Gunakan pilihan galeri.';
			case 'NotReadableError':
				return 'Kamera sedang dipakai aplikasi lain. Tutup aplikasi tersebut lalu coba lagi.';
			default:
				return 'Kamera tidak dapat dibuka. Gunakan pilihan galeri atau coba lagi.';
		}
	}

	async function ambilFoto() {
		if (!video || !wajahTerlihat || memproses) return;
		const lebarAsli = video.videoWidth;
		const tinggiAsli = video.videoHeight;
		if (lebarAsli < 2 || tinggiAsli < 2) {
			galat = 'Gambar kamera belum siap. Coba lagi.';
			return;
		}
		memproses = true;
		galat = null;
		try {
			const file = await potongWajahDariSumber(video, lebarAsli, tinggiAsli);
			hentikan();
			onhasil(file);
		} catch (err) {
			galat = err instanceof Error ? err.message : 'Foto wajah tidak dapat diproses. Coba lagi.';
			memproses = false;
		}
	}

	onMount(() => {
		let dibatalkan = false;
		kanvasDeteksi = document.createElement('canvas');

		function putaran(waktu: number) {
			if (berhenti || dibatalkan) return;
			animasi = requestAnimationFrame((nilai) => putaran(nilai));
			if (!video || video.readyState < 2 || !modelSiap || sedangDeteksi || !kanvasDeteksi) return;
			if (waktu - terakhirDeteksi < 250) return;
			terakhirDeteksi = waktu;
			const lebar = 320;
			const tinggi = Math.max(
				1,
				Math.round((video.videoHeight / Math.max(1, video.videoWidth)) * lebar)
			);
			kanvasDeteksi.width = lebar;
			kanvasDeteksi.height = tinggi;
			const konteks = kanvasDeteksi.getContext('2d');
			if (!konteks) return;
			konteks.drawImage(video, 0, 0, lebar, tinggi);
			sedangDeteksi = true;
			void deteksiKotakWajah(kanvasDeteksi)
				.then((kotak) => {
					if (dibatalkan) return;
					wajahTerlihat =
						!!kotak && kotak.lebar >= lebar * 0.14 && kotak.tinggi >= tinggi * 0.14;
				})
				.catch(() => {
					if (!dibatalkan) wajahTerlihat = false;
				})
				.finally(() => {
					sedangDeteksi = false;
				});
		}

		void (async () => {
			const media = navigator.mediaDevices;
			if (!media?.getUserMedia) {
				galat =
					'Browser tidak mendukung akses kamera. Tutup lalu gunakan pilihan galeri.';
				return;
			}
			try {
				stream = await media.getUserMedia({
					video: {
						facingMode: { ideal: 'user' },
						width: { ideal: 960 },
						height: { ideal: 720 }
					},
					audio: false
				});
			} catch (err) {
				galat = pesanKamera(err);
				return;
			}
			if (dibatalkan) {
				hentikan();
				return;
			}
			if (!video) {
				hentikan();
				return;
			}
			video.srcObject = stream;
			try {
				await video.play();
			} catch {
				// Autoplay dapat ditolak; video tetap tampil dan deteksi menunggu frame.
			}
			if (dibatalkan) {
				hentikan();
				return;
			}
			siapKamera = true;
			animasi = requestAnimationFrame((nilai) => putaran(nilai));
			try {
				await muatDetektorWajah();
				if (!dibatalkan) modelSiap = true;
			} catch (err) {
				if (!dibatalkan) {
					galat =
						err instanceof Error ? err.message : 'Deteksi wajah tidak dapat dimuat.';
				}
			}
		})();

		return () => {
			dibatalkan = true;
			hentikan();
		};
	});
</script>

<div class="fixed inset-0 z-[100] flex flex-col bg-ink-900/95 p-4 backdrop-blur-sm">
	<div class="mx-auto flex min-h-0 w-full max-w-md flex-1 flex-col gap-3">
		<div class="flex items-center justify-between gap-3 text-white">
			<div>
				<p class="text-base font-bold">Ambil Foto Wajah</p>
				<p class="text-xs text-white/70">
					Wajah dideteksi lalu foto dipotong otomatis ke area wajah.
				</p>
			</div>
			<button
				type="button"
				class="btn btn-hantu size-10 rounded-full px-0 text-white hover:bg-white/10"
				onclick={tutup}
				aria-label="Tutup kamera foto wajah"
			>
				<Icon name="x" size={20} />
			</button>
		</div>

		<div class="relative min-h-0 flex-1 overflow-hidden rounded-3xl bg-black ring-1 ring-white/15">
			<video
				bind:this={video}
				class="h-full w-full object-cover"
				style="transform: scaleX(-1)"
				autoplay
				playsinline
				muted
			></video>

			{#if !galat}
				<div class="pointer-events-none absolute inset-0 flex items-center justify-center">
					<div
						class="h-72 max-h-[62%] w-56 max-w-[70%] rounded-full border-4 {wajahTerlihat
							? 'border-emerald-400'
							: 'border-white/70'}"
					></div>
				</div>
			{/if}

			{#if (!siapKamera || !modelSiap) && !galat}
				<div
					class="absolute inset-0 flex flex-col items-center justify-center gap-2 bg-black/60 text-white"
				>
					<span class="size-6 animate-spin rounded-full border-2 border-white/30 border-t-white"
					></span>
					<p class="text-xs">Menyiapkan kamera dan deteksi wajah…</p>
				</div>
			{/if}

			{#if galat}
				<div class="absolute inset-0 flex items-center justify-center bg-black/75 p-5">
					<div class="space-y-2 text-center">
						<Icon name="alert" size={28} class="mx-auto text-amber-400" />
						<p class="text-sm leading-relaxed text-white">{galat}</p>
					</div>
				</div>
			{/if}
		</div>

		<div class="rounded-2xl bg-white/10 px-4 py-2 text-center text-sm text-white">
			{teksPetunjuk}
		</div>

		<button
			type="button"
			class="btn btn-utama w-full py-3"
			disabled={!wajahTerlihat || memproses}
			onclick={ambilFoto}
		>
			<Icon name="camera" size={17} />
			{memproses ? 'Memproses…' : 'Ambil Foto'}
		</button>

		<button
			type="button"
			class="btn w-full bg-white/10 text-white ring-1 ring-white/20 hover:bg-white/15"
			onclick={tutup}
		>
			Tutup
		</button>
	</div>
</div>
