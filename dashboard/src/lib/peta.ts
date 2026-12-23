import { apiBlobUrl } from '#lib/api/client';
import type { Satker } from '#lib/types';

/**
 * Urutan pangkat dari tertinggi ke terendah. Dipakai untuk menyusun daftar
 * personel pada rekap, tabel matriks, dan legenda peta.
 */
const URUTAN_PANGKAT = [
	'JENDERAL POL',
	'KOMJEN POL',
	'IRJEN POL',
	'BRIGJEN POL',
	'KOMBES POL',
	'AKBP',
	'KOMPOL',
	'AKP',
	'IPTU',
	'IPDA',
	'AIPTU',
	'AIPDA',
	'BRIPKA',
	'BRIGPOL',
	'BRIPTU',
	'BRIPDA',
	'ABRIPKA',
	'ABRIPTU',
	'ABRIPDA',
	'BHARAKA',
	'BHARATU',
	'BHARADA',
	'PEMBINA UTAMA (IV/E)',
	'PEMBINA UTAMA MADYA (IV/D)',
	'PEMBINA UTAMA MUDA (IV/C)',
	'PEMBINA TINGKAT I (IV/B)',
	'PEMBINA (IV/A)',
	'PENATA TINGKAT I (III/D)',
	'PENATA (III/C)',
	'PENATA MUDA TINGKAT I (III/B)',
	'PENATA MUDA (III/A)',
	'PENGATUR TINGKAT I (II/D)',
	'PENGATUR (II/C)',
	'PENGATUR MUDA TINGKAT I (II/B)',
	'PENGATUR MUDA (II/A)',
	'JURU TINGKAT I (I/D)',
	'JURU (I/C)',
	'JURU MUDA TINGKAT I (I/B)',
	'JURU MUDA (I/A)',
	'PPPK/IX',
	'PPPK/VII',
	'PPPK/V',
	'PPPK/III'
];

const PANGKAT_NORMAL = new Map(
	URUTAN_PANGKAT.map((pangkat, indeks) => [pangkat.toUpperCase(), indeks])
);

export function peringkatPangkat(pangkat: string | null | undefined): number {
	const kunci = (pangkat ?? '').trim().toUpperCase();
	return PANGKAT_NORMAL.get(kunci) ?? 999;
}

/** Urutkan dari pangkat tertinggi ke terendah, lalu nama A–Z. */
export function urutPangkat<T extends { pangkat: string; nama: string }>(
	rows: readonly T[]
): T[] {
	return [...rows].sort(
		(a, b) =>
			peringkatPangkat(a.pangkat) - peringkatPangkat(b.pangkat) ||
			a.nama.localeCompare(b.nama, 'id')
	);
}

export function bandingPangkat(
	a: { pangkat: string; nama: string },
	b: { pangkat: string; nama: string }
): number {
	return (
		peringkatPangkat(a.pangkat) - peringkatPangkat(b.pangkat) ||
		a.nama.localeCompare(b.nama, 'id')
	);
}

/** Muat ikon satker sebagai object URL agar dapat dipakai marker Leaflet. */
export async function muatIkonSatker(satker: Satker[]): Promise<Map<string, string>> {
	const hasil = new Map<string, string>();
	await Promise.all(
		satker
			.filter((row) => row.foto_url)
			.map(async (row) => {
				try {
					hasil.set(row.id, await apiBlobUrl(row.foto_url!));
				} catch {
					// Satker tanpa ikon yang dapat dimuat memakai marker bawaan.
				}
			})
	);
	return hasil;
}

export function lepasIkonSatker(ikon: Map<string, string>) {
	for (const url of ikon.values()) URL.revokeObjectURL(url);
}

/** Ukuran marker ikon satker (persegi membulat, logo tidak dipotong). */
export const UKURAN_IKON_SATKER = 36;
/** Ukuran marker angka bawaan saat satker belum punya ikon. */
export const UKURAN_MARKER_ANGKA = 30;

/**
 * HTML marker Leaflet. Bila satker punya ikon, logo ditampilkan utuh di kartu
 * persegi membulat dengan cincin warna status; bila tidak, dipakai marker angka
 * bawaan.
 */
export function htmlPenandaSatker(
	ikon: string | null | undefined,
	warna: string,
	nomor?: number
): string {
	const badge =
		nomor === undefined
			? ''
			: `<span style="position:absolute;right:-4px;bottom:-4px;min-width:16px;height:16px;padding:0 3px;border-radius:9px;background:#fff;border:1px solid #cbd5e1;color:#0f172a;font-size:9px;font-weight:700;line-height:14px;text-align:center;box-sizing:border-box">${nomor}</span>`;

	if (ikon) {
		const aman = ikon.replace(/"/g, '&quot;');
		return `<div style="position:relative;width:${UKURAN_IKON_SATKER}px;height:${UKURAN_IKON_SATKER}px">
			<div style="width:${UKURAN_IKON_SATKER}px;height:${UKURAN_IKON_SATKER}px;box-sizing:border-box;border:2px solid ${warna};border-radius:10px;overflow:hidden;background:#fff;box-shadow:0 1px 6px rgba(15,23,42,.45);padding:2px;display:flex;align-items:center;justify-content:center">
				<img src="${aman}" alt="" style="width:100%!important;height:100%!important;max-width:100%!important;max-height:100%!important;object-fit:contain!important;display:block" />
			</div>${badge}
		</div>`;
	}

	return `<div style="position:relative;width:${UKURAN_MARKER_ANGKA}px;height:${UKURAN_MARKER_ANGKA}px">
		<div style="width:${UKURAN_MARKER_ANGKA}px;height:${UKURAN_MARKER_ANGKA}px;box-sizing:border-box;border:3px solid ${warna};border-radius:50%;background:#fff;box-shadow:0 1px 5px rgba(15,23,42,.4);color:#0f172a;font-size:12px;font-weight:700;line-height:24px;text-align:center">${nomor ?? ''}</div>
	</div>`;
}

/**
 * HTML ringkas face match untuk popup Leaflet: hijau bila lulus, merah bila
 * gagal, abu-abu bila data belum tersedia.
 */
export function htmlFaceMatch(
	skor: number | null | undefined,
	lulus: boolean | null | undefined
): string {
	const angka = skor !== null && skor !== undefined ? skor.toFixed(2) : '';
	if (lulus === false) {
		return `<span style="color:#be123c;font-weight:600">Face match gagal${angka ? ` · ${angka}` : ''}</span>`;
	}
	if (lulus === true) {
		return `<span style="color:#047857;font-weight:600">Face match ${angka || 'cocok'}</span>`;
	}
	return '<span style="color:#64748b">Face match —</span>';
}

/** Tombol Detail di popup Leaflet; klik ditangani `klikTombolDetailPopup`. */
export const HTML_TOMBOL_DETAIL =
	'<button type="button" data-detail style="margin-top:8px;display:inline-block;border-radius:6px;border:1px solid #cbd5e1;background:#fff;padding:4px 10px;font-size:11px;font-weight:600;color:#1e293b;cursor:pointer">Detail absensi</button>';

/**
 * Handler `popupopen` Leaflet: tautkan klik tombol `[data-detail]` di popup ke
 * aksi tertentu (mis. membuka modal Detail Absensi).
 */
export function klikTombolDetailPopup(aksi: () => void) {
	return (peristiwa: unknown) => {
		const popup = (peristiwa as { popup?: { getElement(): HTMLElement | null } }).popup;
		const tombol = popup?.getElement()?.querySelector<HTMLButtonElement>('[data-detail]');
		if (tombol) tombol.onclick = () => aksi();
	};
}
