export type Role =
	| 'admin_sistem'
	| 'admin_polda'
	| 'admin_satker_polda'
	| 'admin_polres'
	| 'admin_satker_polres'
	| 'pimpinan'
	| 'pimpinan_polda'
	| 'pimpinan_satker_polda'
	| 'pimpinan_polres'
	| 'pimpinan_satker_polres'
	| 'atasan'
	| 'personel';

export type SatkerLevel = 'polda' | 'polres' | 'satker';

export interface RoleScope {
	role: Role;
	scope_satker_id: string | null;
	scope_satker_nama: string | null;
	scope_level: SatkerLevel | null;
}

export interface Satker {
	id: string;
	parent_id: string | null;
	level: SatkerLevel;
	nama: string;
	kode: string;
	alamat: string | null;
	timezone: string;
	hari_kerja: number[];
	jam_masuk: string;
	jam_pulang: string;
	jam_pulang_sabtu: string | null;
	is_active: boolean;
	foto_url: string | null;
}

export interface PengaturanJamBuka {
	menit_buka_absensi: number;
	menit_buka_strong_point: number;
	diperbarui_oleh: string | null;
	diperbarui_oleh_nama: string | null;
	diperbarui_pada: string | null;
}

export interface AdminAkun {
	id: string;
	username: string;
	nama: string;
	satker_id: string;
	satker_nama: string;
	satker_level: SatkerLevel;
	is_active: boolean;
	must_change_password: boolean;
	role: RoleScope | null;
}

export interface Periode {
	id: string;
	nama: string;
	tanggal_mulai: string;
	tanggal_selesai: string;
	status: 'open' | 'closed';
	dibuka_kembali_at: string | null;
	alasan_buka_kembali: string | null;
}

export interface KesiapanSatker {
	satker_id: string;
	satker_nama: string;
	satker_level: SatkerLevel;
	jumlah_personel: number;
	sudah_dinilai: number;
	belum_dinilai: number;
	siap_ditutup: boolean;
	ditandai_oleh: string | null;
	ditandai_oleh_nama: string | null;
	ditandai_at: string | null;
	catatan: string | null;
}

export interface KesiapanResponse {
	periode_id: string;
	periode_nama: string;
	periode_status: 'open' | 'closed';
	data: KesiapanSatker[];
	ringkasan: {
		total_satker: number;
		siap: number;
		belum_siap: number;
		total_personel: number;
		sudah_dinilai: number;
		belum_dinilai: number;
	};
}

export type JenisLibur = 'nasional' | 'cuti_bersama' | 'khusus';

export interface HariLibur {
	id: string;
	tanggal: string;
	nama: string;
	jenis: JenisLibur;
	satker_id: string | null;
	satker_nama: string | null;
	is_active: boolean;
}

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
	personel_id?: string;
	satker_id?: string;
	personel_nama?: string;
	personel_nrp?: string;
	personel_pangkat?: string;
	unit?: string | null;
	tanggal: string;
	jenis: 'masuk' | 'pulang';
	status_kehadiran: StatusKehadiran;
	piket_jenis?: PiketJenis | null;
	liveness_passed?: boolean | null;
	/** Check-out Dinas Kantor di luar kantor (tugas luar). */
	tugas_luar?: boolean;
	/** Baris lanjutan setelah check-out strong point pagi. */
	lanjut_dari_ph?: boolean;
	/** Check-in Dinas Kantor dilakukan melalui titik apel. */
	via_apel?: boolean;
	titik_apel_id?: string | null;
	jam: string;
	jarak_m?: number | null;
	dalam_radius?: boolean;
	is_offline?: boolean;
	is_mock_suspect?: boolean;
	perlu_verifikasi?: boolean;
		verified_at?: string | null;
		catatan_verifikator?: string | null;
		foto_url?: string | null;
		/** Kanal klien saat absensi dicatat (web/android/personel_web/ios). */
		kanal?: string | null;
		/** Face match selfie terhadap foto referensi (null = belum ada data). */
		face_match_skor?: number | null;
		face_match_lulus?: boolean | null;
		face_match_model?: string | null;
		face_match_foto_id?: string | null;
		}

	/** Satu baris per personel per tanggal: absen masuk dan pulang digabung. */
