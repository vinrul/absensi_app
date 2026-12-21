// Deteksi wajah dan pemotongan otomatis untuk unggah foto wajah (face match).
// Memakai Face Landmarker MediaPipe yang sudah tersedia untuk liveness.

import type { FaceLandmarker } from '@mediapipe/tasks-vision';

export interface KotakWajah {
	x: number;
	y: number;
	lebar: number;
	tinggi: number;
}

const SISI_KERJA = 1280;
const SISI_SIMPAN = 640;
const KUALITAS_JPEG = 0.85;
const SKALA_KOTAK = 1.6;
/** Ukuran minimal wajah relatif terhadap sisi gambar sumber. */
const UKURAN_MINIMAL = 0.08;
const UKURAN_MAKS_SUMBER = 20 * 1024 * 1024;

let detektorJanji: Promise<FaceLandmarker> | null = null;
let nomorBerkas = 0;

/** Memuat Face Landmarker (mode IMAGE) sekali lalu memakai ulang. */
export function muatDetektorWajah(): Promise<FaceLandmarker> {
	if (!detektorJanji) {
		detektorJanji = (async () => {
			const { FaceLandmarker, FilesetResolver } = await import('@mediapipe/tasks-vision');
			const fileset = await FilesetResolver.forVisionTasks('/mediapipe/wasm');
			const opsiDasar = {
				baseOptions: {
					modelAssetPath: '/mediapipe/face_landmarker.task',
					delegate: 'GPU' as const
				},
				runningMode: 'IMAGE' as const,
				numFaces: 1,
				minFaceDetectionConfidence: 0.5,
				minFacePresenceConfidence: 0.5,
				minTrackingConfidence: 0.5
			};
			try {
				return await FaceLandmarker.createFromOptions(fileset, opsiDasar);
			} catch {
				return await FaceLandmarker.createFromOptions(fileset, {
					...opsiDasar,
					baseOptions: { ...opsiDasar.baseOptions, delegate: 'CPU' as const }
				});
			}
		})().catch(() => {
			detektorJanji = null;
			throw new Error('Deteksi wajah tidak dapat dimuat. Periksa koneksi lalu coba lagi.');
		});
	}
	return detektorJanji;
}

/** Hitung kotak wajah (piksel) dari 468 landmark Face Landmarker. */
export function kotakWajahDariLandmark(
	landmarks: { x: number; y: number }[] | undefined,
	lebar: number,
	tinggi: number
): KotakWajah | null {
	if (!landmarks || landmarks.length < 468 || lebar <= 0 || tinggi <= 0) return null;
	let minX = 1;
	let minY = 1;
	let maxX = 0;
	let maxY = 0;
	for (let i = 0; i < 468; i++) {
		const titik = landmarks[i];
		if (!titik) continue;
		if (titik.x < minX) minX = titik.x;
		if (titik.x > maxX) maxX = titik.x;
		if (titik.y < minY) minY = titik.y;
		if (titik.y > maxY) maxY = titik.y;
	}
	const x = minX * lebar;
	const y = minY * tinggi;
	const w = (maxX - minX) * lebar;
	const h = (maxY - minY) * tinggi;
	if (!Number.isFinite(w) || !Number.isFinite(h) || w < 1 || h < 1) return null;
	return { x, y, lebar: w, tinggi: h };
}

/** Deteksi wajah terbesar pada kanvas. */
export async function deteksiKotakWajah(kanvas: HTMLCanvasElement): Promise<KotakWajah | null> {
	const detektor = await muatDetektorWajah();
	const hasil = detektor.detect(kanvas);
	const wajah = hasil.faceLandmarks?.[0];
	return kotakWajahDariLandmark(wajah, kanvas.width, kanvas.height);
}

function kanvasKerja(
	sumber: CanvasImageSource,
	lebar: number,
	tinggi: number
): HTMLCanvasElement {
	const skala = Math.min(1, SISI_KERJA / Math.max(lebar, tinggi));
	const lebarKerja = Math.max(1, Math.round(lebar * skala));
	const tinggiKerja = Math.max(1, Math.round(tinggi * skala));
	const kanvas = document.createElement('canvas');
	kanvas.width = lebarKerja;
	kanvas.height = tinggiKerja;
	const konteks = kanvas.getContext('2d');
	if (!konteks) throw new Error('Foto tidak dapat diproses. Coba lagi.');
	konteks.imageSmoothingQuality = 'high';
	konteks.drawImage(sumber, 0, 0, lebarKerja, tinggiKerja);
	return kanvas;
}

