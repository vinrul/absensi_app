export type SatkerLevel = 'polda' | 'polres' | 'satker';

export interface Pengguna {
	id: string;
	nrp: string | null;
	username: string | null;
	jenis_akun: 'admin' | 'personel';
	nama: string;
	pangkat: string;
	jabatan: string;
	satker_id: string;
	satker_nama: string;
	satker_level: SatkerLevel;
	roles: string[];
	role_scopes: { role: string; scope_satker_id: string | null; scope_satker_nama: string | null }[];
	must_change_password: boolean;
	atasan_id: string | null;
	email?: string | null;
	phone?: string | null;
	foto_url?: string | null;
}

export interface LoginResponse {
	access_token: string;
	refresh_token: string;
	token_type: string;
	expires_in: number;
	user: Pengguna;
}

export interface TokenResponse {
	access_token: string;
	refresh_token: string;
	token_type: string;
	expires_in: number;
}

export interface Meta {
	page: number;
	per_page: number;
	total: number;
}

export interface ListResponse<T> {
	data: T[];
	meta: Meta;
}

export interface FotoWajah {
	id: string;
	foto_url: string;
	created_at: string;
}

// --------------------------------------------------------------------- absensi

export type JenisAbsen = 'masuk' | 'pulang';

export type StatusKehadiran =
	| 'dinas_kantor'
	| 'dinas_luar'
	| 'ph'
	| 'piket'
	| 'operasi'
	| 'pendidikan'
	| 'lepas_dinas'
	| 'libur_nasional'
	| 'cuti'
	| 'izin'
	| 'sakit'
	| 'tanpa_keterangan';

export type PiketJenis =
	| 'delapan_jam'
	| 'dua_belas_jam'
	| 'dua_puluh_empat_jam'
	| 'bebas';

export interface Absensi {
	id: string;
	tanggal: string;
	jenis: JenisAbsen;
	status_kehadiran: StatusKehadiran;
	piket_jenis?: PiketJenis | null;
	/** Check-out Dinas Kantor di luar kantor (tugas luar). */
	tugas_luar?: boolean;
	/** Baris lanjutan setelah check-out strong point pagi. */
	lanjut_dari_ph?: boolean;
	jam: string;
	jarak_m: number | null;
	dalam_radius: boolean;
	is_offline: boolean;
	is_mock_suspect: boolean;
	perlu_verifikasi: boolean;
	catatan_verifikator: string | null;
	foto_url: string | null;
}

export interface AbsensiHariIni {
	tanggal: string;
	masuk: Absensi | null;
	pulang: Absensi | null;
}

export interface KonteksAbsensi {
	tanggal: string;
	jam: string;
	aksi: 'checkin' | 'checkout' | 'selesai';
	jenis: JenisAbsen | null;
	status_terkunci: StatusKehadiran | null;
	piket_jenis_terkunci: PiketJenis | null;
	boleh_pendidikan: boolean;
	bisa_checkout_luar: boolean;
	bisa_alih_dinas_luar: boolean;
	catatan: string | null;
	buka_kantor: string;
	tutup_kantor: string;
	ada_jadwal_strong: boolean;
	ada_jadwal_strong_pagi: boolean;
	strong_terbuka: boolean;
}

export interface Geofence {
	titik_nama: string | null;
	jarak_m: number | null;
	radius_m: number | null;
	dalam_radius: boolean;
}

export interface TitikDinas {
	id: string;
	nama: string;
	jenis: string;
	latitude: number;
	longitude: number;
	radius_m: number;
	jarak_m: number | null;
	is_active: boolean;
	kode?: string;
}

export interface TitikApel {
	id: string;
	kode: string;
	nama: string;
	latitude: number;
	longitude: number;
	radius_m: number;
	is_active: boolean;
}

export interface TitikTerdekatResponse {
	titik: TitikDinas[];
	terdekat: Geofence;
}

export interface AbsensiResponse {
	data: Absensi;
	geofence: Geofence;
	server_time: string;
}