export interface AbsensiHarian {
	personel_id: string;
	satker_id: string;
	personel_nama: string;
	personel_nrp: string;
	personel_pangkat: string;
	unit: string | null;
	tanggal: string;
	masuk_jam: string | null;
	pulang_jam: string | null;
	masuk_latitude: number | null;
	masuk_longitude: number | null;
	pulang_latitude: number | null;
	pulang_longitude: number | null;
	status_masuk: StatusKehadiran | null;
	status_pulang: StatusKehadiran | null;
	piket_jenis: PiketJenis | null;
	alih_dari: StatusKehadiran | null;
	tugas_luar: boolean;
	lanjut_status: StatusKehadiran | null;
	masuk_kanal?: string | null;
	pulang_kanal?: string | null;
	liveness_passed: boolean | null;
	face_match_skor: number | null;
	face_match_lulus: boolean | null;
	is_offline: boolean;
	is_mock_suspect: boolean;
	luar_radius: boolean;
	perlu_verifikasi: boolean;
	perlu_verifikasi_ids: string[];
	ph_hadir: boolean;
	/** Check-in Dinas Kantor dilakukan melalui titik apel. */
	via_apel: boolean;
	titik_apel_nama: string | null;
	verified_at: string | null;
	catatan_verifikator: string | null;
	menit_telat: number;
	menit_pulang_cepat: number;
	foto_url: string | null;
	foto_masuk_url: string | null;
	foto_pulang_url: string | null;
}

/** Detail satu hari pada matriks rekap kehadiran. */
export interface AbsensiMatriksSesiStrong {
	jadwal_ph_id: string;
	sesi: string | null;
	strong_point_nama: string;
	jam_mulai: string;
	jam_selesai: string;
	masuk_jam: string | null;
	pulang_jam: string | null;
	menit_telat: number;
	menit_pulang_cepat: number;
	lanjut_status: StatusKehadiran | null;
	tc: boolean;
	tidak_absen: boolean;
}

export interface AbsensiMatriksHari {
	status: StatusKehadiran | null;
	status_masuk: StatusKehadiran | null;
	status_pulang: StatusKehadiran | null;
	piket_jenis: PiketJenis | null;
	alih_dari: StatusKehadiran | null;
	tugas_luar: boolean;
	lanjut_status: StatusKehadiran | null;
	masuk_kanal?: string | null;
	pulang_kanal?: string | null;
	liveness_passed: boolean | null;
	face_match_skor: number | null;
	face_match_lulus: boolean | null;
	masuk_jam: string | null;
	pulang_jam: string | null;
	menit_telat: number;
	menit_pulang_cepat: number;
	masuk_latitude: number | null;
	masuk_longitude: number | null;
	pulang_latitude: number | null;
	pulang_longitude: number | null;
	ph_hadir: boolean;
	jadwal_strong: boolean;
	ph_absen: boolean;
	/** Check-in Dinas Kantor dilakukan melalui titik apel. */
	via_apel: boolean;
	titik_apel_nama: string | null;
	sesi_strong: AbsensiMatriksSesiStrong[];
	luar_radius: boolean;
	is_offline: boolean;
	is_mock_suspect: boolean;
	perlu_verifikasi: boolean;
	foto_masuk_url: string | null;
	foto_pulang_url: string | null;
	/** Hari kerja efektif tanpa catatan absensi sama sekali. */
	tidak_absen: boolean;
	/** Check-in tanpa check-out pada tanggal yang sudah lewat. */
	tc: boolean;
	/** Hari setelah shift piket/operasi yang diakhiri check-out (lepas dinas). */
	lepas_dinas: boolean;
}

export interface AbsensiMatriksPersonel {
	personel_id: string;
	nama: string;
	nrp: string;
	pangkat: string;
	satker_id: string;
	satker_nama: string;
	unit: string | null;
	is_active: boolean;
	hari: Record<string, AbsensiMatriksHari>;
}

