import type { StatusKehadiran } from '#lib/types';

const NAMA_BULAN = [
	'Januari',
	'Februari',
	'Maret',
	'April',
	'Mei',
	'Juni',
	'Juli',
	'Agustus',
	'September',
	'Oktober',
	'November',
	'Desember'
];

export function formatTanggal(iso: string | null | undefined): string {
	if (!iso) return '-';
	const [tahun, bulan, hari] = iso.slice(0, 10).split('-').map(Number);
	if (!tahun || !bulan || !hari) return iso;
	return `${hari} ${NAMA_BULAN[bulan - 1]} ${tahun}`;
}

export function formatTanggalPendek(iso: string | null | undefined): string {
	if (!iso) return '-';
	const [tahun, bulan, hari] = iso.slice(0, 10).split('-').map(Number);
	if (!tahun || !bulan || !hari) return iso;
	return `${String(hari).padStart(2, '0')}/${String(bulan).padStart(2, '0')}/${tahun}`;
}

export function hariIniWita(): string {
	const sekarang = new Date(Date.now() + 8 * 3600 * 1000);
	return sekarang.toISOString().slice(0, 10);
}

export function tanggalBergeser(iso: string, hari: number): string {
	const [tahun, bulan, tanggal] = iso.split('-').map(Number);
	const d = new Date(Date.UTC(tahun, bulan - 1, tanggal + hari));
	return d.toISOString().slice(0, 10);
}

export function awalBulan(iso: string): string {
	return `${iso.slice(0, 7)}-01`;
}

export function akhirBulan(iso: string): string {
	const [tahun, bulan] = iso.split('-').map(Number);
	const d = new Date(Date.UTC(tahun, bulan, 0));
	return d.toISOString().slice(0, 10);
}

export function formatWaktu(iso: string | null | undefined): string {
	if (!iso) return '-';
	const d = new Date(iso);
	if (Number.isNaN(d.getTime())) return '-';
	const wita = new Date(d.getTime() + 8 * 3600 * 1000);
	return `${wita.toISOString().slice(0, 10)} ${wita.toISOString().slice(11, 16)} WITA`;
}

export function labelStatus(status: string): string {
	switch (status) {
		case 'dinas_kantor':
			return 'Dinas Kantor';
		case 'dinas_luar':
			return 'Dinas Luar';
		case 'ph':
			return 'PH / Strong Point';
		case 'piket':
			return 'Piket / Shift';
		case 'operasi':
			return 'Operasi / Pam';
		case 'pendidikan':
			return 'Pendidikan';
		case 'lepas_dinas':
			return 'Lepas Dinas';
		case 'libur_nasional':
			return 'Libur Nasional';
		case 'cuti':
			return 'Cuti';
		case 'izin':
			return 'Izin';
		case 'sakit':
			return 'Sakit';
		case 'tanpa_keterangan':
			return 'Tanpa Keterangan';
		default:
			return status;
	}
}

export function nadaStatus(status: string): 'green' | 'amber' | 'red' | 'blue' | 'slate' | 'gold' {
	switch (status) {
		case 'dinas_kantor':
			return 'green';
		case 'ph':
		case 'operasi':
			return 'blue';
		case 'dinas_luar':
		case 'piket':
			return 'gold';
		case 'izin':
		case 'cuti':
		case 'sakit':
			return 'amber';
		case 'tanpa_keterangan':
			return 'red';
		default:
			return 'slate';
	}
}

export function labelPiket(jenis: string | null | undefined): string {
	switch (jenis) {
		case 'delapan_jam':
			return 'Piket 8 Jam';
		case 'dua_belas_jam':
			return 'Piket 12 Jam';
		case 'dua_puluh_empat_jam':
			return 'Piket 24 Jam';
		case 'bebas':
			return 'Piket Bebas';
		default:
			return '';
	}
}

export function labelJenis(jenis: string): string {
	return jenis === 'masuk' ? 'Masuk' : 'Pulang';
}

export function labelHasilAksi(hasil: string): string {
	switch (hasil) {
		case 'berhasil':
			return 'Berhasil';
		case 'gagal':
			return 'Gagal';
		case 'dilewati':
			return 'Dilewati';
		case 'menunggu':
			return 'Menunggu';
		case 'berjalan':
			return 'Berjalan';
		default:
			return hasil;
	}
}

export function nadaHasilAksi(hasil: string): 'green' | 'amber' | 'red' | 'blue' | 'slate' | 'gold' {
	switch (hasil) {
		case 'berhasil':
			return 'green';
		case 'gagal':
			return 'red';
		case 'dilewati':
			return 'amber';
		case 'menunggu':
			return 'slate';
		case 'berjalan':
			return 'blue';
		default:
			return 'slate';
	}
}

export function labelSumber(sumber: string): string {
	return sumber === 'jadwal' ? 'Jadwal' : 'Dinas Kantor';
}

export function statusJadwalDiizinkan(status: StatusKehadiran): boolean {
	return ['ph', 'operasi', 'dinas_luar', 'izin', 'cuti', 'sakit'].includes(status);
}
