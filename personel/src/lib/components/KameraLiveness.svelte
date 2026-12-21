<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '#lib/components/Icon.svelte';
	import {
		LANGKAH_LIVENESS,
		LIVENESS_LULUS,
		PelacakLiveness,
		analisisLandmark,
		type LivenessMeta
	} from '#lib/liveness';

	let {
		onhasil,
		ontutup
	}: {
		onhasil: (fotoBase64: string, liveness: LivenessMeta) => void;
		ontutup: () => void;
	} = $props();

	type Landmarker = import('@mediapipe/tasks-vision').FaceLandmarker;

	let video: HTMLVideoElement | undefined;
	let galat = $state<string | null>(null);
	let siapKamera = $state(false);
	let modelSiap = $state(false);
	let langkah = $state(0);
	let lulus = $state(false);
	let wajahTerlihat = $state(false);
	let memproses = $state(false);

	let stream: MediaStream | null = null;
	let animasi: number | null = null;
	let landmarker: Landmarker | null = null;
	let berhenti = false;
	let sedangDeteksi = false;
	let terakhirDeteksi = 0;
	let stempel = 0;

	const pelacak = new PelacakLiveness();

	const teksPetunjuk = $derived.by(() => {
		if (galat) return galat;
		if (!siapKamera || !modelSiap) return 'Menyiapkan kamera dan deteksi wajah…';
		if (lulus) return 'Liveness terverifikasi — tekan tombol untuk selfie';
		if (!wajahTerlihat) return 'Posisikan wajah di tengah kamera';
		const indeks = Math.min(langkah, LANGKAH_LIVENESS.length - 1);
		return `Langkah ${indeks + 1}/3: ${LANGKAH_LIVENESS[indeks]}`;
	});

	function hentikan() {
		berhenti = true;
		if (animasi !== null) cancelAnimationFrame(animasi);
		animasi = null;
		stream?.getTracks().forEach((track) => track.stop());
		stream = null;
		if (video) video.srcObject = null;
		try {
			landmarker?.close();
		} catch {
			// abaikan
		}
		landmarker = null;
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
				return 'Izin kamera ditolak. Izinkan akses kamera atau gunakan unggah foto.';
			case 'NotFoundError':
			case 'OverconstrainedError':
				return 'Kamera depan tidak ditemukan. Gunakan unggah foto.';
			case 'NotReadableError':
				return 'Kamera sedang dipakai aplikasi lain. Tutup aplikasi tersebut lalu coba lagi.';
			default:
				return 'Kamera tidak dapat dibuka. Gunakan unggah foto atau coba lagi.';
		}
	}

	function ambilFoto() {
		if (!video || !lulus || memproses) return;
		const lebarAsli = video.videoWidth;
		const tinggiAsli = video.videoHeight;
		if (lebarAsli < 2 || tinggiAsli < 2) {
			galat = 'Gambar kamera belum siap. Coba lagi.';
			return;
		}
		memproses = true;
		try {
			const skala = Math.min(1, 1280 / Math.max(lebarAsli, tinggiAsli));
			const lebar = Math.max(1, Math.round(lebarAsli * skala));
			const tinggi = Math.max(1, Math.round(tinggiAsli * skala));
			const kanvas = document.createElement('canvas');
			kanvas.width = lebar;
			kanvas.height = tinggi;
			const konteks = kanvas.getContext('2d');
			if (!konteks) {
				galat = 'Foto tidak dapat diambil. Coba lagi.';
				memproses = false;
				return;
			}
			// Cermin horizontal agar sama dengan pratinjau selfie.
			konteks.translate(lebar, 0);
			konteks.scale(-1, 1);
			konteks.drawImage(video, 0, 0, lebar, tinggi);
			const dataUrl = kanvas.toDataURL('image/jpeg', 0.82);
			const base64 = dataUrl.split(',')[1] ?? '';
			if (!base64) {
				galat = 'Foto tidak dapat diambil. Coba lagi.';
				memproses = false;
				return;
			}
			hentikan();
			onhasil(base64, LIVENESS_LULUS);
		} catch {
			galat = 'Foto tidak dapat diproses. Coba lagi.';
			memproses = false;
		}
	}

	onMount(() => {
		let dibatalkan = false;

		async function muatModel() {
			try {
				const { FaceLandmarker, FilesetResolver } = await import('@mediapipe/tasks-vision');
				if (dibatalkan) return;
				const fileset = await FilesetResolver.forVisionTasks('/mediapipe/wasm');
				try {
					landmarker = await FaceLandmarker.createFromOptions(fileset, {
						baseOptions: {
							modelAssetPath: '/mediapipe/face_landmarker.task',
							delegate: 'GPU'
						},
						runningMode: 'VIDEO',
						numFaces: 1,
						minFaceDetectionConfidence: 0.5,
						minFacePresenceConfidence: 0.5,
						minTrackingConfidence: 0.5
					});
				} catch {
					landmarker = await FaceLandmarker.createFromOptions(fileset, {
						baseOptions: {
							modelAssetPath: '/mediapipe/face_landmarker.task',
							delegate: 'CPU'
						},
						runningMode: 'VIDEO',
						numFaces: 1,
						minFaceDetectionConfidence: 0.5,
						minFacePresenceConfidence: 0.5,
						minTrackingConfidence: 0.5
					});
				}
				if (dibatalkan) {
					hentikan();
					return;
				}
				modelSiap = true;
			} catch {
				if (!dibatalkan) {
					galat =
						'Deteksi liveness tidak dapat dimuat (periksa koneksi). Tutup lalu gunakan unggah foto.';
				}
			}
		}

		function putaran(waktu: number) {
			if (berhenti || dibatalkan) return;
			animasi = requestAnimationFrame((nilai) => putaran(nilai));
			if (!video || video.readyState < 2 || !landmarker || sedangDeteksi) return;
			if (waktu - terakhirDeteksi < 90) return;
			terakhirDeteksi = waktu;
			sedangDeteksi = true;
			try {
				stempel = Math.max(stempel + 1, Math.round(waktu));
				const hasil = landmarker.detectForVideo(video, stempel);
				const wajah = hasil.faceLandmarks?.[0];
				const sampel = analisisLandmark(wajah, video.videoWidth, video.videoHeight);
				wajahTerlihat = sampel.adaWajah && sampel.cukup;
				if (!pelacak.selesai) {
					pelacak.proses(sampel);
					langkah = pelacak.langkah;
					lulus = pelacak.selesai;
				}
			} catch {
				// abaikan frame yang gagal; coba frame berikutnya
			} finally {
				sedangDeteksi = false;
			}
		}

		void (async () => {
			const media = navigator.mediaDevices;
			if (!media?.getUserMedia) {
				galat =
					'Browser tidak mendukung akses kamera. Tutup lalu gunakan unggah foto (akan ditandai perlu verifikasi).';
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
			void muatModel();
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
				<p class="text-base font-bold">Verifikasi Liveness</p>
				<p class="text-xs text-white/70">
					Kedipkan mata lalu tengok kepala ke samping mengikuti langkah.
				</p>
			</div>
			<button
				type="button"
				class="btn btn-hantu size-10 rounded-full px-0 text-white hover:bg-white/10"
				onclick={tutup}
				aria-label="Tutup kamera liveness"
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
						class="h-72 max-h-[62%] w-56 max-w-[70%] rounded-full border-4 {lulus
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

		<div class="flex items-center justify-center gap-1.5">
			{#each [0, 1, 2] as i (i)}
				<span class="size-2 rounded-full {i < langkah ? 'bg-emerald-400' : 'bg-white/25'}"></span>
			{/each}
		</div>

		<div class="rounded-2xl bg-white/10 px-4 py-2 text-center text-sm text-white">
			{teksPetunjuk}
		</div>

		<button
			type="button"
			class="btn btn-utama w-full py-3"
			disabled={!lulus || memproses}
			onclick={ambilFoto}
		>
			<Icon name="camera" size={17} />
			{memproses ? 'Memproses…' : 'Ambil Selfie'}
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