export interface AbsensiMatriksResponse {
	rentang: { dari: string; sampai: string };
	tanggal: string[];
	meta?: {
		page: number;
		per_page: number;
		total: number;
		total_pages: number;
	};
	data: AbsensiMatriksPersonel[];
}

export interface FotoAbsensi {
	id: string;
	tanggal: string;
	jenis: 'masuk' | 'pulang';
	jam: string;
	status_kehadiran: StatusKehadiran;
	foto_url: string;
}

export interface RekapAbsensi {
	personel_id: string;
	nama: string;
	nrp: string;
	pangkat: string;
	jabatan: string;
	unit: string | null;
	hadir: number;
	/** Check-in Dinas Kantor melalui titik apel. */
	apel: number;
	dinas_luar: number;
	piket: number;
	telat: number;
	menit_telat: number;
	cuti: number;
	izin: number;
	sakit: number;
	libur_nasional: number;
	tanpa_keterangan: number;
	menunggu_verifikasi: number;
	face_match_gagal: number;
	face_match_cocok: number;
}

export interface AuditLog {
	id: string;
	actor_id: string | null;
	actor_nama: string | null;
	aksi: string;
	entitas: string;
	entitas_id: string | null;
	ip: string | null;
	user_agent: string | null;
	before_data: unknown;
	after_data: unknown;
	created_at: string;
}

export interface TitikDinas {
	id: string;
	satker_id: string;
	nama: string;
	jenis: 'kantor' | 'luar';
	latitude: number;
	longitude: number;
	radius_m: number;
	is_active: boolean;
	/** Kode QR pendek yang stabil untuk kartu titik dinas. */
	kode: string;
}

/** Titik apel global yang dapat dipakai semua satker. */
export interface TitikApel {
	id: string;
	nama: string;
	latitude: number;
	longitude: number;
	radius_m: number;
	is_active: boolean;
	/** Kode QR pendek yang stabil untuk kartu titik apel. */
	kode: string;
}

/** Operasi: nama dan rentang tanggal pelaksanaan. */
export interface Operasi {
	id: string;
	nama: string;
	tanggal_mulai: string;
	tanggal_selesai: string;
	jumlah_titik: number;
	aktif_hari_ini: boolean;
}

/** Titik lokasi milik satu operasi (radius untuk perbandingan rekap). */
export interface TitikOperasi {
	id: string;
	operasi_id: string;
	operasi_nama: string;
	nama: string;
	alamat: string | null;
	latitude: number;
	longitude: number;
	radius_m: number;
	is_active: boolean;
	kode: string;
}

export interface RekapOperasiRow {
	absensi_id: string;
	personel_id: string;
	nama: string;
	nrp: string;
	pangkat: string;
	unit: string | null;
	satker_id: string;
	satker_nama: string;
	tanggal: string;
	masuk_jam: string;
	pulang_jam: string | null;
	pulang_tanggal: string | null;
	menit_durasi: number | null;
	latitude: number | null;
	longitude: number | null;
	titik_operasi_id: string | null;
	titik_operasi_nama: string | null;
	titik_operasi_latitude: number | null;
	titik_operasi_longitude: number | null;
	radius_m: number | null;
	jarak_m: number | null;
	dalam_radius: boolean | null;
}

export interface RingkasanRekapOperasi {
	jumlah_sesi: number;
	jumlah_personel: number;
	dalam_radius: number;
	di_luar_radius: number;
	tanpa_titik: number;
	belum_checkout: number;
}

export interface RekapOperasiResponse {
	operasi: {
		id: string;
		nama: string;
		tanggal_mulai: string;
		tanggal_selesai: string;
	};
	rentang: { dari: string; sampai: string };
	di_luar_rentang: boolean;
	data: RekapOperasiRow[];
	ringkasan: RingkasanRekapOperasi;
}

export type StatusRencana = 'draft' | 'diajukan' | 'disetujui' | 'perlu_revisi' | 'ditolak';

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

