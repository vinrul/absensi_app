export const PREFIX_QR_TITIK = 'SIAPBALI:TITIK:';
export const PREFIX_QR_APEL = 'SIAPBALI:APEL:';

/** Kode QR titik memakai 12 karakter heksadesimal dari UUID. */
export const POLA_KODE_QR = /^[0-9A-F]{12}$/;

export type JenisKodeQr = 'titik' | 'apel';

export interface KodeQr {
	jenis: JenisKodeQr;
	kode: string;
}

/**
 * Urai isi QR SIAP Bali. Format resmi:
 * `SIAPBALI:TITIK:<kode>` atau `SIAPBALI:APEL:<kode>`.
 */
export function uraiKodeQr(isi: string | null | undefined): KodeQr | null {
	const teks = isi?.trim().toUpperCase();
	if (!teks) return null;

	let jenis: JenisKodeQr;
	let kode: string;
	if (teks.startsWith(PREFIX_QR_TITIK)) {
		jenis = 'titik';
		kode = teks.slice(PREFIX_QR_TITIK.length);
	} else if (teks.startsWith(PREFIX_QR_APEL)) {
		jenis = 'apel';
		kode = teks.slice(PREFIX_QR_APEL.length);
	} else {
		return null;
	}

	if (!POLA_KODE_QR.test(kode)) return null;
	return { jenis, kode };
}

/** Bentuk isi QR dari jenis dan kode manual, lalu urai ulang sebagai validasi. */
export function susunKodeQr(jenis: JenisKodeQr, kode: string): KodeQr | null {
	const bersih = kode.trim().toUpperCase();
	if (!POLA_KODE_QR.test(bersih)) return null;
	return { jenis, kode: bersih };
}
