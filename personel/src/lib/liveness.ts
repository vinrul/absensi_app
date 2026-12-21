// Active liveness di perangkat: tantangan kedip mata lalu tengok kepala ke
// samping dan ke arah sebaliknya. Logika murni ini dipakai komponen kamera
// selfie web dan dapat diuji tanpa DOM.

export const TANTANGAN_LIVENESS = 'kedip_tengok';

export interface LivenessMeta {
	passed: boolean;
	challenge: string;
	skor: number;
}

export const LIVENESS_LULUS: LivenessMeta = {
	passed: true,
	challenge: TANTANGAN_LIVENESS,
	skor: 1
};

export const LIVENESS_FALLBACK_UNGGAH: LivenessMeta = {
	passed: false,
	challenge: 'unggah_file',
	skor: 0
};

export const LANGKAH_LIVENESS = [
	'Kedipkan mata',
	'Tengok kepala ke samping',
	'Tengok ke arah sebaliknya'
] as const;

export interface TitikWajah {
	x: number;
	y: number;
	z?: number;
}

export interface SampelWajah {
	adaWajah: boolean;
	cukup: boolean;
	mataTertutup: boolean;
	mataTerbuka: boolean;
	arahTengok: number;
}

const TANPA_WAJAH: SampelWajah = {
	adaWajah: false,
	cukup: false,
	mataTertutup: false,
	mataTerbuka: false,
	arahTengok: 0
};

/** Ambang rasio mata (tinggi/lebar). */
const MATA_TERTUTUP = 0.16;
const MATA_TERBUKA = 0.22;
/** Ambang pergeseran ujung hidung terhadap lebar pipi untuk deteksi tengok. */
const AMBANG_TENGOK = 0.08;
/** Ukuran minimal wajah relatif terhadap bingkai kamera. */
const UKURAN_MINIMAL = 0.14;

/** Indeks landmark MediaPipe Face Mesh. */
const MATA_KIRI = { kiri: 33, kanan: 133, atas: 159, bawah: 145 };
const MATA_KANAN = { kiri: 362, kanan: 263, atas: 386, bawah: 374 };
const PIPI_KIRI = 234;
const PIPI_KANAN = 454;
const UJUNG_HIDUNG = 1;
const DAFTAR_BINGKAI = [10, 152, 234, 454, 33, 263, 1];

function rasioMata(
	landmarks: TitikWajah[],
	lebar: number,
	tinggi: number,
	mata: { kiri: number; kanan: number; atas: number; bawah: number }
): number | null {
	const x1 = landmarks[mata.kiri].x * lebar;
	const x2 = landmarks[mata.kanan].x * lebar;
	const yAtas = landmarks[mata.atas].y * tinggi;
	const yBawah = landmarks[mata.bawah].y * tinggi;
	const horizontal = Math.abs(x2 - x1);
	if (horizontal < 1) return null;
	return Math.abs(yAtas - yBawah) / horizontal;
}

/** Hitung sampel liveness dari landmark Face Landmarker (koordinat ternormalisasi). */
export function analisisLandmark(
	landmarks: TitikWajah[] | undefined,
	lebar: number,
	tinggi: number
): SampelWajah {
	if (!landmarks || landmarks.length < 468 || lebar <= 0 || tinggi <= 0) {
		return TANPA_WAJAH;
	}

	let minX = 1;
	let maxX = 0;
	let minY = 1;
	let maxY = 0;
	for (const indeks of DAFTAR_BINGKAI) {
		const titik = landmarks[indeks];
		if (!titik) continue;
		if (titik.x < minX) minX = titik.x;
		if (titik.x > maxX) maxX = titik.x;
		if (titik.y < minY) minY = titik.y;
		if (titik.y > maxY) maxY = titik.y;
	}
	const lebarWajah = maxX - minX;
	const tinggiWajah = maxY - minY;
	const tengahX = (minX + maxX) / 2;
	const tengahY = (minY + maxY) / 2;
	const cukup =
		lebarWajah >= UKURAN_MINIMAL &&
		tinggiWajah >= UKURAN_MINIMAL &&
		tengahX >= 0.15 &&
		tengahX <= 0.85 &&
		tengahY >= 0.15 &&
		tengahY <= 0.85;

	const kiri = rasioMata(landmarks, lebar, tinggi, MATA_KIRI);
	const kanan = rasioMata(landmarks, lebar, tinggi, MATA_KANAN);
	const rasio = kiri !== null && kanan !== null ? (kiri + kanan) / 2 : (kiri ?? kanan ?? null);

	let arahTengok = 0;
	const pipiKiri = landmarks[PIPI_KIRI].x;
	const pipiKanan = landmarks[PIPI_KANAN].x;
	const lebarPipi = Math.abs(pipiKanan - pipiKiri);
	if (lebarPipi > 0.001) {
		const tengahPipi = (pipiKiri + pipiKanan) / 2;
		const offset = (landmarks[UJUNG_HIDUNG].x - tengahPipi) / lebarPipi;
		if (offset > AMBANG_TENGOK) arahTengok = 1;
		else if (offset < -AMBANG_TENGOK) arahTengok = -1;
	}

	return {
		adaWajah: true,
		cukup,
		mataTertutup: rasio !== null && rasio < MATA_TERTUTUP,
		mataTerbuka: rasio !== null && rasio > MATA_TERBUKA,
		arahTengok
	};
}

/**
 * Mesin status tantangan liveness:
 *   langkah 0 = kedip (tutup lalu buka mata)
 *   langkah 1 = tengok ke salah satu sisi
 *   langkah 2 = tengok ke sisi sebaliknya
 *   langkah 3 = selesai
 */
export class PelacakLiveness {
	langkah = 0;
	private sudahTutup = false;
	private arahPertama = 0;

	get selesai() {
		return this.langkah >= 3;
	}

	reset() {
		this.langkah = 0;
		this.sudahTutup = false;
		this.arahPertama = 0;
	}

	/** @returns true bila langkah tantangan berubah. */
	proses(sampel: SampelWajah): boolean {
		if (!sampel.adaWajah || !sampel.cukup) return false;
		if (this.langkah === 0) {
			if (sampel.mataTertutup) {
				this.sudahTutup = true;
			} else if (this.sudahTutup && sampel.mataTerbuka) {
				this.langkah = 1;
				this.sudahTutup = false;
				return true;
			}
		} else if (this.langkah === 1) {
			if (sampel.arahTengok !== 0) {
				this.arahPertama = sampel.arahTengok;
				this.langkah = 2;
				return true;
			}
		} else if (this.langkah === 2) {
			if (sampel.arahTengok === -this.arahPertama) {
				this.langkah = 3;
				return true;
			}
		}
		return false;
	}
}