export interface Tahapan {
	id: string;
	urutan: number;
	uraian: string;
	target_kuantitas: number | null;
	satuan: string | null;
	bobot: number | null;
	program?: string | null;
	kegiatan?: string | null;
	tujuan?: string | null;
	indikator_kinerja?: string | null;
	target_kualitas?: string | null;
	tanggal_mulai?: string | null;
	tanggal_selesai?: string | null;
}

export interface RencanaDetail extends Rencana {
	tahapan: Tahapan[];
	lampiran: Lampiran[];
}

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

export type Kategori = 'sangat_baik' | 'baik' | 'cukup' | 'perlu_pembinaan';

export interface Penilaian {
	id: string;
	personel_id: string;
	periode_id: string;
	satker_id: string;
	personel_nama: string;
	personel_nrp: string;
	pangkat: string;
	jabatan: string;
	unit: string | null;
	skor_absensi: number;
	skor_rencana_kerja: number;
	skor_hasil_kerja: number;
	skor_output: number;
	nilai_akhir: number;
	kategori: Kategori;
	catatan_pimpinan: string | null;
	keputusan: 'disetujui' | 'perlu_perbaikan' | null;
	computed_at: string;
}

export type FaceStatus = 'belum' | 'menunggu' | 'ditolak' | 'siap';

export interface Personel {
	id: string;
	nrp: string;
	nama: string;
	pangkat: string;
	jabatan: string;
	unit: string | null;
	personel_nama: string;
	personel_nrp: string;
	satker_id: string;
	satker_nama: string;
	satker_level: SatkerLevel;
	atasan_id: string | null;
	atasan_nama: string | null;
	email: string | null;
	phone: string | null;
	is_active: boolean;
	sedang_pendidikan: boolean;
	roles: RoleScope[];
	/** Satu foto wajah perwakilan bila personel sudah mengunggah foto. */
	foto_wajah_url?: string | null;
	/** Status kesiapan foto wajah untuk face verifikasi. */
	face_status: FaceStatus;
	/** Alasan penolakan terakhir bila status `ditolak`. */
	face_status_alasan: string | null;
}

export interface AksesWebPersonel {
	personel_id: string;
	nrp: string;
	nama: string;
	pangkat: string;
	jabatan: string;
	unit: string | null;
	satker_id: string;
	satker_nama: string;
	aktif: boolean;
	keterangan: string | null;
	berlaku_sampai: string | null;
	ditambahkan_oleh: string | null;
	ditambahkan_oleh_nama: string | null;
	ditambahkan_at: string;
	diubah_at: string;
	terakhir_login_at: string | null;
}

export interface ImporAksesWebPersonelHasil {
	ditambahkan: string[];
	sudah_ada: string[];
	tidak_ditemukan: string[];
	ditolak: { nrp: string; alasan: string }[];
}

export interface FotoWajahDitolak {
	foto_id: string;
	personel_id: string;
	nrp: string;
	nama: string;
	pangkat: string;
	jabatan: string;
	unit: string | null;
	satker_id: string;
	satker_nama: string;
	personel_is_active: boolean;
	foto_url: string;
	alasan: string | null;
	model: string;
	jumlah_wajah: number;
	det_score: number | null;
	lebar: number | null;
	tinggi: number | null;
	bbox: number[];
	pengunggah_nama: string | null;
	diunggah_at: string;
	ditolak_at: string;
}

export interface RingkasanDashboard {
	periode_id: string;
	periode_nama: string;
	periode: string;
	total_personel: number;
	hadir_hari_ini: number;
	persen_hadir: number;
	total_rencana: number;
	total_hasil: number;
	total_output: number;
	rata_rata_nilai: number;
}

export interface ListResponse<T> {
	data: T[];
	meta: { page: number; per_page: number; total: number };
}

export type StatusMutasi = 'terjadwal' | 'diterapkan' | 'dibatalkan' | 'gagal';

export type JenisMutasi = 'dalam_polda' | 'keluar_polda';

