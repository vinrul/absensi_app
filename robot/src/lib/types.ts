export interface ListResponse<T> {
	data: T[];
	meta: { page: number; per_page: number; total: number };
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

export interface RingkasanRobot {
	tanggal: string;
	anggota: number;
	anggota_aktif: number;
	jadwal_hari_ini: number;
	rencana: number;
	berhasil: number;
	gagal: number;
	dilewati: number;
	menunggu: number;
}

export interface PersonelRobot {
	personel_id: string;
	nrp: string | null;
	nama: string;
	pangkat: string;
	jabatan: string;
	satker_id: string;
	satker_nama: string;
	personel_aktif: boolean;
	sedang_pendidikan: boolean;
	aktif: boolean;
	jam_masuk_mulai: string;
	jam_masuk_selesai: string;
	jam_pulang_mulai: string;
	jam_pulang_selesai: string;
	kanal_absensi: 'android' | 'ios';
	jumlah_foto: number;
	created_at: string;
	updated_at: string;
}

export interface FotoWajahRobot {
	id: string;
	personel_id: string;
	foto_url: string;
	nama_berkas: string | null;
	created_at: string;
}

export interface TitikRingkas {
	id: string;
	nama: string;
	latitude: number;
	longitude: number;
	radius_m: number;
	jenis: string | null;
	is_active: boolean;
}

export interface PersonelRobotDetail extends PersonelRobot {
	foto_wajah: FotoWajahRobot[];
	titik_dinas: TitikRingkas[];
	penempatan: TitikRingkas[];
	siap: boolean;
	peringatan: string[];
}

export interface PersonelTersedia {
	id: string;
	nrp: string | null;
	nama: string;
	pangkat: string;
	jabatan: string;
	satker_id: string;
	satker_nama: string;
}

export interface JadwalRobot {
	id: string;
	personel_id: string;
	personel_nama: string;
	personel_nrp: string | null;
	satker_id: string;
	satker_nama: string;
	tanggal: string;
	status: StatusKehadiran;
	jam_mulai: string | null;
	jam_selesai: string | null;
	strong_point_id: string | null;
	strong_point_nama: string | null;
	titik_operasi_id: string | null;
	titik_operasi_nama: string | null;
	latitude: number | null;
	longitude: number | null;
	jadwal_ph_id: string | null;
	catatan: string | null;
	created_at: string;
	updated_at: string;
}

export interface PiketJenis {
	value: 'delapan_jam' | 'dua_belas_jam' | 'dua_puluh_empat_jam' | 'bebas';
	label: string;
}

export interface AbsensiItem {
	id: string;
	personel_id: string;
	tanggal: string;
	jenis: 'masuk' | 'pulang';
	status_kehadiran: StatusKehadiran;
	piket_jenis: string | null;
	via_apel: boolean;
	jam: string;
	captured_at: string;
	latitude: number | null;
	longitude: number | null;
	akurasi_m: number | null;
	jarak_m: number | null;
	dalam_radius: boolean;
	tugas_luar: boolean;
	is_offline: boolean;
	is_mock_suspect: boolean;
	perlu_verifikasi: boolean;
	liveness_passed: boolean | null;
	liveness_challenge: string | null;
	liveness_skor: number | null;
	verified_at: string | null;
	catatan_verifikator: string | null;
	foto_url: string | null;
	kanal: string | null;
	face_match_skor: number | null;
	face_match_lulus: boolean | null;
	face_match_model: string | null;
	face_match_foto_id: string | null;
}

export interface AbsensiGrup {
	personel_id: string;
	grup_id: string;
	tanggal: string;
	status_kehadiran: StatusKehadiran;
	piket_jenis: string | null;
	jadwal_ph_id: string | null;
	strong_point_id?: string | null;
	strong_point_nama?: string | null;
	personel_nama: string;
	personel_nrp: string | null;
	personel_pangkat: string;
	satker_id: string;
	satker_nama: string;
	pertama_at: string;
	terakhir_at: string;
	jumlah_baris: number;
	masuk: AbsensiItem | null;
	pulang: AbsensiItem | null;
}

export interface AktivitasRobot {
	id: string;
	personel_id: string;
	personel_nama: string;
	personel_nrp: string | null;
	satker_nama: string;
	tanggal: string;
	sesi_key: string;
	sumber: string;
	status: StatusKehadiran;
	jenis: 'masuk' | 'pulang';
	rencana_at: string;
	dijalankan_at: string | null;
	hasil: string;
	pesan: string | null;
	data: Record<string, unknown>;
}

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
	kode?: string;
}