export interface AbsensiRequest {
	client_uuid: string;
	jenis: JenisAbsen;
	status_kehadiran: StatusKehadiran;
	piket_jenis?: PiketJenis | null;
	captured_at: string;
	latitude: number | null;
	longitude: number | null;
	akurasi_m: number | null;
	is_mock_suspect: boolean;
	is_offline: boolean;
	device_id: string | null;
	foto_base64: string | null;
	kode_titik?: string | null;
	kode_apel?: string | null;
	checkout_luar?: boolean | null;
	liveness_passed?: boolean | null;
	liveness_challenge?: string | null;
	liveness_skor?: number | null;
}

export interface AbsensiAntrean extends AbsensiRequest {
	dibuat_pada: number;
}

// ------------------------------------------------------------------- strong point

export interface JadwalPhSaya {
	id: string;
	satker_id: string;
	strong_point_id: string;
	strong_point_nama: string;
	latitude: number;
	longitude: number;
	radius_m: number;
	tanggal: string;
	jam_mulai: string;
	jam_selesai: string;
	sesi: 'pagi' | 'sore' | null;
	regu: string | null;
	catatan: string | null;
	peran: string | null;
}

export interface AbsensiPh {
	id: string;
	jadwal_ph_id: string;
	personel_id: string;
	personel_nama: string;
	personel_nrp: string;
	strong_point_id: string;
	strong_point_nama: string;
	satker_id: string;
	jenis: JenisAbsen;
	captured_at: string;
	jam: string;
	latitude: number | null;
	longitude: number | null;
	akurasi_m: number | null;
	jarak_m: number | null;
	dalam_radius: boolean;
	foto_url: string | null;
	is_offline: boolean;
	is_mock_suspect: boolean;
	perlu_verifikasi: boolean;
	liveness_passed?: boolean | null;
	liveness_challenge?: string | null;
	liveness_skor?: number | null;
	verified_at: string | null;
	catatan_verifikator: string | null;
	menit_telat: number;
	menit_pulang_cepat: number;
	lanjut_status?: StatusKehadiran | null;
}

export interface AbsensiPhRequest {
	client_uuid: string;
	jadwal_ph_id: string;
	jenis: JenisAbsen;
	captured_at: string;
	latitude: number | null;
	longitude: number | null;
	akurasi_m: number | null;
	is_mock_suspect: boolean;
	is_offline: boolean;
	foto_base64: string | null;
	lanjut_status?: 'dinas_kantor' | 'dinas_luar' | null;
	liveness_passed?: boolean | null;
	liveness_challenge?: string | null;
	liveness_skor?: number | null;
}

export interface AbsensiPhAntrean extends AbsensiPhRequest {
	dibuat_pada: number;
}

// ------------------------------------------------------------------ rencana kerja

export type StatusRencana = 'draft' | 'diajukan' | 'disetujui' | 'perlu_revisi' | 'ditolak';

export interface Lampiran {
	id: string;
	owner_type: string;
	owner_id: string;
	kategori: string;
	file_name: string;
	mime: string;
	size_bytes: number;
	storage_key: string;
	created_at: string;
}

export interface Tahapan {
	id: string;
	urutan: number;
	uraian: string;
	target_kuantitas: number | null;
	satuan: string | null;
	bobot: number | null;
	program: string | null;
	kegiatan: string | null;
	tujuan: string | null;
	indikator_kinerja: string | null;
	target_kualitas: string | null;
	tanggal_mulai: string | null;
	tanggal_selesai: string | null;
}

export interface Rencana {
	id: string;
	personel_id: string;
	personel_nama: string | null;
	personel_nrp: string | null;
	unit: string | null;
	program: string;
	kegiatan: string;
	uraian: string;
	tujuan: string | null;
	indikator_kinerja: string | null;
	jenis: string;
	dasar_jenis: 'sp' | 'tor' | 'perintah_lisan' | null;
	dasar_nomor: string | null;
	dasar_tanggal: string | null;
	dasar_perihal: string | null;
	target_kuantitas: number | null;
	satuan: string | null;
	target_kualitas: string | null;
	target_waktu: string | null;
	tanggal_mulai: string;
	tanggal_selesai: string;
	status: StatusRencana;
	catatan_atasan: string | null;
	jumlah_revisi: number;
}

export interface RencanaDetail extends Rencana {
	tahapan: Tahapan[];
	lampiran: Lampiran[];
}

