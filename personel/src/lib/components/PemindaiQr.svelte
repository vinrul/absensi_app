<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '#lib/components/Icon.svelte';

	let {
		onhasil,
		ontutup
	}: {
		onhasil: (isi: string) => void;
		ontutup: () => void;
	} = $props();

	interface HasilDeteksi {
		rawValue: string;
	}

	interface DetektorBarcode {
		detect(sumber: CanvasImageSource): Promise<HasilDeteksi[]>;
	}

	type PembuatDetektor = new (opsi?: { formats?: string[] }) => DetektorBarcode;

	let video: HTMLVideoElement | undefined;
	let galat = $state<string | null>(null);
	let siap = $state(false);
	let stream: MediaStream | null = null;
	let animasi: number | null = null;
	let berhenti = false;
	let sudahDapat = false;

	function hentikan() {
		berhenti = true;
		if (animasi !== null) cancelAnimationFrame(animasi);
		animasi = null;
		stream?.getTracks().forEach((track) => track.stop());
		stream = null;
		if (video) video.srcObject = null;
	}

	function selesai(isi: string) {
		if (sudahDapat) return;
		const teks = isi.trim();
		if (!teks) return;
		sudahDapat = true;
		hentikan();
		onhasil(teks);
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
				return 'Izin kamera ditolak. Izinkan akses kamera di browser, lalu coba lagi atau masukkan kode manual.';
			case 'NotFoundError':
			case 'OverconstrainedError':
				return 'Kamera tidak ditemukan. Masukkan kode QR secara manual.';
			case 'NotReadableError':
				return 'Kamera sedang dipakai aplikasi lain. Tutup aplikasi tersebut lalu coba lagi.';
			default:
				return 'Kamera tidak dapat dibuka. Masukkan kode QR secara manual.';
		}
	}

	onMount(() => {
		let dibatalkan = false;
		let detektor: DetektorBarcode | null = null;
		let cadangan: typeof import('jsqr').default | null = null;
		let sedangDeteksi = false;
		let waktuTerakhir = 0;
		let kanvas: HTMLCanvasElement | null = null;
		let konteks: CanvasRenderingContext2D | null = null;

		async function muatCadangan() {
			try {
				const modul = await import('jsqr');
				return modul.default;
			} catch {
				return null;
			}
		}

		function deteksiCadangan() {
			if (!video || !cadangan) return;
			const sisi = Math.min(video.videoWidth, video.videoHeight);
			if (sisi < 32) return;
			const ukuran = Math.min(640, sisi);
			kanvas ??= document.createElement('canvas');
			if (kanvas.width !== ukuran || kanvas.height !== ukuran) {
				kanvas.width = ukuran;
				kanvas.height = ukuran;
				konteks = null;
			}
			konteks ??= kanvas.getContext('2d', { willReadFrequently: true });
			if (!konteks) return;
			konteks.drawImage(
				video,
				(video.videoWidth - sisi) / 2,
				(video.videoHeight - sisi) / 2,
				sisi,
				sisi,
				0,
				0,
				ukuran,
				ukuran
			);
			const data = konteks.getImageData(0, 0, ukuran, ukuran);
			const kode = cadangan(data.data, ukuran, ukuran, { inversionAttempts: 'dontInvert' });
			if (kode?.data) selesai(kode.data);
		}

		const putaran = async (waktu: number) => {
			if (berhenti || dibatalkan) return;
			animasi = requestAnimationFrame((nilai) => void putaran(nilai));
			if (!video || video.readyState < 2 || sedangDeteksi) return;
			if (waktu - waktuTerakhir < 120) return;
			waktuTerakhir = waktu;
			sedangDeteksi = true;
			try {
				if (detektor) {
					try {
						const hasil = await detektor.detect(video);
						if (hasil.length > 0 && hasil[0].rawValue) {
							selesai(hasil[0].rawValue);
							return;
						}
					} catch {
						detektor = null;
						cadangan ??= await muatCadangan();
						if (!cadangan) {
							galat = 'Pemindai QR tidak tersedia di browser ini. Masukkan kode QR secara manual.';
							hentikan();
							return;
						}
					}
				}
				if (cadangan) deteksiCadangan();
			} finally {
				sedangDeteksi = false;
			}
		};

		void (async () => {
			const media = navigator.mediaDevices;
			if (!media?.getUserMedia) {
				galat = 'Browser tidak mendukung akses kamera. Masukkan kode QR secara manual.';
				return;
			}

			try {
				stream = await media.getUserMedia({
					video: {
						facingMode: { ideal: 'environment' },
						width: { ideal: 1280 },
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
			siap = true;

			const Pembuat = (
				window as unknown as { BarcodeDetector?: PembuatDetektor }
			).BarcodeDetector;
			if (Pembuat) {
				try {
					detektor = new Pembuat({ formats: ['qr_code'] });
				} catch {
					detektor = null;
				}
			}
			if (!detektor) {
				cadangan = await muatCadangan();
				if (!cadangan) {
					galat = 'Pemindai QR tidak tersedia di browser ini. Masukkan kode QR secara manual.';
					return;
				}
			}

			animasi = requestAnimationFrame((nilai) => void putaran(nilai));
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
				<p class="text-base font-bold">Pindai QR</p>
				<p class="text-xs text-white/70">Arahkan kamera ke QR titik dinas atau titik apel.</p>
			</div>
			<button
				type="button"
				class="btn btn-hantu size-10 rounded-full px-0 text-white hover:bg-white/10"
				onclick={tutup}
				aria-label="Tutup pemindai"
			>
				<Icon name="x" size={20} />
			</button>
		</div>

		<div class="relative min-h-0 flex-1 overflow-hidden rounded-3xl bg-black ring-1 ring-white/15">
			<video bind:this={video} class="h-full w-full object-cover" autoplay playsinline muted></video>

			{#if !galat}
				<div class="pointer-events-none absolute inset-0 flex items-center justify-center">
					<div class="relative size-64 max-h-[60%] max-w-[78%]">
						<span class="absolute -top-0.5 -left-0.5 size-9 rounded-tl-2xl border-t-4 border-l-4 border-white"></span>
						<span class="absolute -top-0.5 -right-0.5 size-9 rounded-tr-2xl border-t-4 border-r-4 border-white"></span>
						<span class="absolute -bottom-0.5 -left-0.5 size-9 rounded-bl-2xl border-b-4 border-l-4 border-white"></span>
						<span class="absolute -right-0.5 -bottom-0.5 size-9 rounded-br-2xl border-r-4 border-b-4 border-white"></span>
						<span class="garis-pindai absolute right-4 left-4 h-0.5 rounded-full bg-emerald-400 shadow-[0_0_12px_2px_rgba(52,211,153,0.8)]"></span>
					</div>
				</div>
			{/if}

			{#if !siap && !galat}
				<div class="absolute inset-0 flex flex-col items-center justify-center gap-2 bg-black/60 text-white">
					<span class="size-6 animate-spin rounded-full border-2 border-white/30 border-t-white"></span>
					<p class="text-xs">Menyiapkan kamera…</p>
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

		<p class="text-center text-xs leading-relaxed text-white/70">
			QR hanya untuk status Dinas Kantor. Lokasi GPS dan selfie tetap divalidasi setelah QR terbaca.
		</p>

		<button
			type="button"
			class="btn w-full bg-white/10 text-white ring-1 ring-white/20 hover:bg-white/15"
			onclick={tutup}
		>
			Tutup
		</button>
	</div>
</div>

<style>
	.garis-pindai {
		animation: pindai 2.2s ease-in-out infinite;
	}

	@keyframes pindai {
		0%,
		100% {
			top: 10%;
			opacity: 0.45;
		}
		50% {
			top: 90%;
			opacity: 1;
		}
	}
</style>