function areaPotongPersegi(kotak: KotakWajah, lebar: number, tinggi: number) {
	const tengahX = kotak.x + kotak.lebar / 2;
	const tengahY = kotak.y + kotak.tinggi / 2;
	const sisi = Math.min(
		Math.max(kotak.lebar, kotak.tinggi) * SKALA_KOTAK,
		Math.min(lebar, tinggi)
	);
	const kiri = Math.min(Math.max(tengahX - sisi / 2, 0), Math.max(0, lebar - sisi));
	const atas = Math.min(Math.max(tengahY - sisi / 2, 0), Math.max(0, tinggi - sisi));
	return { kiri, atas, sisi };
}

/**
 * Deteksi wajah terbesar pada sumber gambar lalu potong persegi di sekitar
 * wajah. Hasil selalu berupa berkas JPEG yang sudah dicrop dan dikompres.
 */
export async function potongWajahDariSumber(
	sumber: CanvasImageSource,
	lebar: number,
	tinggi: number
): Promise<File> {
	if (lebar < 2 || tinggi < 2) {
		throw new Error('Foto tidak dapat dibaca. Coba pilih foto lain.');
	}
	const kerja = kanvasKerja(sumber, lebar, tinggi);
	const kotak = await deteksiKotakWajah(kerja);
	if (!kotak) {
		throw new Error(
			'Wajah tidak terdeteksi. Pilih foto yang menampilkan wajah dengan jelas dan menghadap kamera.'
		);
	}
	if (
		kotak.lebar < kerja.width * UKURAN_MINIMAL ||
		kotak.tinggi < kerja.height * UKURAN_MINIMAL
	) {
		throw new Error('Wajah terlalu kecil. Pilih foto dengan wajah yang lebih besar dan jelas.');
	}

	const { kiri, atas, sisi } = areaPotongPersegi(kotak, kerja.width, kerja.height);
	const skala = Math.min(1, SISI_SIMPAN / sisi);
	const ukuran = Math.max(1, Math.round(sisi * skala));
	const keluaran = document.createElement('canvas');
	keluaran.width = ukuran;
	keluaran.height = ukuran;
	const konteks = keluaran.getContext('2d');
	if (!konteks) throw new Error('Foto tidak dapat diproses. Coba lagi.');
	konteks.imageSmoothingQuality = 'high';
	konteks.drawImage(kerja, kiri, atas, sisi, sisi, 0, 0, ukuran, ukuran);

	const blob = await new Promise<Blob | null>((resolve) =>
		keluaran.toBlob(resolve, 'image/jpeg', KUALITAS_JPEG)
	);
	if (!blob) throw new Error('Foto wajah tidak dapat diproses. Coba lagi.');
	if (blob.size > 5 * 1024 * 1024) {
		throw new Error('Ukuran foto wajah melebihi 5 MB setelah dipotong.');
	}
	nomorBerkas += 1;
	return new File([blob], `foto-wajah-${Date.now()}-${nomorBerkas}.jpg`, {
		type: 'image/jpeg'
	});
}

async function muatSumberGambar(
	file: File
): Promise<{ sumber: CanvasImageSource; lebar: number; tinggi: number; tutup: () => void }> {
	if (typeof createImageBitmap === 'function') {
		try {
			const bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' });
			return {
				sumber: bitmap,
				lebar: bitmap.width,
				tinggi: bitmap.height,
				tutup: () => bitmap.close()
			};
		} catch {
			try {
				const bitmap = await createImageBitmap(file);
				return {
					sumber: bitmap,
					lebar: bitmap.width,
					tinggi: bitmap.height,
					tutup: () => bitmap.close()
				};
			} catch {
				// lanjut ke elemen img
			}
		}
	}
	const url = URL.createObjectURL(file);
	try {
		const gambar = new Image();
		await new Promise<void>((resolve, reject) => {
			gambar.onload = () => resolve();
			gambar.onerror = () => reject(new Error('Foto tidak dapat dibaca.'));
			gambar.src = url;
		});
		return {
			sumber: gambar,
			lebar: gambar.naturalWidth,
			tinggi: gambar.naturalHeight,
			tutup: () => URL.revokeObjectURL(url)
		};
	} catch (err) {
		URL.revokeObjectURL(url);
		throw err;
	}
}

/** Baca berkas dari galeri, deteksi wajah, lalu hasilkan JPEG yang sudah dipotong. */
export async function potongWajahDariFile(file: File): Promise<File> {
	if (!['image/jpeg', 'image/png'].includes(file.type)) {
		throw new Error('Foto wajah harus berformat JPG atau PNG.');
	}
	if (file.size > UKURAN_MAKS_SUMBER) {
		throw new Error('Ukuran foto sumber maksimal 20 MB.');
	}
	const { sumber, lebar, tinggi, tutup } = await muatSumberGambar(file);
	try {
		return await potongWajahDariSumber(sumber, lebar, tinggi);
	} finally {
		tutup();
	}
}