export interface TahapanRequest {
	uraian: string;
	target_kuantitas: number | null;
	satuan: string | null;
	bobot: number | null;
	program: string | null;
	kegiatan: string | null;
	tujuan: string | null;
	indikator_kinerja: string | null;
	target_kualitas: string | null;
	tanggal_mulai: string | null;
	tanggal_selesai: string | null;
}

export interface RencanaRequest {
	periode_id: string | null;
	program: string;
	kegiatan: string;
	uraian: string;
	tujuan: string | null;
	indikator_kinerja: string | null;
	jenis: string;
	dasar_jenis: string | null;
	dasar_nomor: string | null;
	dasar_tanggal: string | null;
	dasar_perihal: string | null;
	target_kuantitas: number | null;
	satuan: string | null;
	target_kualitas: string | null;
	target_waktu: string | null;
	tanggal_mulai: string;
	tanggal_selesai: string;
	tahapan: TahapanRequest[];
	ajukan: boolean;
}

export type UbahRencanaRequest = Omit<RencanaRequest, 'periode_id' | 'ajukan'>;

// ------------------------------------------------------------------- hasil kerja

export type StatusHasil = 'draft' | 'diajukan' | 'terverifikasi' | 'perlu_revisi';

export interface Hasil {
	id: string;
	rencana_id: string;
	personel_id: string;
	personel_nama: string | null;
	personel_nrp: string | null;
	rencana_kegiatan: string | null;
	uraian_pelaksanaan: string;
	progres_persen: number;
	jumlah_realisasi: number | null;
	kendala: string | null;
	tanggal_realisasi: string;
	status: StatusHasil;
	skor_kuantitas: number | null;
	skor_kualitas: number | null;
	skor_waktu: number | null;
	skor_total: number | null;
	catatan_verifikator: string | null;
}

export interface HasilDetail extends Hasil {
	lampiran: Lampiran[];
}

export interface HasilRequest {
	rencana_id: string;
	uraian_pelaksanaan: string;
	progres_persen: number;
	jumlah_realisasi: number | null;
	kendala: string | null;
	tanggal_realisasi: string;
	ajukan: boolean;
}

export type UbahHasilRequest = Omit<HasilRequest, 'rencana_id' | 'ajukan'>;

// ------------------------------------------------------------------------ output

export type StatusOutput =
	| 'draft'
	| 'menunggu_verifikasi'
	| 'dalam_verifikasi'
	| 'disetujui'
	| 'perlu_revisi';

export interface Output {
	id: string;
	hasil_kerja_id: string;
	rencana_id: string;
	personel_id: string;
	personel_nama: string | null;
	personel_nrp: string | null;
	rencana_kegiatan: string | null;
	jenis_output: string;
	judul: string;
	uraian: string | null;
	tanggal_hasil: string;
	url_eksternal: string | null;
	status: StatusOutput;
	skor_kelengkapan: number | null;
	skor_kesesuaian: number | null;
	skor_keabsahan: number | null;
	skor_total: number | null;
	catatan_verifikator: string | null;
}

export interface OutputDetail extends Output {
	lampiran: Lampiran[];
}

export interface OutputRequest {
	hasil_kerja_id: string;
	jenis_output: string;
	judul: string;
	uraian: string | null;
	tanggal_hasil: string;
	url_eksternal: string | null;
	ajukan: boolean;
}

export type UbahOutputRequest = Omit<OutputRequest, 'hasil_kerja_id' | 'ajukan'>;

// --------------------------------------------------------------------- penilaian

export interface Periode {
	id: string;
	nama: string;
	tanggal_mulai: string;
	tanggal_selesai: string;
	status: 'open' | 'closed';
}

export interface Penilaian {
	id: string;
	personel_id: string;
	periode_id: string;
	personel_nama: string;
	personel_nrp: string;
	pangkat: string;
	jabatan: string;
	skor_absensi: number;
	skor_rencana_kerja: number;
	skor_hasil_kerja: number;
	skor_output: number;
	nilai_akhir: number;
	kategori: string;
	catatan_pimpinan: string | null;
	keputusan: string | null;
	computed_at: string;
}

export interface PenilaianDetailResponse {
	data: Penilaian;
	komponen: { indikator: string; skor: number }[];
}

// ------------------------------------------------------------------------ label

