import type { Satker } from './types';

function urutNama(a: Satker, b: Satker): number {
	return a.nama.localeCompare(b.nama, 'id');
}

/** Daftar Polda yang terlihat oleh pengguna. */
export function daftarPolda(satkerList: Satker[]): Satker[] {
	return satkerList.filter((s) => s.level === 'polda').sort(urutNama);
}

/** Daftar Polres, dibatasi pada Polda terpilih bila ada. */
export function daftarPolres(satkerList: Satker[], poldaId: string): Satker[] {
	return satkerList
		.filter((s) => s.level === 'polres' && (!poldaId || s.parent_id === poldaId))
		.sort(urutNama);
}

/** Semua id satker pada subtree `rootId` (termasuk root). */
export function idSubtree(satkerList: Satker[], rootId: string): Set<string> {
	const anak = new Map<string, string[]>();
	for (const s of satkerList) {
		if (!s.parent_id) continue;
		const daftar = anak.get(s.parent_id);
		if (daftar) daftar.push(s.id);
		else anak.set(s.parent_id, [s.id]);
	}
	const hasil = new Set<string>();
	const antre = [rootId];
	while (antre.length) {
		const id = antre.pop();
		if (!id || hasil.has(id)) continue;
		hasil.add(id);
		for (const child of anak.get(id) ?? []) antre.push(child);
	}
	return hasil;
}

/** Satker turunan di bawah wilayah terpilih (tanpa induk wilayah itu sendiri). */
export function opsiSatkerWilayah(
	satkerList: Satker[],
	poldaId: string,
	polresId: string
): Satker[] {
	const induk = polresId || poldaId;
	if (!induk) return satkerList;
	const turunan = idSubtree(satkerList, induk);
	turunan.delete(induk);
	return satkerList.filter((s) => turunan.has(s.id));
}

/** Root efektif untuk parameter `satker_id`: satker terpilih, lalu polres, lalu polda. */
export function satkerEfektif(satkerId: string, polresId: string, poldaId: string): string {
	return satkerId || polresId || poldaId;
}

/** Nama wilayah terpilih (Polres lebih spesifik daripada Polda). */
export function namaWilayah(satkerList: Satker[], poldaId: string, polresId: string): string {
	const induk = polresId || poldaId;
	if (!induk) return '';
	return satkerList.find((s) => s.id === induk)?.nama ?? '';
}

/** Label opsi kosong pada filter satker agar konteks wilayah tetap jelas. */
export function labelSemuaSatker(
	satkerList: Satker[],
	poldaId: string,
	polresId: string
): string {
	const nama = namaWilayah(satkerList, poldaId, polresId);
	return nama ? `Semua Satker (${nama})` : 'Semua Satker';
}

/** Saring personel yang satkernya berada di bawah root satker terpilih. */
export function personelDalamWilayah<T extends { satker_id: string }>(
	personel: T[],
	satkerList: Satker[],
	rootId: string
): T[] {
	if (!rootId) return personel;
	const ids = idSubtree(satkerList, rootId);
	return personel.filter((p) => ids.has(p.satker_id));
}