export interface MutasiList {
	id: string;
	nomor_sk: string | null;
	tanggal_sk: string | null;
	tanggal_mutasi: string;
	keterangan: string | null;
	status: StatusMutasi;
	dibuat_oleh: string | null;
	dibuat_oleh_nama: string | null;
	dibuat_at: string;
	diterapkan_at: string | null;
	alasan_gagal: string | null;
	jumlah_personel: number;
	jumlah_dalam_polda: number;
	jumlah_keluar_polda: number;
	ringkasan_tujuan: string;
}

export interface MutasiPersonel {
	id: string;
	mutasi_id: string;
	personel_id: string;
	jenis: JenisMutasi;
	personel_nama: string;
	personel_nrp: string;
	personel_pangkat: string;
	personel_is_active: boolean;
	satker_asal_id: string | null;
	satker_asal_nama: string | null;
	unit_asal: string | null;
	jabatan_asal: string | null;
	atasan_asal_id: string | null;
	satker_tujuan_id: string | null;
	satker_tujuan_nama: string | null;
	instansi_tujuan: string | null;
	unit_tujuan: string | null;
	jabatan_tujuan: string | null;
	atasan_tujuan_id: string | null;
	atasan_tujuan_nama: string | null;
}

export interface MutasiDetail {
	id: string;
	nomor_sk: string | null;
	tanggal_sk: string | null;
	tanggal_mutasi: string;
	keterangan: string | null;
	status: StatusMutasi;
	dibuat_oleh: string | null;
	dibuat_oleh_nama: string | null;
	dibuat_at: string;
	diterapkan_at: string | null;
	alasan_gagal: string | null;
	personel: MutasiPersonel[];
}

export interface MutasiKeluarRow {
	id: string;
	mutasi_id: string;
	personel_id: string;
	nrp: string;
	nama: string;
	pangkat: string;
	satker_asal_id: string | null;
	satker_asal_nama: string | null;
	instansi_tujuan: string | null;
	tanggal_mutasi: string;
	nomor_sk: string | null;
	tanggal_sk: string | null;
	keterangan: string | null;
	diterapkan_at: string | null;
}