export const LABEL_STATUS_KEHADIRAN: Record<StatusKehadiran, string> = {
	dinas_kantor: 'Dinas Kantor',
	dinas_luar: 'Dinas Luar',
	ph: 'PH (Perintah Hadir)',
	piket: 'Piket / Shift',
	operasi: 'Operasi / Pam',
	pendidikan: 'Pendidikan',
	lepas_dinas: 'Lepas Dinas',
	libur_nasional: 'Libur Nasional',
	cuti: 'Cuti',
	izin: 'Izin',
	sakit: 'Sakit',
	tanpa_keterangan: 'Tanpa Keterangan'
};

export const LABEL_PIKET_JENIS: Record<PiketJenis, string> = {
	delapan_jam: 'Piket 8 Jam',
	dua_belas_jam: 'Piket 12 Jam',
	dua_puluh_empat_jam: 'Piket 24 Jam',
	bebas: 'Piket Bebas'
};

export const LABEL_STATUS_RENCANA: Record<StatusRencana, string> = {
	draft: 'Draft',
	diajukan: 'Diajukan',
	disetujui: 'Disetujui',
	perlu_revisi: 'Perlu Revisi',
	ditolak: 'Ditolak'
};

export const LABEL_JENIS_RENCANA: Record<string, string> = {
	harian: 'Harian',
	mingguan: 'Mingguan',
	bulanan: 'Bulanan',
	triwulan: 'Triwulan / Semester',
	penugasan_khusus: 'Penugasan Khusus'
};

export const LABEL_STATUS_HASIL: Record<StatusHasil, string> = {
	draft: 'Draft',
	diajukan: 'Menunggu Verifikasi',
	terverifikasi: 'Terverifikasi',
	perlu_revisi: 'Perlu Revisi'
};

export const LABEL_STATUS_OUTPUT: Record<StatusOutput, string> = {
	draft: 'Draft',
	menunggu_verifikasi: 'Menunggu Verifikasi',
	dalam_verifikasi: 'Dalam Verifikasi',
	disetujui: 'Disetujui',
	perlu_revisi: 'Perlu Revisi'
};

export const LABEL_JENIS_OUTPUT: Record<string, string> = {
	laporan: 'Laporan',
	dokumen_pendukung: 'Dokumen Pendukung',
	foto: 'Foto Kegiatan',
	video: 'Video Kegiatan',
	data_diagram: 'Data / Diagram',
	berita_acara: 'Berita Acara',
	surat_nota_dinas: 'Surat / Nota Dinas',
	link_sistem: 'Link / Sistem'
};

export const LABEL_KATEGORI: Record<string, string> = {
	sangat_baik: 'Sangat Baik',
	baik: 'Baik',
	cukup: 'Cukup',
	perlu_pembinaan: 'Perlu Pembinaan'
};

export const PANGKAT_POLRI = [
	'BHARADA',
	'BHARATU',
	'BHARAKA',
	'ABRIPDA',
	'ABRIPTU',
	'ABRIPKA',
	'BRIPDA',
	'BRIPTU',
	'BRIGPOL',
	'BRIPKA',
	'AIPDA',
	'AIPTU',
	'IPDA',
	'IPTU',
	'AKP',
	'KOMPOL',
	'AKBP',
	'KOMBES POL',
	'BRIGJEN POL',
	'IRJEN POL',
	'KOMJEN POL',
	'JENDERAL POL'
];

/** Pangkat PNS/ASN dari golongan terendah (I/a) sampai tertinggi (IV/e). */
export const PANGKAT_ASN = [
	'JURU MUDA (I/A)',
	'JURU MUDA TINGKAT I (I/B)',
	'JURU (I/C)',
	'JURU TINGKAT I (I/D)',
	'PENGATUR MUDA (II/A)',
	'PENGATUR MUDA TINGKAT I (II/B)',
	'PENGATUR (II/C)',
	'PENGATUR TINGKAT I (II/D)',
	'PENATA MUDA (III/A)',
	'PENATA MUDA TINGKAT I (III/B)',
	'PENATA (III/C)',
	'PENATA TINGKAT I (III/D)',
	'PEMBINA (IV/A)',
	'PEMBINA TINGKAT I (IV/B)',
	'PEMBINA UTAMA MUDA (IV/C)',
	'PEMBINA UTAMA MADYA (IV/D)',
	'PEMBINA UTAMA (IV/E)'
];

/** Pangkat PPPK dari golongan terendah (III) sampai tertinggi (IX). */
export const PANGKAT_PPPK = ['PPPK/III', 'PPPK/V', 'PPPK/VII', 'PPPK/IX'];

export const PANGKAT_SEMUA = [...PANGKAT_POLRI, ...PANGKAT_ASN, ...PANGKAT_PPPK];

const LABEL_PANGKAT: Record<string, string> = {
	BHARADA: 'Bhayangkara Dua (Bharada)',
	BHARATU: 'Bhayangkara Satu (Bharatu)',
	BHARAKA: 'Bhayangkara Kepala (Bharaka)',
	ABRIPDA: 'Ajun Brigadir Polisi Dua (Abripda)',
	ABRIPTU: 'Ajun Brigadir Polisi Satu (Abriptu)',
	ABRIPKA: 'Ajun Brigadir Polisi Kepala (Abripka)',
	BRIPDA: 'Brigadir Polisi Dua (Bripda)',
	BRIPTU: 'Brigadir Polisi Satu (Briptu)',
	BRIGPOL: 'Brigadir Polisi (Brigpol)',
	BRIPKA: 'Brigadir Polisi Kepala (Bripka)',
	AIPDA: 'Ajun Inspektur Polisi Dua (Aipda)',
	AIPTU: 'Ajun Inspektur Polisi Satu (Aiptu)',
	IPDA: 'Inspektur Polisi Dua (Ipda)',
	IPTU: 'Inspektur Polisi Satu (Iptu)',
	AKP: 'Ajun Komisaris Polisi (AKP)',
	KOMPOL: 'Komisaris Polisi (Kompol)',
	AKBP: 'Ajun Komisaris Besar Polisi (AKBP)',
	'KOMBES POL': 'Komisaris Besar Polisi (Kombes Pol)',
	'BRIGJEN POL': 'Brigadir Jenderal Polisi (Brigjen Pol)',
	'IRJEN POL': 'Inspektur Jenderal Polisi (Irjen Pol)',
	'KOMJEN POL': 'Komisaris Jenderal Polisi (Komjen Pol)',
	'JENDERAL POL': 'Jenderal Polisi',
	'JURU MUDA (I/A)': 'Juru Muda (Gol. I/a)',
	'JURU MUDA TINGKAT I (I/B)': 'Juru Muda Tingkat I (Gol. I/b)',
	'JURU (I/C)': 'Juru (Gol. I/c)',
	'JURU TINGKAT I (I/D)': 'Juru Tingkat I (Gol. I/d)',
	'PENGATUR MUDA (II/A)': 'Pengatur Muda (Gol. II/a)',
	'PENGATUR MUDA TINGKAT I (II/B)': 'Pengatur Muda Tingkat I (Gol. II/b)',
	'PENGATUR (II/C)': 'Pengatur (Gol. II/c)',
	'PENGATUR TINGKAT I (II/D)': 'Pengatur Tingkat I (Gol. II/d)',
	'PENATA MUDA (III/A)': 'Penata Muda (Gol. III/a)',
	'PENATA MUDA TINGKAT I (III/B)': 'Penata Muda Tingkat I (Gol. III/b)',
	'PENATA (III/C)': 'Penata (Gol. III/c)',
	'PENATA TINGKAT I (III/D)': 'Penata Tingkat I (Gol. III/d)',
	'PEMBINA (IV/A)': 'Pembina (Gol. IV/a)',
	'PEMBINA TINGKAT I (IV/B)': 'Pembina Tingkat I (Gol. IV/b)',
	'PEMBINA UTAMA MUDA (IV/C)': 'Pembina Utama Muda (Gol. IV/c)',
	'PEMBINA UTAMA MADYA (IV/D)': 'Pembina Utama Madya (Gol. IV/d)',
	'PEMBINA UTAMA (IV/E)': 'Pembina Utama (Gol. IV/e)',
	'PPPK/III': 'PPPK/III',
	'PPPK/V': 'PPPK/V',
	'PPPK/VII': 'PPPK/VII',
	'PPPK/IX': 'PPPK/IX'
};

export function labelPangkat(pangkat: string): string {
	return LABEL_PANGKAT[pangkat] ?? pangkat;
}