export const LABEL_STATUS_KEHADIRAN: Record<StatusKehadiran, string> = {
	dinas_kantor: 'Dinas Kantor',
	dinas_luar: 'Dinas Luar',
	ph: 'PH (Perintah Hadir)',
	piket: 'Piket/Shift',
	operasi: 'Operasi/Pam',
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
	triwulan: 'Triwulan',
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

export const LABEL_KATEGORI: Record<Kategori, string> = {
	sangat_baik: 'Sangat Baik',
	baik: 'Baik',
	cukup: 'Cukup',
	perlu_pembinaan: 'Perlu Pembinaan'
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

// ------------------------------------------------------------------ PH module

export interface StrongPoint {
	id: string;
	satker_id: string;
	nama: string;
	alamat: string | null;
	latitude: number;
	longitude: number;
	radius_m: number;
	is_active: boolean;
}

export interface PersonelJadwalPh {
	personel_id: string;
	nama: string;
	nrp: string;
	pangkat: string;
	unit: string | null;
	peran: string | null;
}

export interface JadwalPh {
	id: string;
	satker_id: string;
	strong_point_id: string;
	strong_point_nama: string;
	tanggal: string;
	jam_mulai: string;
	jam_selesai: string;
	sesi: 'pagi' | 'sore' | null;
	regu: string | null;
	catatan: string | null;
	disalin_dari_bulan: string | null;
	sesuai_penempatan: boolean;
	jumlah_personel: number;
	personel: PersonelJadwalPh[];
}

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
	sesuai_penempatan: boolean;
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
	jenis: 'masuk' | 'pulang';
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
	/** Kanal klien saat absensi PH dicatat. */
	kanal?: string | null;
	face_match_skor: number | null;
	face_match_lulus: boolean | null;
	face_match_model?: string | null;
	face_match_foto_id?: string | null;
}

export interface RekapPh {
	personel_id: string;
	nama: string;
	nrp: string;
	pangkat: string;
	unit: string | null;
	jumlah_jadwal: number;
	hadir: number;
	hanya_check_in: number;
	tidak_hadir: number;
	tanggal_tidak_hadir: string[];
	tanggal_hanya_check_in: string[];
	menunggu_verifikasi: number;
	total_menit_telat: number;
	total_menit_pulang_cepat: number;
	face_match_gagal: number;
	face_match_cocok: number;
}

export interface RekapPhHarian {
	tanggal: string;
	jadwal_ph_id: string;
	sesi: string | null;
	jam_mulai: string;
	jam_selesai: string;
	strong_point_nama: string;
	strong_point_id: string;
	strong_point_latitude: number;
	strong_point_longitude: number;
	strong_point_radius_m: number;
	regu: string | null;
	personel_id: string;
	satker_id: string;
	nama: string;
	nrp: string;
	pangkat: string;
	unit: string | null;
	masuk_jam: string | null;
	pulang_jam: string | null;
	masuk_latitude: number | null;
	masuk_longitude: number | null;
	menit_telat: number;
	menit_pulang_cepat: number;
	lanjut_status: StatusKehadiran | null;
	masuk_kanal?: string | null;
	pulang_kanal?: string | null;
	face_match_skor: number | null;
	face_match_lulus: boolean | null;
}

export interface PenempatanPh {
	personel_id: string;
	nama: string;
	nrp: string;
	pangkat: string;
	unit: string | null;
	satker_id: string;
	strong_point_id: string | null;
	strong_point_nama: string | null;
}

export interface JadwalAnggotaItem {
	jadwal_ph_id: string;
	tanggal: string;
	sesi: 'pagi' | 'sore';
	strong_point_nama: string;
	jam_mulai: string;
	jam_selesai: string;
	regu: string | null;
	terkunci: boolean;
	sesuai_penempatan: boolean;
}

export interface JadwalAnggotaResponse {
	personel: {
		id: string;
		nama: string;
		nrp: string;
		pangkat: string;
		satker_id: string;
		satker_nama: string;
	};
	bulan: string;
	jadwal: JadwalAnggotaItem[];
}

export interface FotoWajah {
	id: string;
	foto_url: string;
	created_at: string;
}

export interface StatusJadwalPh {
	bulan: string;
	bulan_depan: string;
	jumlah_jadwal: number;
	jumlah_bulan_depan: number;
	perlu_susun_bulan_depan: boolean;
	disalin_dari_bulan: string | null;
}

export interface FotoPh {
	id: string;
	tanggal: string;
	jenis: 'masuk' | 'pulang';
	jam: string;
	strong_point_nama: string;
	foto_url: string;
}

export type PlatformAplikasi = 'android' | 'ios';
export type KanalAplikasi = 'play' | 'apk' | 'appstore';

export interface VersiAplikasi {
	platform: PlatformAplikasi;
	channel: KanalAplikasi;
	min_version_code: number;
	min_version_name: string;
	latest_version_code: number;
	latest_version_name: string;
	store_url: string | null;
	apk_url: string | null;
	apk_sha256: string | null;
	apk_size_bytes: number | null;
	catatan_rilis: string | null;
	aktif: boolean;
	diubah_oleh: string | null;
	diubah_oleh_nama: string | null;
	diubah_at: string;
}

export interface UploadApkHasil {
	apk_url: string;
	apk_sha256: string;
	apk_size_bytes: number;
	nama_file: string;
}

export interface LokasiTerakhir {
	personel_id: string;
	nama: string;
	nrp: string;
	pangkat: string;
	unit: string | null;
	satker_id: string;
	satker_nama: string;
	latitude: number | null;
	longitude: number | null;
	akurasi_m: number | null;
	captured_at: string | null;
	diterima_at: string | null;
	is_mock_suspect: boolean;
	jadwal_ph_id: string | null;
	strong_point_id: string | null;
	strong_point_nama: string | null;
	sesi: string | null;
	strong_point_latitude: number | null;
	strong_point_longitude: number | null;
	radius_m: number | null;
	jarak_m: number | null;
	dalam_radius: boolean | null;
}
