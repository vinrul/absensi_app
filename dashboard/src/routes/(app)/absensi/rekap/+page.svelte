<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { api, apiBlob, apiBlobUrl, ApiError } from '#lib/api/client';
	import type {
		AbsensiHarian,
		AbsensiMatriksHari,
		AbsensiMatriksPersonel,
		AbsensiMatriksResponse,
		AbsensiMatriksSesiStrong,
		FotoAbsensi,
		ListResponse,
		Personel,
		RekapAbsensi,
		Satker,
		StatusKehadiran,
		StrongPoint,
		TitikDinas
	} from '#lib/types';
	import { adalahPimpinanSaja, bolehAksesPeta, profilAkses } from '#lib/stores/session.svelte';
	import { LABEL_STATUS_KEHADIRAN } from '#lib/types';
	import Badge from '#lib/components/Badge.svelte';
	import Combobox from '#lib/components/Combobox.svelte';
	import FaceMatchBadge from '#lib/components/FaceMatchBadge.svelte';
	import KanalBadge from '#lib/components/KanalBadge.svelte';
	import Icon from '#lib/components/Icon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import Pagination from '#lib/components/Pagination.svelte';
	import PetaLokasi from '#lib/components/PetaLokasi.svelte';
	import PetaRekapHarian from '#lib/components/PetaRekapHarian.svelte';
	import FilterWilayah from '#lib/components/FilterWilayah.svelte';
	import {
		labelSemuaSatker,
		opsiSatkerWilayah,
		satkerEfektif
	} from '#lib/satker';
	import { alamatDariKoordinat } from '#lib/geocode';
	import { bandingPangkat, urutPangkat } from '#lib/peta';

	type TabId = 'rekap' | 'harian' | 'verifikasi' | 'detail';

	const TAB: { id: TabId; label: string; keterangan: string }[] = [
		{
			id: 'rekap',
			label: 'Rekap Kehadiran',
			keterangan:
				'Matriks status, jam, telat, dan pulang cepat per tanggal (maks. 31 hari) atau ringkasan per personel.'
		},
		{
			id: 'harian',
			label: 'Rekap Harian',
			keterangan:
				'Ringkasan satu tanggal: tidak absen, jadwal PH, sudah PH, dan jumlah tiap status kehadiran.'
		},
		{
			id: 'verifikasi',
			label: 'Verifikasi',
			keterangan: 'Absensi offline, mock GPS, atau di luar radius yang menunggu keputusan.'
		},
		{
			id: 'detail',
			label: 'Detail per Orang',
			keterangan: 'Riwayat absensi harian satu personel pada periode terpilih.'
		}
	];

	let tab = $state<TabId>('rekap');
	const profil = $derived(profilAkses());
	const bolehPeta = $derived(bolehAksesPeta());
	const verifikasiDibatasi = $derived(adalahPimpinanSaja() || profil === 'satker');
	const tabTampil = $derived(
		TAB.filter((item) => !(item.id === 'verifikasi' && verifikasiDibatasi))
	);
	let satkerList = $state<Satker[]>([]);
	let siapMuat = $state(false);

	type OpsiPersonel = { value: string; label: string; keterangan?: string };
	let rekapPersonelPilihan = $state<OpsiPersonel | null>(null);
	let verifPersonelPilihan = $state<OpsiPersonel | null>(null);
	let detailPersonelPilihan = $state<OpsiPersonel | null>(null);
	let detailPersonel = $state<Personel | null>(null);
	let tokenDetailPersonel = 0;

	function tanggalHariIni() {
		const bagian = new Intl.DateTimeFormat('en-CA', {
			timeZone: 'Asia/Makassar',
			year: 'numeric',
			month: '2-digit',
			day: '2-digit'
		}).formatToParts(new Date());
		const ambil = (jenis: string) => bagian.find((item) => item.type === jenis)?.value ?? '';
		return `${ambil('year')}-${ambil('month')}-${ambil('day')}`;
	}

	function awalBulan() {
		return `${tanggalHariIni().slice(0, 7)}-01`;
	}

	function rentangBawaan() {
		return { dari: awalBulan(), sampai: tanggalHariIni() };
	}

	// Filter dipisah per tab agar tidak saling mengubah.
	let filter = $state({
		rekap: {
			...rentangBawaan(),
			satker_id: '',
			polda_id: '',
			polres_id: '',
			personel_id: '',
			pangkat: ''
		},
		harian: { tanggal: tanggalHariIni(), satker_id: '', polda_id: '', polres_id: '' },
		verifikasi: {
			...rentangBawaan(),
			satker_id: '',
			polda_id: '',
			polres_id: '',
			personel_id: ''
		},
		detail: {
			...rentangBawaan(),
			satker_id: '',
			polda_id: '',
			polres_id: '',
			personel_id: ''
		}
	});

	    let rekap = $state<RekapAbsensi[]>([]);
	    let rekapRentang = $state('');
	    let halamanRekap = $state(1);

	    let modeRekap = $state<'matriks' | 'ringkasan'>('matriks');
	    let matriks = $state<AbsensiMatriksResponse | null>(null);
	    let halamanMatriks = $state(1);
	    let perPageMatriks = $state(25);
	    let totalMatriks = $state(0);
	    let tokenRekap = 0;
	    const matriksTampil = $derived(urutPangkat(matriks?.data ?? []));
	    const opsiPangkatRekap = $derived.by(() => {
	        const daftar = new Set<string>();
	        for (const row of rekap) if (row.pangkat) daftar.add(row.pangkat);
	        return [...daftar]
	            .sort((a, b) => a.localeCompare(b, 'id'))
	            .map((pangkat) => ({ value: pangkat, label: pangkat }));
	    });

	    type PilihanMatriks = {
	        personel: AbsensiMatriksPersonel;
	        tanggal: string;
	        hari: AbsensiMatriksHari;
	    };
	    let pilihMatriks = $state<PilihanMatriks | null>(null);
	    let alamatMatriks = $state<string | null>(null);
	    let memuatAlamat = $state(false);
	    let fotoMasukMatriks = $state<string | null>(null);
	    let fotoPulangMatriks = $state<string | null>(null);
	    let tokenMatriks = 0;

	    let matriksHarian = $state<AbsensiMatriksResponse | null>(null);
	    const daftarHarian = $derived.by(() => urutPangkat(matriksHarian?.data ?? []));
	let modeHarian = $state<'ringkasan' | 'peta'>('ringkasan');
	$effect(() => {
		if (!bolehPeta && modeHarian === 'peta') modeHarian = 'ringkasan';
	});
	    let titikDinasHarian = $state<TitikDinas[]>([]);
	    let strongPointHarian = $state<StrongPoint[]>([]);

	    type KategoriHarian = {
	        id: string;
	        label: string;
	        keterangan: string;
	        tone: 'green' | 'amber' | 'red' | 'blue' | 'slate' | 'gold';
	        orang: AbsensiMatriksPersonel[];
	        /** Khusus kartu Jadwal PH. */
	        phSudah?: number;
	        phBelum?: number;
	    };
	    let kategoriHarian = $state<KategoriHarian | null>(null);

	let daftarVerifikasi = $state<ListResponse<AbsensiHarian> | null>(null);
	let halamanVerifikasi = $state(1);

	let detail = $state<ListResponse<AbsensiHarian> | null>(null);
	let halamanDetail = $state(1);

	let memuat = $state(false);
	let mengekspor = $state(false);
	let error = $state<string | null>(null);

	let pilihVerifikasi = $state<AbsensiHarian | null>(null);
	let catatan = $state('');
	let fotoVerifikasi = $state<string | null>(null);

	type ItemGaleri = { url: string; caption: string };
	let galeri = $state<{ nama: string; memuat: boolean; item: ItemGaleri[] } | null>(null);
	let fotoDetail = $state<ItemGaleri | null>(null);
	let petaDetail = $state<AbsensiHarian | null>(null);

	let perPage = $state(25);
	const rekapTampil = $derived(
		urutPangkat(
			filter.rekap.pangkat
				? rekap.filter((row) => row.pangkat === filter.rekap.pangkat)
				: rekap
		)
	);
	const totalHalamanRekap = $derived(Math.max(1, Math.ceil(rekapTampil.length / perPage)));
	const halamanRekapAman = $derived(Math.min(halamanRekap, totalHalamanRekap));
	const rekapHalaman = $derived(
		rekapTampil.slice((halamanRekapAman - 1) * perPage, halamanRekapAman * perPage)
	);

	const tabAktif = $derived(tabTampil.find((item) => item.id === tab) ?? TAB[0]);
	const satkerMap = $derived(new Map(satkerList.map((s) => [s.id, s.nama])));
	const detailPersonelTampil = $derived.by(() => {
		if (detailPersonel) {
			return {
				inisial: detailPersonel.nama.charAt(0),
				nama: detailPersonel.nama,
				keterangan: [detailPersonel.pangkat, detailPersonel.nrp, detailPersonel.satker_nama]
					.filter(Boolean)
					.join(' · ')
			};
		}
		if (detailPersonelPilihan) {
			return {
				inisial: detailPersonelPilihan.label.charAt(0),
				nama: detailPersonelPilihan.label,
				keterangan: detailPersonelPilihan.keterangan ?? ''
			};
		}
		return null;
	});

	const satkerRekap = $derived(
		satkerEfektif(filter.rekap.satker_id, filter.rekap.polres_id, filter.rekap.polda_id)
	);
	const satkerHarian = $derived(
		satkerEfektif(filter.harian.satker_id, filter.harian.polres_id, filter.harian.polda_id)
	);
	const satkerVerifikasi = $derived(
		satkerEfektif(
			filter.verifikasi.satker_id,
			filter.verifikasi.polres_id,
			filter.verifikasi.polda_id
		)
	);
	const satkerDetail = $derived(
		satkerEfektif(filter.detail.satker_id, filter.detail.polres_id, filter.detail.polda_id)
	);

	function opsiSatker(daftar: Satker[]) {
		return daftar.map((s) => ({ value: s.id, label: s.nama }));
	}
	const opsiSatkerRekap = $derived(
		opsiSatker(opsiSatkerWilayah(satkerList, filter.rekap.polda_id, filter.rekap.polres_id))
	);
	const opsiSatkerHarian = $derived(
		opsiSatker(opsiSatkerWilayah(satkerList, filter.harian.polda_id, filter.harian.polres_id))
	);
	const opsiSatkerVerifikasi = $derived(
		opsiSatker(
			opsiSatkerWilayah(satkerList, filter.verifikasi.polda_id, filter.verifikasi.polres_id)
		)
	);
	const opsiSatkerDetail = $derived(
		opsiSatker(opsiSatkerWilayah(satkerList, filter.detail.polda_id, filter.detail.polres_id))
	);
	const labelSatkerRekap = $derived(
		labelSemuaSatker(satkerList, filter.rekap.polda_id, filter.rekap.polres_id)
	);
	const labelSatkerHarian = $derived(
		labelSemuaSatker(satkerList, filter.harian.polda_id, filter.harian.polres_id)
	);
	const labelSatkerVerifikasi = $derived(
		labelSemuaSatker(satkerList, filter.verifikasi.polda_id, filter.verifikasi.polres_id)
	);
	const labelSatkerDetail = $derived(
		labelSemuaSatker(satkerList, filter.detail.polda_id, filter.detail.polres_id)
	);

	type HasilCariPersonel = { opsi: OpsiPersonel[]; ada_lagi: boolean };

	async function cariPersonel(
		satkerId: string,
		kataKunci: string,
		halaman = 1
	): Promise<HasilCariPersonel> {
		// Saat filter satker/polda aktif, muat sekali (maks. 200) tanpa muat bertahap.
		const perHalaman = satkerId ? 200 : 100;
		const params = new URLSearchParams({
			page: String(halaman),
			per_page: String(perHalaman)
		});
		const q = kataKunci.trim();
		if (q) params.set('q', q);
		if (satkerId) params.set('satker_id', satkerId);
		const hasil = await api<ListResponse<Personel>>(`/personel?${params}`);
		return {
			opsi: hasil.data.map((orang) => ({
				value: orang.id,
				label: orang.nama,
				keterangan: orang.nrp || undefined
			})),
			ada_lagi: !satkerId && hasil.meta.page * hasil.meta.per_page < hasil.meta.total
		};
	}

	function tanggalSingkat(tanggal: string) {
		return new Date(`${tanggal}T00:00:00`).toLocaleDateString('id-ID', {
			day: '2-digit',
			month: 'short',
			year: 'numeric'
		});
	}

	function formatJumlah(nilai: number) {
		return nilai.toLocaleString('id-ID');
	}

	function namaSatker(row: AbsensiHarian) {
		return satkerMap.get(row.satker_id) ?? row.unit ?? '-';
	}

	    function statusHarian(row: AbsensiHarian): StatusKehadiran | null {
	        return row.lanjut_status ?? row.status_masuk ?? row.status_pulang;
	    }

	    function selisihHari(dari: string, sampai: string) {
	        const a = new Date(`${dari}T00:00:00Z`).getTime();
	        const b = new Date(`${sampai}T00:00:00Z`).getTime();
	        if (!Number.isFinite(a) || !Number.isFinite(b)) return 0;
	        return Math.floor((b - a) / 86_400_000) + 1;
	    }

	    function validasiRentangRekap() {
	        const hari = selisihHari(filter.rekap.dari, filter.rekap.sampai);
	        if (hari <= 0) return 'Tanggal selesai harus setelah tanggal mulai.';
	        if (hari > 31) return 'Rentang rekap maksimal 31 hari.';
	        return null;
	    }

	    function namaHariSingkat(tanggal: string) {
	        return new Date(`${tanggal}T00:00:00`).toLocaleDateString('id-ID', { weekday: 'short' });
	    }

	    function akhirPekan(tanggal: string) {
	        const hari = new Date(`${tanggal}T00:00:00`).getDay();
	        return hari === 0 || hari === 6;
	    }

	    function statusEfektif(hari: AbsensiMatriksHari): StatusKehadiran | null {
	        const status = hari.status ?? hari.status_masuk ?? hari.status_pulang;
	        if (hari.lanjut_status) return hari.lanjut_status;
	        // Apel adalah Dinas Kantor; status PH tidak boleh menutupi DK-Apel.
	        if (hari.via_apel && status === 'dinas_kantor') return 'dinas_kantor';
	        if (hari.ph_absen && (status === null || status === 'dinas_kantor')) return 'ph';
	        return status;
	    }

	    function labelStatusGabungan(
	        status: StatusKehadiran | null,
	        alihDari?: StatusKehadiran | null,
	        lanjutStatus?: StatusKehadiran | null
	    ) {
	        if (lanjutStatus === 'dinas_kantor') return 'PH → DK';
	        if (lanjutStatus === 'dinas_luar') return 'PH → DL';
	        if (alihDari === 'dinas_kantor' && status === 'dinas_luar') return 'DK → DL';
	        return status ? LABEL_STATUS_KEHADIRAN[status] : '—';
	    }

	    const LABEL_MATRIKS: Record<StatusKehadiran, string> = {
	        dinas_kantor: 'DK',
	        dinas_luar: 'DL',
	        ph: 'PH',
	        piket: 'Piket',
	        operasi: 'Ops',
	        pendidikan: 'Pend',
	        lepas_dinas: 'LD',
	        libur_nasional: 'Libur',
	        cuti: 'Cuti',
	        izin: 'Izin',
	        sakit: 'Sakit',
	        tanpa_keterangan: 'TK'
	    };

	    function labelMatriks(
	        status: StatusKehadiran | null,
	        alihDari?: StatusKehadiran | null,
	        lanjutStatus?: StatusKehadiran | null
	    ) {
	        if (lanjutStatus === 'dinas_kantor') return 'PH→DK';
	        if (lanjutStatus === 'dinas_luar') return 'PH→DL';
	        if (alihDari === 'dinas_kantor' && status === 'dinas_luar') return 'DK→DL';
	        return status ? LABEL_MATRIKS[status] : '-';
	    }

	    function kelasMatriks(status: StatusKehadiran | null) {
	        if (!status) return 'bg-slate-100 text-slate-500 ring-slate-200';
	        if (status === 'dinas_luar') return 'bg-sky-50 text-sky-700 ring-sky-200';
	        if (status === 'cuti' || status === 'izin' || status === 'sakit') {
	            return 'bg-amber-50 text-amber-700 ring-amber-200';
	        }
	        if (status === 'tanpa_keterangan') return 'bg-rose-50 text-rose-700 ring-rose-200';
	        if (status === 'libur_nasional') return 'bg-slate-100 text-slate-500 ring-slate-200';
	        return 'bg-emerald-50 text-emerald-700 ring-emerald-200';
	    }

	    function labelSesi(sesi: AbsensiMatriksSesiStrong) {
	        if (!sesi.sesi) return 'Sesi';
	        return sesi.sesi.charAt(0).toUpperCase() + sesi.sesi.slice(1);
	    }

	    function waktuSesi(sesi: AbsensiMatriksSesiStrong) {
	        if (sesi.masuk_jam || sesi.pulang_jam) {
	            return `${sesi.masuk_jam ?? '–'}–${sesi.pulang_jam ?? ''}`;
	        }
	        return `${sesi.jam_mulai}–${sesi.jam_selesai}`;
	    }

	    function menitSesi(sesi: AbsensiMatriksSesiStrong) {
	        const bagian: string[] = [];
	        if (sesi.menit_telat > 0) bagian.push(`T ${sesi.menit_telat}m`);
	        if (sesi.menit_pulang_cepat > 0) bagian.push(`PC ${sesi.menit_pulang_cepat}m`);
	        return bagian.join(' · ');
	    }

	    function waktuMatriks(hari: AbsensiMatriksHari) {
	        if (hari.masuk_jam && hari.pulang_jam) return `${hari.masuk_jam}–${hari.pulang_jam}`;
	        return hari.masuk_jam ?? hari.pulang_jam ?? '-';
	    }

	    function menitMatriks(hari: AbsensiMatriksHari) {
	        const bagian: string[] = [];
	        if (hari.menit_telat > 0) bagian.push(`T ${hari.menit_telat}m`);
	        if (hari.menit_pulang_cepat > 0) bagian.push(`PC ${hari.menit_pulang_cepat}m`);
	        return bagian.join(' · ');
	    }

	    function titikPetaHari(hari: AbsensiMatriksHari) {
	        const hasil: {
	            latitude: number;
	            longitude: number;
	            label: string;
	            jenis: 'masuk' | 'pulang';
	        }[] = [];
	        if (hari.masuk_latitude !== null && hari.masuk_longitude !== null) {
	            hasil.push({
	                latitude: hari.masuk_latitude,
	                longitude: hari.masuk_longitude,
	                label: `Check-in ${hari.masuk_jam ?? ''}`.trim(),
	                jenis: 'masuk'
	            });
	        }
	        if (hari.pulang_latitude !== null && hari.pulang_longitude !== null) {
	            hasil.push({
	                latitude: hari.pulang_latitude,
	                longitude: hari.pulang_longitude,
	                label: `Check-out ${hari.pulang_jam ?? ''}`.trim(),
	                jenis: 'pulang'
	            });
	        }
	        return hasil;
	    }

	    function judulFaceMatch(skor: number | null, lulus: boolean | null) {
	        if (lulus === true) {
	            return `Face match lulus${skor != null ? ` · skor ${skor.toFixed(2)}` : ''}`;
	        }
	        if (lulus === false) {
	            return `Face match gagal${skor != null ? ` · skor ${skor.toFixed(2)}` : ''}`;
	        }
	        return 'Face match belum tersedia';
	    }

	    function judulMatriks(
	        orang: AbsensiMatriksPersonel,
	        tanggal: string,
	        hari: AbsensiMatriksHari
	    ) {
	        const status = statusEfektif(hari);
	        const bagian = [orang.nama, tanggalSingkat(tanggal)];
	        if (hari.tidak_absen) bagian.push('Tidak absen');
	        if (hari.lepas_dinas) bagian.push('lepas dinas');
	        if (status) bagian.push(labelStatusGabungan(status, hari.alih_dari, hari.lanjut_status));
	        if (hari.tugas_luar) bagian.push('tugas luar (check-out di luar kantor)');
	        if (hari.via_apel) {
	            bagian.push(
	                hari.titik_apel_nama ? `via apel: ${hari.titik_apel_nama}` : 'via apel'
	            );
	        }
	        if (hari.jadwal_strong && status !== 'ph') bagian.push('ada jadwal strong point');
	        if (hari.tc) bagian.push('check-in tanpa check-out');
	        if (hari.liveness_passed === true) bagian.push('liveness lulus (kedip + tengok)');
	        if (hari.liveness_passed === false) bagian.push('liveness gagal');
	        if (hari.face_match_lulus === true) {
	            bagian.push(
	                `face match lulus${hari.face_match_skor != null ? ` (${hari.face_match_skor.toFixed(2)})` : ''}`
	            );
	        } else if (hari.face_match_lulus === false) {
	            bagian.push(
	                `face match gagal${hari.face_match_skor != null ? ` (${hari.face_match_skor.toFixed(2)})` : ''}`
	            );
	        }
	        if (hari.masuk_jam === null && hari.pulang_jam) bagian.push('check-out tanpa check-in');
	        if (hari.sesi_strong.length > 0) {
	            for (const sesi of hari.sesi_strong) {
	                let teks = `${labelSesi(sesi)} ${sesi.jam_mulai}–${sesi.jam_selesai}`;
	                if (sesi.masuk_jam || sesi.pulang_jam) {
	                    teks += ` (${sesi.masuk_jam ?? '–'}–${sesi.pulang_jam ?? ''})`;
	                }
	                if (sesi.tc) teks += ' TC';
	                if (sesi.tidak_absen) teks += ' TA';
	                bagian.push(teks);
	            }
	        } else if (!hari.tidak_absen && !hari.lepas_dinas) {
	            bagian.push(waktuMatriks(hari));
	        }
	        if (hari.menit_telat > 0) bagian.push(`telat ${hari.menit_telat} menit`);
	        if (hari.menit_pulang_cepat > 0) bagian.push(`pulang cepat ${hari.menit_pulang_cepat} menit`);
	        return bagian.join(' · ');
	    }

	    const STATUS_HARIAN: {
	        status: StatusKehadiran;
	        label: string;
	        keterangan: string;
	        tone: KategoriHarian['tone'];
	    }[] = [
	        {
	            status: 'dinas_kantor',
	            label: 'Dinas Kantor',
	            keterangan: 'Absensi kantor',
	            tone: 'green'
	        },
	        {
	            status: 'dinas_luar',
	            label: 'Dinas Luar',
	            keterangan: 'Tugas di luar kantor',
	            tone: 'blue'
	        },
	        {
	            status: 'piket',
	            label: 'Piket/Shift',
	            keterangan: 'Piket atau shift',
	            tone: 'green'
	        },
	        {
	            status: 'pendidikan',
	            label: 'Pendidikan',
	            keterangan: 'Personel sedang mengikuti pendidikan',
	            tone: 'blue'
	        },
	        {
	            status: 'operasi',
	            label: 'Operasi/Pam',
	            keterangan: 'Operasi atau pengamanan',
	            tone: 'green'
	        },
	        { status: 'cuti', label: 'Cuti', keterangan: 'Cuti disetujui', tone: 'amber' },
	        { status: 'izin', label: 'Izin', keterangan: 'Izin tidak masuk', tone: 'amber' },
	        { status: 'sakit', label: 'Sakit', keterangan: 'Sakit', tone: 'amber' }
	    ];

	    const kategoriHarianList = $derived.by(() => {
	        const data = matriksHarian?.data ?? [];
	        const tanggal = filter.harian.tanggal;
	        const tidakAbsen: AbsensiMatriksPersonel[] = [];
	        const lepasDinas: AbsensiMatriksPersonel[] = [];
	        const jadwalPh: AbsensiMatriksPersonel[] = [];
	        const sudahPh: AbsensiMatriksPersonel[] = [];
	        const perStatus = new Map<StatusKehadiran, AbsensiMatriksPersonel[]>();

	        for (const orang of data) {
	            const hari = orang.hari[tanggal];
	            if (!hari) continue;
	            if (hari.tidak_absen) tidakAbsen.push(orang);
	            if (hari.lepas_dinas) lepasDinas.push(orang);
	            if (hari.jadwal_strong) jadwalPh.push(orang);
	            if (hari.ph_absen) sudahPh.push(orang);
	            const status = statusEfektif(hari);
	            if (status) {
	                const daftar = perStatus.get(status) ?? [];
	                daftar.push(orang);
	                perStatus.set(status, daftar);
	            }
	        }

	        const urut = (daftar: AbsensiMatriksPersonel[]) => urutPangkat(daftar);

	        const sudahPhSet = new Set(sudahPh.map((orang) => orang.personel_id));
	        const jadwalBelumPh = jadwalPh.filter((orang) => !sudahPhSet.has(orang.personel_id));

	        const kartu: KategoriHarian[] = [
	            {
	                id: 'tidak_absen',
	                label: 'Tidak Absen',
	                keterangan: 'Hari kerja tanpa catatan absensi',
	                tone: 'red',
	                orang: urut(tidakAbsen)
	            },
	            {
	                id: 'lepas_dinas',
	                label: 'Lepas Dinas',
	                keterangan: 'Selesai piket lintas hari',
	                tone: 'green',
	                orang: urut(lepasDinas)
	            },
	            {
	                id: 'jadwal_ph',
	                label: 'Jadwal PH',
	                keterangan: 'Punya jadwal strong point',
	                tone: 'blue',
	                orang: urut(jadwalPh),
	                phSudah: jadwalPh.length - jadwalBelumPh.length,
	                phBelum: jadwalBelumPh.length
	            },
	            ...STATUS_HARIAN.map((item) => ({
	                id: item.status,
	                label: item.label,
	                keterangan: item.keterangan,
	                tone: item.tone,
	                orang: urut(perStatus.get(item.status) ?? [])
	            }))
	        ];
	        return kartu;
	    });

	    type KategoriRekap = {
	        id: string;
	        label: string;
	        keterangan: string;
	        tone: KategoriHarian['tone'];
	        ambil: (row: RekapAbsensi) => number;
	    };

	    const KATEGORI_REKAP: KategoriRekap[] = [
	        {
	            id: 'hadir',
	            label: 'Hadir',
	            keterangan: 'Total hari hadir personel',
	            tone: 'green',
	            ambil: (row) => row.hadir
	        },
	        {
	            id: 'telat',
	            label: 'Telat',
	            keterangan: 'Kejadian terlambat',
	            tone: 'amber',
	            ambil: (row) => row.telat
	        },
	        {
	            id: 'dinas_luar',
	            label: 'Dinas Luar',
	            keterangan: 'Hari dinas luar',
	            tone: 'blue',
	            ambil: (row) => row.dinas_luar
	        },
	        {
	            id: 'piket',
	            label: 'Piket/Shift',
	            keterangan: 'Hari piket atau shift',
	            tone: 'green',
	            ambil: (row) => row.piket
	        },
	        {
	            id: 'cuti',
	            label: 'Cuti',
	            keterangan: 'Hari cuti disetujui',
	            tone: 'amber',
	            ambil: (row) => row.cuti
	        },
	        {
	            id: 'izin',
	            label: 'Izin',
	            keterangan: 'Hari izin tidak masuk',
	            tone: 'amber',
	            ambil: (row) => row.izin
	        },
	        {
	            id: 'sakit',
	            label: 'Sakit',
	            keterangan: 'Hari sakit',
	            tone: 'amber',
	            ambil: (row) => row.sakit
	        },
	        {
	            id: 'libur_nasional',
	            label: 'Libur Nasional',
	            keterangan: 'Hari libur nasional',
	            tone: 'slate',
	            ambil: (row) => row.libur_nasional
	        },
	        {
	            id: 'tanpa_keterangan',
	            label: 'Tanpa Keterangan',
	            keterangan: 'Hari tanpa keterangan',
	            tone: 'red',
	            ambil: (row) => row.tanpa_keterangan
	        },
	        {
	            id: 'menunggu_verifikasi',
	            label: 'Menunggu Verifikasi',
	            keterangan: 'Absensi menunggu verifikasi',
	            tone: 'blue',
	            ambil: (row) => row.menunggu_verifikasi
	        },
	        {
	            id: 'face_match_gagal',
	            label: 'Face Match Gagal',
	            keterangan: 'Hari dengan wajah tidak cocok',
	            tone: 'red',
	            ambil: (row) => row.face_match_gagal
	        }
	    ];

	    let kategoriRekapId = $state<string | null>(null);

	    // Matriks memfilter satu personel di server; rekap ringkas tetap memuat semua
	    // sehingga kartu disaring di klien agar angkanya ikut filter.
	const rekapRingkas = $derived(
		modeRekap === 'matriks' && filter.rekap.personel_id
			? rekapTampil.filter((row) => row.personel_id === filter.rekap.personel_id)
			: rekapTampil
	);
	    const ringkasanRekap = $derived.by(() =>
	        KATEGORI_REKAP.map((item) => ({
	            ...item,
	            nilai: rekapRingkas.reduce((jumlah, row) => jumlah + item.ambil(row), 0)
	        }))
	    );
	    const totalMenitTelat = $derived(
	        rekapRingkas.reduce((jumlah, row) => jumlah + row.menit_telat, 0)
	    );
	    const kategoriRekap = $derived(
	        kategoriRekapId
	            ? (KATEGORI_REKAP.find((item) => item.id === kategoriRekapId) ?? null)
	            : null
	    );
	    const orangKategoriRekap = $derived.by(() => {
	        if (!kategoriRekap) return [];
	        return rekapRingkas
	            .filter((row) => kategoriRekap.ambil(row) > 0)
	            .sort(
	                (a, b) =>
	                    kategoriRekap.ambil(b) - kategoriRekap.ambil(a) ||
	                    bandingPangkat(a, b)
	            );
	    });

	    function bukaKategoriRekap(id: string) {
	        kategoriRekapId = id;
	    }

	    function tutupKategoriRekap() {
	        kategoriRekapId = null;
	    }

	    function kelasBarKategori(tone: KategoriHarian['tone']) {
	        if (tone === 'red') return 'bg-rose-500';
	        if (tone === 'amber') return 'bg-amber-500';
	        if (tone === 'blue') return 'bg-sky-500';
	        if (tone === 'green') return 'bg-emerald-500';
	        if (tone === 'gold') return 'bg-gold-500';
	        return 'bg-slate-400';
	    }

	    function bukaKategoriHarian(kategori: KategoriHarian) {
	        kategoriHarian = kategori;
	    }

	    function tutupKategoriHarian() {
	        kategoriHarian = null;
	    }

	    function bukaDetailHarian(orang: AbsensiMatriksPersonel) {
	        const hari = orang.hari[filter.harian.tanggal];
	        if (!hari) return;
	        tutupKategoriHarian();
	        void bukaDetailMatriks(orang, filter.harian.tanggal, hari);
	    }

	    function ubahModeRekap(mode: 'matriks' | 'ringkasan') {
	        if (mode === modeRekap) return;
	        modeRekap = mode;
	        halamanRekap = 1;
	        halamanMatriks = 1;
	        void muatRekap();
	    }

	    function terapkanFilterRekap() {
	        halamanRekap = 1;
	        halamanMatriks = 1;
	        void muatRekap();
	    }

	    function gantiHalamanMatriks(halaman: number) {
	        halamanMatriks = halaman;
	        void muatRekap();
	    }

	    async function bukaDetailMatriks(
	        orang: AbsensiMatriksPersonel,
	        tanggal: string,
	        hari: AbsensiMatriksHari
	    ) {
	        tutupDetailMatriks();
	        const token = ++tokenMatriks;
	        pilihMatriks = { personel: orang, tanggal, hari };

	        const lat = hari.masuk_latitude ?? hari.pulang_latitude;
	        const lng = hari.masuk_longitude ?? hari.pulang_longitude;
	        if (lat !== null && lng !== null) {
	            memuatAlamat = true;
	            const hasil = await alamatDariKoordinat(lat, lng);
	            if (token === tokenMatriks) {
	                alamatMatriks = hasil;
	                memuatAlamat = false;
	            }
	        }

	        if (hari.foto_masuk_url) {
	            try {
	                const url = await apiBlobUrl(hari.foto_masuk_url);
	                if (token === tokenMatriks) fotoMasukMatriks = url;
	                else URL.revokeObjectURL(url);
	            } catch {
	                // abaikan foto yang gagal dimuat
	            }
	        }
	        if (hari.foto_pulang_url) {
	            try {
	                const url = await apiBlobUrl(hari.foto_pulang_url);
	                if (token === tokenMatriks) fotoPulangMatriks = url;
	                else URL.revokeObjectURL(url);
	            } catch {
	                // abaikan foto yang gagal dimuat
	            }
	        }
	    }

	    function tutupDetailMatriks() {
	        tokenMatriks += 1;
	        if (fotoMasukMatriks) URL.revokeObjectURL(fotoMasukMatriks);
	        if (fotoPulangMatriks) URL.revokeObjectURL(fotoPulangMatriks);
	        fotoMasukMatriks = null;
	        fotoPulangMatriks = null;
	        alamatMatriks = null;
	        memuatAlamat = false;
	        pilihMatriks = null;
	    }

	function telatHarian(row: AbsensiHarian) {
		return row.menit_telat > 0 ? `${row.menit_telat} mnt` : '-';
	}

	function waktuLengkap(nilai: string) {
		return new Date(nilai).toLocaleString('id-ID', {
			day: '2-digit',
			month: 'short',
			year: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	    function nadaStatus(status: StatusKehadiran) {
	        if (
	            status === 'dinas_kantor' ||
	            status === 'dinas_luar' ||
	            status === 'piket' ||
	            status === 'operasi' ||
	            status === 'ph'
	        ) {
	            return 'green';
	        }
	        if (status === 'tanpa_keterangan') return 'red';
	        if (status === 'cuti' || status === 'izin' || status === 'sakit') return 'amber';
	        return 'blue';
	    }

	function rentangTeks(dari: string, sampai: string) {
		return `${tanggalSingkat(dari)} – ${tanggalSingkat(sampai)}`;
	}

	    async function muatRekap() {
	        const masalah = validasiRentangRekap();
	        if (masalah) {
	            error = masalah;
	            return;
	        }

	        const token = ++tokenRekap;
	        memuat = true;
	        error = null;
	        try {
	            const paramsRekap = new URLSearchParams({
	                dari: filter.rekap.dari,
	                sampai: filter.rekap.sampai
	            });
	            if (satkerRekap) paramsRekap.set('satker_id', satkerRekap);

	            if (modeRekap === 'matriks') {
	                const paramsMatriks = new URLSearchParams(paramsRekap);
	                paramsMatriks.set('page', String(halamanMatriks));
	                paramsMatriks.set('per_page', String(perPageMatriks));
	                if (filter.rekap.personel_id) {
	                    paramsMatriks.set('personel_id', filter.rekap.personel_id);
	                }
	                if (filter.rekap.pangkat) {
	                    paramsMatriks.set('pangkat', filter.rekap.pangkat);
	                }
	                const [hasilMatriks, hasilRekap] = await Promise.all([
	                    api<AbsensiMatriksResponse>(`/absensi/matriks?${paramsMatriks}`),
	                    api<{ rentang: { dari: string; sampai: string }; data: RekapAbsensi[] }>(
	                        `/absensi/rekap?${paramsRekap}`
	                    )
	                ]);
	                if (token !== tokenRekap) return;
	                matriks = hasilMatriks;
	                totalMatriks = hasilMatriks.meta?.total ?? hasilMatriks.data.length;
	                halamanMatriks = hasilMatriks.meta?.page ?? halamanMatriks;
	                rekap = hasilRekap.data;
	                rekapRentang = rentangTeks(hasilMatriks.rentang.dari, hasilMatriks.rentang.sampai);
	            } else {
	                const hasil = await api<{
	                    rentang: { dari: string; sampai: string };
	                    data: RekapAbsensi[];
	                }>(`/absensi/rekap?${paramsRekap}`);
	                if (token !== tokenRekap) return;
	                rekap = hasil.data;
	                rekapRentang = rentangTeks(hasil.rentang.dari, hasil.rentang.sampai);
	                halamanRekap = 1;
	            }
	        } catch (err) {
	            if (token !== tokenRekap) return;
	            error =
	                err instanceof ApiError
	                    ? err.message
	                    : `Gagal memuat ${modeRekap === 'matriks' ? 'matriks kehadiran' : 'rekap kehadiran'}`;
	        } finally {
	            if (token === tokenRekap) memuat = false;
	        }
	    }

	    async function muatRekapHarian() {
	        tutupKategoriHarian();
	        if (!filter.harian.tanggal) {
	            error = 'Pilih tanggal rekap harian.';
	            return;
	        }
	        memuat = true;
	        error = null;
	        try {
	            const params = new URLSearchParams({
	                dari: filter.harian.tanggal,
	                sampai: filter.harian.tanggal
	            });
	            if (satkerHarian) params.set('satker_id', satkerHarian);
	            const paramsTitik = new URLSearchParams();
	            if (satkerHarian) paramsTitik.set('satker_id', satkerHarian);
	            const queryTitik = paramsTitik.toString();
	            const akhiranTitik = queryTitik ? `?${queryTitik}` : '';
	            const [hasilMatriks, titik, strong] = await Promise.all([
	                api<AbsensiMatriksResponse>(`/absensi/matriks?${params}`),
	                api<TitikDinas[]>(`/titik-dinas${akhiranTitik}`),
	                api<StrongPoint[]>(`/ph/strong-point${akhiranTitik}`)
	            ]);
	            matriksHarian = hasilMatriks;
	            titikDinasHarian = titik.filter((item) => item.is_active);
	            strongPointHarian = strong.filter((item) => item.is_active);
	        } catch (err) {
	            error =
	                err instanceof ApiError ? err.message : 'Gagal memuat rekap harian';
	        } finally {
	            memuat = false;
	        }
	    }

	async function muatVerifikasi(page = 1) {
		memuat = true;
		error = null;
		try {
			const params = new URLSearchParams();
			params.set('perlu_verifikasi', 'true');
			params.set('page', String(page));
			params.set('per_page', String(perPage));

			params.set('dari', filter.verifikasi.dari);
			params.set('sampai', filter.verifikasi.sampai);
			if (satkerVerifikasi) params.set('satker_id', satkerVerifikasi);
			if (filter.verifikasi.personel_id) params.set('personel_id', filter.verifikasi.personel_id);

			const hasil = await api<ListResponse<AbsensiHarian>>(`/absensi/harian?${params}`);
			daftarVerifikasi = hasil;
			halamanVerifikasi = hasil.meta.page;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat daftar verifikasi';
		} finally {
			memuat = false;
		}
	}

	async function pilihDetail(opsi: OpsiPersonel | null) {
		const token = ++tokenDetailPersonel;
		detailPersonelPilihan = opsi?.value ? opsi : null;
		detailPersonel = null;
		if (!opsi?.value) return;
		try {
			const hasil = await api<Personel>(`/personel/${opsi.value}`);
			if (token !== tokenDetailPersonel) return;
			detailPersonel = hasil;
		} catch {
			// Header memakai label dari opsi terpilih bila detail gagal dimuat.
		}
	}

	function kosongkanPersonel(id: TabId) {
		if (id === 'harian') return;
		filter[id].personel_id = '';
		if (id === 'rekap') rekapPersonelPilihan = null;
		else if (id === 'verifikasi') verifPersonelPilihan = null;
		else {
			detailPersonelPilihan = null;
			detailPersonel = null;
			tokenDetailPersonel += 1;
		}
	}

	async function muatDetail(page = 1) {
		if (!filter.detail.personel_id) {
			detail = null;
			return;
		}

		memuat = true;
		error = null;
		try {
			const params = new URLSearchParams();
			params.set('personel_id', filter.detail.personel_id);
			params.set('page', String(page));
			params.set('per_page', String(perPage));

			params.set('dari', filter.detail.dari);
			params.set('sampai', filter.detail.sampai);
			if (satkerDetail) params.set('satker_id', satkerDetail);

			const hasil = await api<ListResponse<AbsensiHarian>>(`/absensi/harian?${params}`);
			detail = hasil;
			halamanDetail = hasil.meta.page;
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat detail absensi';
		} finally {
			memuat = false;
		}
	}

	function muatTab(id: TabId, page = 1) {
		if (id === 'verifikasi' && verifikasiDibatasi) return muatRekap();
		if (id === 'rekap') return muatRekap();
		if (id === 'harian') return muatRekapHarian();
		if (id === 'verifikasi') return muatVerifikasi(page);
		return muatDetail(page);
	}

	function pilihTab(nilai: TabId) {
		const id: TabId = nilai === 'verifikasi' && verifikasiDibatasi ? 'rekap' : nilai;
		tab = id;
		error = null;
		if (page.url.searchParams.get('tab') !== id) {
			goto(`/absensi/rekap?tab=${id}`, { replace: true, reset: false });
		}
		muatTab(id);
	}

	let tabUrlTerakhir = '';

	// Sidebar dapat berpindah submenu pada route yang sama; ikuti nilai `?tab=`.
	$effect(() => {
		const nilai = page.url.searchParams.get('tab') ?? 'rekap';
		if (nilai === tabUrlTerakhir) return;
		tabUrlTerakhir = nilai;
		if (nilai === 'verifikasi' && verifikasiDibatasi) {
			goto('/absensi/rekap?tab=rekap', { replace: true, reset: false });
			return;
		}
		if (nilai === 'rekap' || nilai === 'harian' || nilai === 'verifikasi' || nilai === 'detail') {
			if (nilai !== tab) {
				tab = nilai;
				if (siapMuat) muatTab(nilai);
			}
		}
	});

	function ubahSatker(id: TabId) {
		if (id === 'harian') return muatRekapHarian();
		kosongkanPersonel(id);
		if (id === 'rekap') {
			filter.rekap.pangkat = '';
			halamanMatriks = 1;
			halamanRekap = 1;
		}
		muatTab(id);
	}

	function ubahWilayah(id: TabId) {
		if (id === 'harian') {
			filter.harian.satker_id = '';
			void muatRekapHarian();
			return;
		}
		filter[id].satker_id = '';
		kosongkanPersonel(id);
		if (id === 'rekap') {
			filter.rekap.pangkat = '';
			halamanMatriks = 1;
			halamanRekap = 1;
		}
		muatTab(id);
	}

	async function eksporPdf(tampilan: 'ringkasan' | 'matriks' = modeRekap) {
		if (tab === 'harian') return;
		const aktif = filter[tab];
		if (tab === 'rekap' && tampilan === 'matriks') {
			const masalah = validasiRentangRekap();
			if (masalah) {
				error = masalah;
				return;
			}
		}
		if (tab === 'detail' && !aktif.personel_id) {
			error = 'Pilih personel terlebih dahulu sebelum mengekspor detail absensi.';
			return;
		}

		mengekspor = true;
		error = null;
		try {
			const params = new URLSearchParams({
				dari: aktif.dari,
				sampai: aktif.sampai
			});
			const efektif = satkerEfektif(aktif.satker_id, aktif.polres_id, aktif.polda_id);
			if (efektif) params.set('satker_id', efektif);
			if (tab !== 'rekap' && aktif.personel_id) params.set('personel_id', aktif.personel_id);
			if (tab === 'rekap' && tampilan === 'matriks' && aktif.personel_id) {
				params.set('personel_id', aktif.personel_id);
			}

			const jalur =
				tab === 'rekap'
					? tampilan === 'matriks'
						? '/absensi/matriks/ekspor'
						: '/absensi/rekap/ekspor'
					: tab === 'verifikasi'
						? '/absensi/verifikasi/ekspor'
						: '/absensi/detail/ekspor';

			const blob = await apiBlob(`${jalur}?${params}`);
			const url = URL.createObjectURL(blob);
			const tautan = document.createElement('a');
			tautan.href = url;
			const label = tab === 'rekap' && tampilan === 'matriks' ? 'matriks-harian' : `${tab}-absensi`;
			tautan.download = `${label}-${new Date().toISOString().slice(0, 10)}.pdf`;
			tautan.click();
			URL.revokeObjectURL(url);
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal membuat PDF';
		} finally {
			mengekspor = false;
		}
	}

	async function bukaVerifikasi(row: AbsensiHarian) {
		pilihVerifikasi = row;
		catatan = '';
		if (fotoVerifikasi) URL.revokeObjectURL(fotoVerifikasi);
		fotoVerifikasi = null;

		if (row.foto_url) {
			try {
				fotoVerifikasi = await apiBlobUrl(row.foto_url);
			} catch {
				fotoVerifikasi = null;
			}
		}
	}

	function tutupVerifikasi() {
		pilihVerifikasi = null;
		catatan = '';
		if (fotoVerifikasi) URL.revokeObjectURL(fotoVerifikasi);
		fotoVerifikasi = null;
	}

	function tutupGaleri() {
		galeri?.item.forEach((item) => URL.revokeObjectURL(item.url));
		galeri = null;
	}

	async function bukaGaleri(row: RekapAbsensi) {
		tutupGaleri();
		galeri = { nama: row.nama, memuat: true, item: [] };
		try {
			const params = new URLSearchParams({
				personel_id: row.personel_id,
				dari: filter.rekap.dari,
				sampai: filter.rekap.sampai
			});
			if (satkerRekap) params.set('satker_id', satkerRekap);

			const hasil = await api<{ data: FotoAbsensi[] }>(`/absensi/foto?${params}`);
			const item = await Promise.all(
				hasil.data.map(async (foto) => ({
					url: await apiBlobUrl(foto.foto_url),
					caption: `${tanggalSingkat(foto.tanggal)} · ${foto.jenis === 'masuk' ? 'Masuk' : 'Pulang'} ${foto.jam} · ${LABEL_STATUS_KEHADIRAN[foto.status_kehadiran]}`
				}))
			);
			if (galeri) galeri = { ...galeri, memuat: false, item };
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat dokumentasi absensi';
			if (galeri) galeri = { ...galeri, memuat: false };
		}
	}

	async function bukaFotoDetail(url: string, caption: string) {
		if (fotoDetail) URL.revokeObjectURL(fotoDetail.url);
		fotoDetail = null;
		try {
			fotoDetail = { url: await apiBlobUrl(url), caption };
		} catch (err) {
			error = err instanceof ApiError ? err.message : 'Gagal memuat foto';
		}
	}

	function tutupFotoDetail() {
		if (fotoDetail) URL.revokeObjectURL(fotoDetail.url);
		fotoDetail = null;
	}

	async function verifikasi() {
		if (!pilihVerifikasi) return;
		const ids = pilihVerifikasi.perlu_verifikasi_ids;
		let pesan: string | null = null;

		try {
			for (const id of ids) {
				await api(`/absensi/${id}/verifikasi`, {
					method: 'POST',
					body: { catatan: catatan || null }
				});
			}
		} catch (err) {
			pesan = err instanceof ApiError ? err.message : 'Gagal memverifikasi absensi';
		} finally {
			tutupVerifikasi();
			const sisa = Math.max(0, (daftarVerifikasi?.meta.total ?? 1) - 1);
			const halamanBaru = Math.min(halamanVerifikasi, Math.max(1, Math.ceil(sisa / perPage)));
			await muatVerifikasi(halamanBaru);
			if (pesan) error = pesan;
		}
	}

	onMount(async () => {
		satkerList = await api<Satker[]>('/satker');

		const tabAwal = page.url.searchParams.get('tab');
		if (tabAwal === 'harian') tab = 'harian';
		else if (tabAwal === 'detail') tab = 'detail';
		else if (tabAwal === 'verifikasi') tab = verifikasiDibatasi ? 'rekap' : 'verifikasi';

		siapMuat = true;
		await muatTab(tab);
	});
</script>

<svelte:head><title>Rekap Absensi — Absensi & Strong Point</title></svelte:head>

{#snippet kartuRingkasanRekap()}
	{#if rekap.length > 0}
		<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
			{#each ringkasanRekap as kategori (kategori.id)}
				<button
					type="button"
					class="card flex flex-col items-start gap-1 p-4 text-left transition hover:-translate-y-0.5 hover:shadow-md focus:outline-none focus:ring-2 focus:ring-navy-400"
					onclick={() => bukaKategoriRekap(kategori.id)}
				>
					<span class="h-1 w-10 rounded-full {kelasBarKategori(kategori.tone)}"></span>
					<span class="mt-2 text-2xl font-semibold text-slate-800"
						>{formatJumlah(kategori.nilai)}</span
					>
					<span class="text-sm font-medium text-slate-700">{kategori.label}</span>
					<span class="text-[11px] text-slate-500">{kategori.keterangan}</span>
					{#if kategori.id === 'telat' && totalMenitTelat > 0}
						<span class="mt-1 text-[10px] font-medium text-amber-700">
							{formatJumlah(totalMenitTelat)} menit total
						</span>
					{/if}
				</button>
			{/each}
		</div>
	{/if}
{/snippet}

<div class="space-y-4">
	<div class="card space-y-3 p-4">
		<div class="flex flex-wrap items-start justify-between gap-3">
			<div>
				<h2 class="text-sm font-semibold text-slate-800">Rekap Absensi</h2>
				<p class="text-xs text-slate-500">{tabAktif.keterangan}</p>
			</div>
			{#if tab === 'rekap'}
				<div class="flex flex-wrap gap-2">
					<button
						class="btn btn-ghost border border-slate-300"
						disabled={mengekspor}
						onclick={() => eksporPdf('ringkasan')}
					>
						<Icon name="download" size={16} />
						{mengekspor ? 'Menyiapkan…' : 'PDF Ringkasan'}
					</button>
					<button
						class="btn btn-ghost border border-slate-300"
						disabled={mengekspor}
						onclick={() => eksporPdf('matriks')}
					>
						<Icon name="download" size={16} />
						{mengekspor ? 'Menyiapkan…' : 'PDF Matriks Harian'}
					</button>
				</div>
			{:else if tab !== 'harian'}
				<button
					class="btn btn-ghost border border-slate-300"
					disabled={mengekspor}
					onclick={() => eksporPdf()}
				>
					<Icon name="download" size={16} />
					{mengekspor ? 'Menyiapkan PDF…' : 'Export PDF'}
				</button>
			{/if}
		</div>

		<div class="flex flex-wrap gap-1 border-b border-slate-200 pb-2">
			{#each tabTampil as item (item.id)}
				<button
					class="rounded-lg px-3 py-1.5 text-sm font-medium transition {tab === item.id
						? 'bg-navy-800 text-white'
						: 'text-slate-600 hover:bg-slate-100'}"
					onclick={() => pilihTab(item.id)}
				>
					{item.label}
				</button>
			{/each}
		</div>

		{#if tab === 'rekap'}
			<div class="space-y-3">
				<div class="flex flex-wrap items-center gap-2">
					<span class="text-xs font-medium text-slate-600">Tampilan</span>
					<div class="flex overflow-hidden rounded-lg border border-slate-200">
						<button
							type="button"
							class="px-3 py-1.5 text-xs font-medium transition"
							class:bg-navy-800={modeRekap === 'matriks'}
							class:text-white={modeRekap === 'matriks'}
							class:text-slate-600={modeRekap !== 'matriks'}
							aria-pressed={modeRekap === 'matriks'}
							onclick={() => ubahModeRekap('matriks')}
						>
							Matriks Harian
						</button>
						<button
							type="button"
							class="border-l border-slate-200 px-3 py-1.5 text-xs font-medium transition"
							class:bg-navy-800={modeRekap === 'ringkasan'}
							class:text-white={modeRekap === 'ringkasan'}
							class:text-slate-600={modeRekap !== 'ringkasan'}
							aria-pressed={modeRekap === 'ringkasan'}
							onclick={() => ubahModeRekap('ringkasan')}
						>
							Ringkasan
						</button>
					</div>
				</div>
				<div class="flex flex-wrap items-end gap-3">
					<div>
						<label class="label" for="rekap-dari">Dari Tanggal</label>
						<input
							id="rekap-dari"
							type="date"
							class="input"
							bind:value={filter.rekap.dari}
							onchange={terapkanFilterRekap}
						/>
					</div>
					<div>
						<label class="label" for="rekap-sampai">Sampai Tanggal</label>
						<input
							id="rekap-sampai"
							type="date"
							class="input"
							bind:value={filter.rekap.sampai}
							onchange={terapkanFilterRekap}
						/>
					</div>
					<FilterWilayah
						satkerList={satkerList}
						bind:poldaId={filter.rekap.polda_id}
						bind:polresId={filter.rekap.polres_id}
						idPrefix="rekap"
						onchange={() => ubahWilayah('rekap')}
					/>
					<div class="min-w-64">
						<label class="label" for="rekap-satker">Satker</label>
						<Combobox
							id="rekap-satker"
							bind:value={filter.rekap.satker_id}
							options={opsiSatkerRekap}
							placeholder={labelSatkerRekap}
							labelKosong={labelSatkerRekap}
							onchange={() => ubahSatker('rekap')}
						/>
					</div>
					<div class="min-w-48">
						<label class="label" for="rekap-pangkat">Pangkat</label>
						<Combobox
							id="rekap-pangkat"
							bind:value={filter.rekap.pangkat}
							options={opsiPangkatRekap}
							placeholder="Semua Pangkat"
							labelKosong="Semua Pangkat"
							onchange={() => {
								filter.rekap.personel_id = '';
								rekapPersonelPilihan = null;
								terapkanFilterRekap();
							}}
						/>
					</div>
					{#if modeRekap === 'matriks'}
						<div class="min-w-72">
							<label class="label" for="rekap-personel">Personel</label>
							<Combobox
								id="rekap-personel"
								bind:value={filter.rekap.personel_id}
								pilihan={rekapPersonelPilihan}
								onquery={(q, halaman) => cariPersonel(satkerRekap, q, halaman)}
								onpilih={(opsi) => (rekapPersonelPilihan = opsi.value ? opsi : null)}
								petunjuk="Ketik nama atau NRP untuk mencari personel lain."
								placeholder="Semua Personel"
								labelKosong="Semua Personel"
								onchange={terapkanFilterRekap}
							/>
						</div>
					{/if}
					<p class="pb-2 text-[11px] text-slate-500">Maksimal rentang 31 hari.</p>
				</div>
			</div>
		{:else if tab === 'harian'}
			<div class="flex flex-wrap items-end gap-3">
				<div>
					<label class="label" for="harian-tanggal">Tanggal</label>
					<input
						id="harian-tanggal"
						type="date"
						class="input"
						bind:value={filter.harian.tanggal}
						onchange={() => muatRekapHarian()}
					/>
				</div>
			<FilterWilayah
					satkerList={satkerList}
					bind:poldaId={filter.harian.polda_id}
					bind:polresId={filter.harian.polres_id}
					idPrefix="harian"
					onchange={() => ubahWilayah('harian')}
				/>
				<div class="min-w-64">
					<label class="label" for="harian-satker">Satker</label>
					<Combobox
						id="harian-satker"
						bind:value={filter.harian.satker_id}
						options={opsiSatkerHarian}
						placeholder={labelSatkerHarian}
						labelKosong={labelSatkerHarian}
						onchange={() => muatRekapHarian()}
					/>
				</div>
				<button
					type="button"
					class="btn btn-ghost border border-slate-300"
					onclick={() => {
						filter.harian.tanggal = tanggalHariIni();
						muatRekapHarian();
					}}
				>
					Hari Ini
				</button>
				<p class="pb-2 text-[11px] text-slate-500">Default tanggal hari ini.</p>
			</div>
		{:else if tab === 'verifikasi'}
			<div class="flex flex-wrap items-end gap-3">
				<div>
					<label class="label" for="verif-dari">Dari Tanggal</label>
					<input
						id="verif-dari"
						type="date"
						class="input"
						bind:value={filter.verifikasi.dari}
						onchange={() => muatVerifikasi()}
					/>
				</div>
				<div>
					<label class="label" for="verif-sampai">Sampai Tanggal</label>
					<input
						id="verif-sampai"
						type="date"
						class="input"
						bind:value={filter.verifikasi.sampai}
						onchange={() => muatVerifikasi()}
					/>
				</div>
				<FilterWilayah
					satkerList={satkerList}
					bind:poldaId={filter.verifikasi.polda_id}
					bind:polresId={filter.verifikasi.polres_id}
					idPrefix="verif"
					onchange={() => ubahWilayah('verifikasi')}
				/>
				<div class="min-w-64">
					<label class="label" for="verif-satker">Satker</label>
					<Combobox
						id="verif-satker"
						bind:value={filter.verifikasi.satker_id}
						options={opsiSatkerVerifikasi}
						placeholder={labelSatkerVerifikasi}
						labelKosong={labelSatkerVerifikasi}
						onchange={() => ubahSatker('verifikasi')}
					/>
				</div>
				<div class="min-w-72">
					<label class="label" for="verif-personel">Personel</label>
					<Combobox
						id="verif-personel"
						bind:value={filter.verifikasi.personel_id}
						pilihan={verifPersonelPilihan}
						onquery={(q, halaman) => cariPersonel(satkerVerifikasi, q, halaman)}
						onpilih={(opsi) => (verifPersonelPilihan = opsi.value ? opsi : null)}
						petunjuk="Ketik nama atau NRP untuk mencari personel lain."
						placeholder="Semua Personel"
						labelKosong="Semua Personel"
						onchange={() => muatVerifikasi()}
					/>
				</div>
			</div>
		{:else}
			<div class="flex flex-wrap items-end gap-3">
				<div>
					<label class="label" for="detail-dari">Dari Tanggal</label>
					<input
						id="detail-dari"
						type="date"
						class="input"
						bind:value={filter.detail.dari}
						onchange={() => muatDetail()}
					/>
				</div>
				<div>
					<label class="label" for="detail-sampai">Sampai Tanggal</label>
					<input
						id="detail-sampai"
						type="date"
						class="input"
						bind:value={filter.detail.sampai}
						onchange={() => muatDetail()}
					/>
				</div>
				<FilterWilayah
					satkerList={satkerList}
					bind:poldaId={filter.detail.polda_id}
					bind:polresId={filter.detail.polres_id}
					idPrefix="detail"
					onchange={() => ubahWilayah('detail')}
				/>
				<div class="min-w-64">
					<label class="label" for="detail-satker">Satker</label>
					<Combobox
						id="detail-satker"
						bind:value={filter.detail.satker_id}
						options={opsiSatkerDetail}
						placeholder={labelSatkerDetail}
						labelKosong={labelSatkerDetail}
						onchange={() => ubahSatker('detail')}
					/>
				</div>
				<div class="min-w-72">
					<label class="label" for="detail-personel">Personel</label>
					<Combobox
						id="detail-personel"
						bind:value={filter.detail.personel_id}
						pilihan={detailPersonelPilihan}
						onquery={(q, halaman) => cariPersonel(satkerDetail, q, halaman)}
						onpilih={(opsi) => void pilihDetail(opsi.value ? opsi : null)}
						petunjuk="Ketik nama atau NRP untuk mencari."
						placeholder="Pilih personel…"
						labelKosong="Pilih personel…"
						onchange={() => muatDetail()}
					/>
				</div>
			</div>
		{/if}
	</div>

	{#if error}
		<p class="rounded-lg bg-rose-50 px-4 py-2 text-sm text-rose-700 ring-1 ring-rose-200">{error}</p>
	{/if}

	{#if tab === 'harian'}
		<div class="space-y-4">
			<div class="flex flex-wrap items-end justify-between gap-3">
				<div>
					<h2 class="text-sm font-semibold text-slate-700">
						Rekap Harian {tanggalSingkat(filter.harian.tanggal)}
					</h2>
					<p class="text-[11px] text-slate-500">
						{matriksHarian?.data.length ?? 0} personel ·
						{satkerHarian
							? (satkerMap.get(satkerHarian) ?? '-')
							: 'Semua Satker'} ·
						{modeHarian === 'ringkasan'
							? 'klik kartu untuk melihat daftar orang'
							: 'marker check-in, titik dinas, dan strong point'}
					</p>
				</div>
				<div class="flex items-center gap-2">
					{#if memuat}
						<span class="text-[11px] text-slate-400">Memuat…</span>
					{/if}
					<div class="flex overflow-hidden rounded-lg border border-slate-200">
						<button
							type="button"
							class="px-3 py-1.5 text-xs font-medium transition"
							class:bg-navy-800={modeHarian === 'ringkasan'}
							class:text-white={modeHarian === 'ringkasan'}
							class:text-slate-600={modeHarian !== 'ringkasan'}
							aria-pressed={modeHarian === 'ringkasan'}
							onclick={() => (modeHarian = 'ringkasan')}
						>
							Ringkasan
						</button>
						{#if bolehPeta}
							<button
								type="button"
								class="border-l border-slate-200 px-3 py-1.5 text-xs font-medium transition"
								class:bg-navy-800={modeHarian === 'peta'}
								class:text-white={modeHarian === 'peta'}
								class:text-slate-600={modeHarian !== 'peta'}
								aria-pressed={modeHarian === 'peta'}
								onclick={() => (modeHarian = 'peta')}
							>
								Peta
							</button>
						{/if}
					</div>
				</div>
			</div>
			{#if memuat && !matriksHarian}
				<p class="rounded-lg bg-slate-50 px-4 py-6 text-center text-sm text-slate-500">
					Memuat rekap harian…
				</p>
			{:else if modeHarian === 'ringkasan'}
				<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
					{#each kategoriHarianList as kategori (kategori.id)}
						<button
							type="button"
							class="card flex flex-col items-start gap-1 p-4 text-left transition hover:-translate-y-0.5 hover:shadow-md focus:outline-none focus:ring-2 focus:ring-navy-400"
							onclick={() => bukaKategoriHarian(kategori)}
						>
							<span class="h-1 w-10 rounded-full {kelasBarKategori(kategori.tone)}"></span>
							<span class="mt-2 text-2xl font-semibold text-slate-800">
								{kategori.orang.length}
							</span>
							<span class="text-sm font-medium text-slate-700">{kategori.label}</span>
							<span class="text-[11px] text-slate-500">{kategori.keterangan}</span>
							{#if kategori.id === 'jadwal_ph'}
								<span class="mt-1 flex flex-wrap gap-x-2 gap-y-0.5 text-[10px] font-medium">
									<span class="text-emerald-700">Sudah PH {kategori.phSudah ?? 0}</span>
									<span class="text-rose-600">Belum PH {kategori.phBelum ?? 0}</span>
								</span>
							{/if}
						</button>
					{/each}
				</div>
				{#if (matriksHarian?.data.length ?? 0) === 0}
					<p
						class="rounded-lg border border-dashed border-slate-300 p-4 text-center text-sm text-slate-500"
					>
						Tidak ada personel pada filter ini.
					</p>
				{:else}
					{#if kategoriHarianList.every((k) => k.orang.length === 0)}
						<p
							class="rounded-lg border border-dashed border-slate-300 p-4 text-center text-sm text-slate-500"
						>
							Tidak ada absensi atau jadwal strong point pada tanggal ini.
						</p>
					{/if}
					<div class="card overflow-hidden">
						<div class="border-b border-slate-200 px-4 py-3">
							<h2 class="text-sm font-semibold text-slate-700">Daftar Personel</h2>
							<p class="text-[11px] text-slate-500">
								{tanggalSingkat(filter.harian.tanggal)} · {daftarHarian.length} personel
							</p>
						</div>
						<div class="overflow-x-auto">
							<table class="w-full min-w-[900px]">
								<thead class="bg-slate-50">
									<tr>
										<th class="th w-10 text-center">No</th>
										<th class="th">Personel</th>
										<th class="th">Satker / Unit</th>
										<th class="th">Status</th>
										<th class="th text-center">Masuk</th>
										<th class="th text-center">Pulang</th>
										<th class="th text-center">Telat</th>
										<th class="th">Face match</th>
																				<th class="th">Keterangan</th>
										<th class="th text-center">Aksi</th>
									</tr>
								</thead>
								<tbody class="divide-y divide-slate-100">
									{#each daftarHarian as orang, indeks (orang.personel_id)}
										{@const hari = orang.hari[filter.harian.tanggal]}
										{@const status = hari ? statusEfektif(hari) : null}
										<tr class="hover:bg-slate-50/70">
											<td class="td text-center text-xs text-slate-500">{indeks + 1}</td>
											<td class="td">
												{#if hari}
													<button
														type="button"
														class="text-left font-medium text-slate-800 hover:text-navy-700 hover:underline"
														onclick={() => bukaDetailHarian(orang)}
													>
														{orang.nama}
													</button>
												{:else}
													<p class="font-medium text-slate-800">{orang.nama}</p>
												{/if}
												<p class="text-[11px] text-slate-500">
													{orang.pangkat} · {orang.nrp}
												</p>
											</td>
											<td class="td text-xs text-slate-600">
												{satkerMap.get(orang.satker_id) ?? orang.unit ?? '-'}
											</td>
											<td class="td">
												{#if hari?.tidak_absen}
													<Badge tone="red">Tidak Absen</Badge>
												{:else if status}
													<div class="flex flex-wrap gap-1">
														<Badge tone={nadaStatus(status)}>{labelStatusGabungan(status, hari?.alih_dari, hari?.lanjut_status)}</Badge>
														{#if hari?.via_apel}<Badge tone="blue">Apel</Badge>{/if}
														{#if hari?.tugas_luar}<Badge tone="amber">Tugas Luar</Badge>{/if}
													</div>
												{:else}
													<span class="text-xs text-slate-400">—</span>
												{/if}
											</td>
											<td class="td text-center font-medium text-slate-800">
												{hari?.masuk_jam ?? '—'}
											</td>
											<td class="td text-center font-medium text-slate-800">
												{hari?.pulang_jam ?? '—'}
											</td>
											<td class="td text-center">
												{#if (hari?.menit_telat ?? 0) > 0}
													<span class="font-medium text-amber-700">{hari?.menit_telat} mnt</span>
												{:else}
													<span class="text-xs text-slate-400">—</span>
												{/if}
											</td>
											<td class="td">
												<FaceMatchBadge skor={hari?.face_match_skor ?? null} lulus={hari?.face_match_lulus ?? null} />
											</td>
											<td class="td">
												<div class="flex flex-wrap gap-1">
													{#if hari?.jadwal_strong}<Badge tone="blue">PH</Badge>{/if}
													{#if hari?.tc}<Badge tone="red">TC</Badge>{/if}
													{#if hari?.lepas_dinas}<Badge tone="green">LD</Badge>{/if}
													{#if hari?.tugas_luar}<Badge tone="amber">Tugas Luar</Badge>{/if}
													{#if hari?.luar_radius && !hari?.tugas_luar}<Badge tone="red">Luar</Badge>{/if}
													{#if hari?.is_mock_suspect}<Badge tone="red">Mock</Badge>{/if}
													{#if hari?.is_offline}<Badge tone="amber">Offline</Badge>{/if}
													{#if !hari}<span class="text-xs text-slate-400">Tidak ada catatan</span>{/if}
												</div>
											</td>
											<td class="td text-center">
												{#if hari}
													<button
														type="button"
														class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
														onclick={() => bukaDetailHarian(orang)}
													>
														Detail
													</button>
												{:else}
													<span class="text-xs text-slate-400">-</span>
												{/if}
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					</div>
				{/if}
			{:else}
				<PetaRekapHarian
					data={matriksHarian?.data ?? []}
					tanggal={filter.harian.tanggal}
					titikDinas={titikDinasHarian}
					strongPoint={strongPointHarian}
					satker={satkerList}
					ondetail={(orang, hari) =>
						void bukaDetailMatriks(orang, filter.harian.tanggal, hari)}
				/>
			{/if}
		</div>
	{:else if tab === 'rekap' && modeRekap === 'matriks'}
		<div class="space-y-4">
			{@render kartuRingkasanRekap()}
			<div class="card overflow-hidden">
			<div class="flex flex-wrap items-center justify-between gap-2 border-b border-slate-200 px-4 py-3">
				<div>
					<h2 class="text-sm font-semibold text-slate-700">
						Rekap Harian {rekapRentang}
					</h2>
					<p class="text-[11px] text-slate-500">
						{totalMatriks} personel · {matriks?.tanggal.length ?? 0} hari ·
						{bolehPeta ? 'klik sel untuk detail lokasi' : 'klik sel untuk rincian'}
					</p>
				</div>
				<div class="flex flex-wrap gap-x-3 gap-y-1 text-[10px] text-slate-500">
					<span><b class="text-slate-700">DK</b> Dinas Kantor</span>
					<span><b class="text-indigo-700">AP</b> via apel</span>
					<span><b class="text-amber-700">TL</b> tugas luar</span>
					<span><b class="text-slate-700">DL</b> Dinas Luar</span>
					<span><b class="text-slate-700">PH</b> Strong Point</span>
					<span><b class="text-slate-700">Ops</b> Operasi/Pam</span>
					<span><b class="text-slate-500">TA</b> tidak absen</span>
					<span><b class="text-rose-700">TC</b> tanpa check-out</span>
					<span><b class="text-rose-700">TM</b> tanpa check-in</span>
					<span><b class="text-amber-700">T</b> telat</span>
					<span><b class="text-amber-700">PC</b> pulang cepat</span>
				</div>
			</div>
			<div class="max-h-[75vh] overflow-auto">
				<table class="min-w-full border-collapse text-xs">
					<thead class="sticky top-0 z-20 bg-slate-50">
						<tr>
							<th
								class="sticky left-0 top-0 z-30 min-w-56 border-b border-r border-slate-200 bg-slate-50 px-3 py-2 text-left"
							>
								Personel
							</th>
							{#each matriks?.tanggal ?? [] as tgl}
								<th
									class="min-w-[106px] border-b border-r border-slate-200 px-1 py-2 text-center {akhirPekan(tgl)
										? 'bg-slate-100 text-slate-500'
										: ''} {tgl === tanggalHariIni()
										? 'bg-amber-50 text-amber-800'
										: ''}"
								>
									<span class="block text-xs font-semibold">
										{new Date(`${tgl}T00:00:00`).getDate()}
									</span>
									<span class="block text-[10px] font-normal">{namaHariSingkat(tgl)}</span>
								</th>
							{/each}
						</tr>
					</thead>
					<tbody class="divide-y divide-slate-100">
						{#each matriksTampil as orang, indeks (orang.personel_id)}
							<tr class="hover:bg-slate-50/70">
								<td
									class="sticky left-0 z-10 min-w-56 border-r border-slate-200 bg-white px-3 py-2 align-top"
								>
									<div class="flex items-start gap-2">
										<span
											class="mt-0.5 inline-flex size-5 shrink-0 items-center justify-center rounded-full bg-navy-800 text-[10px] font-semibold text-white"
										>
											{(halamanMatriks - 1) * perPageMatriks + indeks + 1}
										</span>
										<div>
											<p class="font-medium text-slate-800">{orang.nama}</p>
											<p class="text-[10px] text-slate-500">{orang.pangkat} · {orang.nrp}</p>
											<p class="text-[10px] text-slate-400">
												{satkerMap.get(orang.satker_id) ?? orang.unit ?? '-'}
											</p>
										</div>
									</div>
								</td>
								{#each matriks?.tanggal ?? [] as tgl}
									{@const hari = orang.hari[tgl]}
									{@const status = hari ? statusEfektif(hari) : null}
									<td
										class="border-r border-slate-100 p-1 align-top {akhirPekan(tgl)
											? 'bg-slate-50/40'
											: ''}"
									>
										{#if hari}
											<button
												type="button"
												class="block w-full rounded-lg px-1.5 py-1 text-left ring-1 ring-transparent transition hover:ring-navy-200 focus:outline-none focus:ring-2 focus:ring-navy-400"
												title={judulMatriks(orang, tgl, hari)}
												onclick={() => bukaDetailMatriks(orang, tgl, hari)}
											>
												<span class="flex flex-wrap gap-0.5">
													{#if status}
														<span
															class="inline-flex rounded-full px-1.5 py-0.5 text-[10px] font-semibold ring-1 ring-inset {kelasMatriks(
																status
															)}"
														>
															{labelMatriks(status, hari.alih_dari, hari.lanjut_status)}
														</span>
													{/if}
													{#if typeof hari.face_match_lulus === 'boolean'}
														<span
															class="inline-flex rounded-full px-1.5 py-0.5 text-[10px] font-semibold ring-1 ring-inset {hari.face_match_lulus
																? 'bg-emerald-50 text-emerald-700 ring-emerald-200'
																: 'bg-rose-50 text-rose-700 ring-rose-200'}"
															title={judulFaceMatch(hari.face_match_skor, hari.face_match_lulus)}
														>
															FM {hari.face_match_skor != null ? hari.face_match_skor.toFixed(2) : ''}
														</span>
													{/if}
													{#if hari.via_apel}
														<span
															class="inline-flex rounded-full bg-indigo-50 px-1.5 py-0.5 text-[10px] font-semibold text-indigo-700 ring-1 ring-inset ring-indigo-200"
															title={hari.titik_apel_nama
																? `Dinas Kantor via apel: ${hari.titik_apel_nama}`
																: 'Dinas Kantor via apel'}
														>
															AP
														</span>
													{/if}
													{#if hari.jadwal_strong && status !== 'ph'}
														<span
															class="inline-flex rounded-full bg-sky-50 px-1.5 py-0.5 text-[10px] font-semibold text-sky-700 ring-1 ring-inset ring-sky-200"
															title="Ada jadwal strong point"
														>
															PH
														</span>
													{/if}
													{#if hari.tc}
														<span
															class="inline-flex rounded-full bg-rose-50 px-1.5 py-0.5 text-[10px] font-semibold text-rose-700 ring-1 ring-inset ring-rose-200"
															title="Check-in tanpa check-out"
														>
															TC
														</span>
													{/if}
													{#if hari.lepas_dinas}
														<span
															class="inline-flex rounded-full bg-emerald-50 px-1.5 py-0.5 text-[10px] font-semibold text-emerald-700 ring-1 ring-inset ring-emerald-200"
															title="Lepas dinas setelah piket lintas hari"
														>
															LD
														</span>
													{/if}
													{#if hari.tugas_luar}
														<span
															class="inline-flex rounded-full bg-amber-50 px-1.5 py-0.5 text-[10px] font-semibold text-amber-700 ring-1 ring-inset ring-amber-200"
															title="Check-out Dinas Kantor di luar kantor (tugas luar)"
														>
															TL
														</span>
													{/if}
													{#if hari.masuk_jam === null && hari.pulang_jam}
														<span
															class="inline-flex rounded-full bg-rose-50 px-1.5 py-0.5 text-[10px] font-semibold text-rose-700 ring-1 ring-inset ring-rose-200"
															title="Check-out tanpa check-in"
														>
															TM
														</span>
													{/if}
													{#if hari.tidak_absen}
														<span
															class="inline-flex rounded-full bg-slate-100 px-1.5 py-0.5 text-[10px] font-semibold text-slate-400 ring-1 ring-inset ring-slate-200"
														>
															TA
														</span>
													{/if}
												</span>
												{#if hari.tidak_absen}
													<span
														class="mt-0.5 block text-[9px] leading-tight text-slate-400"
														>Tidak absen</span
													>
												{/if}
												{#if hari.jadwal_strong && status && status !== 'ph'}
													<span
														class="mt-0.5 block text-[9px] font-medium leading-tight text-sky-700"
														>Jadwal PH</span
													>
												{/if}
												{#if hari.sesi_strong.length > 0}
													{#each hari.sesi_strong as item}
														<span
															class="mt-0.5 block text-[9px] leading-tight {item.masuk_jam ||
															item.pulang_jam
																? 'text-slate-700'
																: 'text-slate-400'}"
														>
															{labelSesi(item)} {waktuSesi(item)}{#if item.tc}<span
																	class="font-semibold text-rose-600">&nbsp;TC</span
																>{/if}{#if item.tidak_absen}<span
																	class="font-semibold text-slate-400">&nbsp;TA</span
																>{/if}{#if menitSesi(item)}<span class="text-amber-700"
																	>&nbsp;· {menitSesi(item)}</span
																>{/if}
														</span>
													{/each}
												{:else if !hari.tidak_absen && !hari.lepas_dinas}
													<span
														class="mt-0.5 block font-mono text-[10px] leading-tight text-slate-700"
														>{waktuMatriks(hari)}</span
													>
												{/if}
												{#if hari.tc}
													<span
														class="block text-[9px] font-medium leading-tight text-rose-600"
														>tanpa check-out</span
													>
												{/if}
												{#if hari.lepas_dinas}
													<span
														class="block text-[9px] font-medium leading-tight text-emerald-700"
														>Lepas dinas</span
													>
												{/if}
												{#if hari.sesi_strong.length === 0 && menitMatriks(hari)}
													<span
														class="block text-[9px] font-medium leading-tight text-amber-700"
														>{menitMatriks(hari)}</span
													>
												{/if}
											</button>
										{:else}
											<span class="block py-2 text-center text-slate-200">·</span>
										{/if}
									</td>
								{/each}
							</tr>
						{:else}
							<tr>
								<td
									class="px-4 py-8 text-center text-xs text-slate-500"
									colspan={(matriks?.tanggal.length ?? 0) + 1}
								>
									{memuat ? 'Memuat matriks kehadiran…' : 'Belum ada personel pada filter ini.'}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pagination
				page={halamanMatriks}
				bind:perPage={perPageMatriks}
				total={totalMatriks}
				label="personel"
				onchange={gantiHalamanMatriks}
			/>
			</div>
		</div>
	{:else if tab === 'rekap'}
		<div class="space-y-4">
			{@render kartuRingkasanRekap()}
			<div class="card overflow-hidden">
				<div class="flex items-center justify-between border-b border-slate-200 px-4 py-3">
					<h2 class="text-sm font-semibold text-slate-700">
						Rekap Kehadiran {rekapRentang}
					</h2>
					<span class="text-xs text-slate-500">
						{rekap.length} personel
						{#if rekap.length > 0}
							· klik kartu untuk rincian
						{/if}
					</span>
				</div>

			<div class="max-h-[70vh] overflow-auto">
				<table class="w-full">
					<thead class="sticky top-0 bg-slate-50">
						<tr>
							<th class="th w-10 text-center">No</th>
							<th class="th">Personel</th>
							<th class="th">Unit</th>
							<th class="th text-center">Hadir</th>
							<th class="th text-center">Apel</th>
							<th class="th text-center">Telat</th>
							<th class="th text-center">Menit</th>
							<th class="th text-center">DL</th>
							<th class="th text-center">Piket</th>
							<th class="th text-center">Cuti</th>
							<th class="th text-center">Izin</th>
							<th class="th text-center">Sakit</th>
							<th class="th text-center">PH</th>
							<th class="th text-center">TK</th>
							<th class="th text-center">Menunggu</th>
							<th class="th text-center">Face match</th>
							<th class="th text-center">Dokumentasi</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-slate-100">
						{#each rekapHalaman as row, indeks}
							<tr class="hover:bg-slate-50/70">
								<td class="td text-center text-xs text-slate-500">
									{(halamanRekapAman - 1) * perPage + indeks + 1}
								</td>
								<td class="td">
									<p class="font-medium text-slate-800">{row.nama}</p>
									<p class="text-[11px] text-slate-500">{row.pangkat} · {row.nrp}</p>
								</td>
								<td class="td text-slate-600">{row.unit ?? '-'}</td>
								<td class="td text-center font-semibold text-emerald-700">{row.hadir}</td>
								<td class="td text-center font-semibold text-indigo-700">{row.apel}</td>
								<td
									class="td text-center {row.telat > 0 ? 'text-amber-700' : 'text-slate-400'}"
								>
									{row.telat}
								</td>
								<td
									class="td text-center {row.menit_telat > 0
										? 'text-amber-700'
										: 'text-slate-400'}"
								>
									{row.menit_telat > 0 ? row.menit_telat : '-'}
								</td>
								<td class="td text-center text-slate-600">{row.dinas_luar}</td>
								<td class="td text-center text-slate-600">{row.piket}</td>
								<td class="td text-center text-slate-600">{row.cuti}</td>
								<td class="td text-center text-slate-600">{row.izin}</td>
								<td class="td text-center text-slate-600">{row.sakit}</td>
								<td class="td text-center text-slate-600">{row.libur_nasional}</td>
								<td
									class="td text-center {row.tanpa_keterangan > 0
										? 'font-semibold text-rose-700'
										: 'text-slate-400'}"
								>
									{row.tanpa_keterangan}
								</td>
								<td class="td text-center">
									{#if row.menunggu_verifikasi > 0}
										<Badge tone="amber">{row.menunggu_verifikasi}</Badge>
									{:else}
										<span class="text-slate-300">-</span>
									{/if}
								</td>
								<td class="td text-center">
									{#if row.face_match_gagal > 0}
										<Badge tone="red">{row.face_match_gagal} gagal</Badge>
									{:else if row.face_match_cocok > 0}
										<Badge tone="green">{row.face_match_cocok} cocok</Badge>
									{:else}
										<span class="text-slate-300">-</span>
									{/if}
								</td>
								<td class="td text-center">
									<button
										class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
										onclick={() => bukaGaleri(row)}
									>
										<Icon name="image" size={14} /> Lihat
									</button>
								</td>
							</tr>
						{:else}
							<tr>
								<td class="td text-center text-slate-500" colspan="17">
									{memuat ? 'Memuat…' : 'Belum ada data.'}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
			<Pagination
				page={halamanRekapAman}
				bind:perPage={perPage}
				total={rekapTampil.length}
				label="personel"
				onchange={(p) => (halamanRekap = p)}
			/>
			</div>
		</div>
	{:else if tab === 'verifikasi'}
		<div class="card overflow-hidden">
			<div class="flex items-center justify-between border-b border-slate-200 px-4 py-3">
				<div class="flex items-center gap-2">
					<Icon name="alert" size={16} class="text-amber-600" />
					<h2 class="text-sm font-semibold text-slate-700">Menunggu Verifikasi</h2>
				</div>
				<span class="text-xs text-slate-500">
					{daftarVerifikasi?.meta.total ?? 0} tanggal pada periode terpilih
				</span>
			</div>

			<div class="overflow-x-auto">
				<table class="w-full">
					<thead class="bg-slate-50">
						<tr>
							<th class="th">Personel</th>
							<th class="th">Satker / Unit</th>
							<th class="th">Tanggal</th>
							<th class="th text-center">Masuk</th>
							<th class="th text-center">Pulang</th>
							<th class="th">Status</th>
							<th class="th text-center">Telat</th>
							<th class="th">Kondisi</th>
							<th class="th no-print">Aksi</th>
						</tr>
					</thead>
					<tbody class="divide-y divide-slate-100">
						{#each daftarVerifikasi?.data ?? [] as row (row.personel_id + row.tanggal)}
							{@const status = statusHarian(row)}
							<tr class="hover:bg-slate-50/70">
								<td class="td">
									<p class="font-medium text-slate-800">{row.personel_nama}</p>
									<p class="text-[11px] text-slate-500">
										{row.personel_pangkat} · {row.personel_nrp}
									</p>
								</td>
								<td class="td text-slate-600">
									{namaSatker(row)}
									{#if row.unit}
										<p class="text-[11px] text-slate-500">{row.unit}</p>
									{/if}
								</td>
								<td class="td text-slate-600">{tanggalSingkat(row.tanggal)}</td>
								<td class="td text-center font-medium text-slate-800">
									{row.masuk_jam ?? '—'}
								</td>
								<td class="td text-center font-medium text-slate-800">
									{row.pulang_jam ?? '—'}
								</td>
								<td class="td">
									{#if status}
										<Badge tone={nadaStatus(status)}>{labelStatusGabungan(status, row.alih_dari, row.lanjut_status)}</Badge>
									{:else}
										<span class="text-xs text-slate-400">—</span>
									{/if}
								</td>
								<td
									class="td text-center {row.menit_telat > 0
										? 'font-medium text-amber-700'
										: 'text-slate-400'}"
								>
									{telatHarian(row)}
								</td>
								<td class="td">
									<div class="flex flex-wrap gap-1">
										{#if row.is_offline}<Badge tone="amber">offline</Badge>{/if}
										{#if row.is_mock_suspect}<Badge tone="red">mock GPS</Badge>{/if}
										{#if row.luar_radius}<Badge tone="red">luar radius</Badge>{/if}
										{#if !row.is_offline && !row.is_mock_suspect && !row.luar_radius}
											<Badge tone="green">normal</Badge>
										{/if}
										<FaceMatchBadge
											skor={row.face_match_skor}
											lulus={row.face_match_lulus}
											ringkas
											tampilKosong
										/>
									</div>
								</td>
								<td class="td no-print">
									<button
										class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
										onclick={() => bukaVerifikasi(row)}
									>
										Verifikasi
									</button>
								</td>
							</tr>
						{:else}
							<tr>
								<td class="td text-center text-slate-500" colspan="9">
									{memuat
										? 'Memuat…'
										: 'Tidak ada absensi yang menunggu verifikasi pada filter ini.'}
								</td>
							</tr>
						{/each}
					</tbody>
				</table>
			</div>

			<Pagination
				page={halamanVerifikasi}
				bind:perPage={perPage}
				total={daftarVerifikasi?.meta.total ?? 0}
				label="tanggal"
				onchange={(p) => muatVerifikasi(p)}
			/>
		</div>
	{:else}
		{#if !filter.detail.personel_id}
			<div class="card flex flex-col items-center gap-2 px-4 py-12 text-center">
				<Icon name="users" size={28} class="text-slate-300" />
				<p class="text-sm font-medium text-slate-700">Pilih personel terlebih dahulu</p>
				<p class="max-w-md text-xs text-slate-500">
					Detail absensi harian (tanggal, jam masuk/pulang, status, menit telat, dan
					catatan verifikator) ditampilkan per personel sesuai periode yang dipilih.
				</p>
			</div>
		{:else}
			{#if detailPersonelTampil}
				<div class="card flex flex-wrap items-center justify-between gap-3 px-4 py-3">
					<div class="flex items-center gap-3">
						<div
							class="flex h-10 w-10 items-center justify-center rounded-full bg-navy-800 text-sm font-semibold text-white"
						>
							{detailPersonelTampil.inisial}
						</div>
						<div>
							<p class="text-sm font-semibold text-slate-800">{detailPersonelTampil.nama}</p>
							{#if detailPersonelTampil.keterangan}
								<p class="text-xs text-slate-500">{detailPersonelTampil.keterangan}</p>
							{/if}
						</div>
					</div>
					<span class="text-xs text-slate-500">
						{detail?.meta.total ?? 0} hari absensi
					</span>
				</div>
			{/if}

			<div class="card overflow-hidden">
				<div class="overflow-x-auto">
					<table class="w-full">
						<thead class="bg-slate-50">
							<tr>
								<th class="th">Tanggal</th>
								<th class="th text-center">Masuk</th>
								<th class="th text-center">Pulang</th>
								<th class="th">Status</th>
								<th class="th">Face match</th>
								<th class="th text-center">Telat</th>
								<th class="th text-center">Radius</th>
								<th class="th">Kondisi</th>
								<th class="th">Verifikasi</th>
								{#if bolehPeta}
									<th class="th text-center">Lokasi</th>
								{/if}
								<th class="th text-center">Dokumentasi</th>
								<th class="th">Catatan</th>
							</tr>
						</thead>
						<tbody class="divide-y divide-slate-100">
							{#each detail?.data ?? [] as row (row.personel_id + row.tanggal)}
								{@const status = statusHarian(row)}
								<tr class="hover:bg-slate-50/70">
									<td class="td text-slate-600">
										{tanggalSingkat(row.tanggal)}
										{#if row.ph_hadir}
											<Badge tone="blue">Strong point</Badge>
										{/if}
									</td>
									<td class="td text-center font-medium text-slate-800">
										{row.masuk_jam ?? '—'}
										{#if row.masuk_kanal}
											<div class="mt-1 flex justify-center">
												<KanalBadge kanal={row.masuk_kanal} kecil />
											</div>
										{/if}
									</td>
									<td class="td text-center font-medium text-slate-800">
										{row.pulang_jam ?? '—'}
										{#if row.pulang_kanal}
											<div class="mt-1 flex justify-center">
												<KanalBadge kanal={row.pulang_kanal} kecil />
											</div>
										{/if}
									</td>
									<td class="td">
										{#if status}
											<div class="flex flex-wrap gap-1">
												<Badge tone={nadaStatus(status)}>{labelStatusGabungan(status, row.alih_dari, row.lanjut_status)}</Badge>
												{#if row.tugas_luar}<Badge tone="amber">Tugas Luar</Badge>{/if}
												{#if row.via_apel}<Badge tone="blue">Apel</Badge>{/if}
											</div>
											{#if row.via_apel && row.titik_apel_nama}
												<p class="mt-1 text-[10px] text-slate-500">{row.titik_apel_nama}</p>
											{/if}
										{:else}
											<span class="text-xs text-slate-400">—</span>
										{/if}
									</td>
									<td class="td">
										<FaceMatchBadge skor={row.face_match_skor} lulus={row.face_match_lulus} />
									</td>
									<td
										class="td text-center {row.menit_telat > 0
											? 'font-medium text-amber-700'
											: 'text-slate-400'}"
										title={row.ph_hadir ? 'Telat kantor diabaikan karena check-in strong point' : undefined}
									>
										{telatHarian(row)}
									</td>
									<td class="td text-center">
										{#if row.tugas_luar}
											<Badge tone="amber">Tugas luar</Badge>
										{:else if row.luar_radius}
											<Badge tone="red">Luar</Badge>
										{:else}
											<span class="text-xs text-slate-500">Dalam</span>
										{/if}
									</td>
									<td class="td">
										<div class="flex flex-wrap gap-1">
											{#if row.is_offline}<Badge tone="amber">offline</Badge>{/if}
											{#if row.is_mock_suspect}<Badge tone="red">mock GPS</Badge>{/if}
											{#if !row.is_offline && !row.is_mock_suspect}
												<span class="text-xs text-slate-400">-</span>
											{/if}
										</div>
									</td>
									<td class="td">
										{#if row.perlu_verifikasi}
											<Badge tone="amber">Menunggu</Badge>
										{:else if row.verified_at}
											<Badge tone="green">Terverifikasi</Badge>
											<p class="mt-1 text-[10px] text-slate-500">
												{waktuLengkap(row.verified_at)}
											</p>
										{:else}
											<span class="text-xs text-slate-400">-</span>
										{/if}
									</td>
									{#if bolehPeta}
										<td class="td text-center">
											{#if row.masuk_latitude !== null || row.pulang_latitude !== null}
												<button
													class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
													onclick={() => (petaDetail = row)}
												>
													<Icon name="pin" size={14} /> Lokasi
												</button>
											{:else}
												<span class="text-xs text-slate-400">-</span>
											{/if}
										</td>
									{/if}
									<td class="td">
										<div class="flex flex-wrap gap-1">
											{#if row.foto_masuk_url}
												<button
													class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
													onclick={() =>
														bukaFotoDetail(
															row.foto_masuk_url ?? '',
															`${tanggalSingkat(row.tanggal)} · Masuk ${row.masuk_jam ?? ''}`
														)}
												>
													<Icon name="image" size={14} /> Masuk
												</button>
											{/if}
											{#if row.foto_pulang_url}
												<button
													class="btn btn-ghost border border-slate-300 px-2 py-1 text-xs"
													onclick={() =>
														bukaFotoDetail(
															row.foto_pulang_url ?? '',
															`${tanggalSingkat(row.tanggal)} · Pulang ${row.pulang_jam ?? ''}`
														)}
												>
													<Icon name="image" size={14} /> Pulang
												</button>
											{/if}
											{#if !row.foto_masuk_url && !row.foto_pulang_url}
												<span class="text-xs text-slate-400">-</span>
											{/if}
										</div>
									</td>
									<td class="td text-xs text-slate-600">
										{row.catatan_verifikator ?? '-'}
									</td>
								</tr>
							{:else}
								<tr>
									<td class="td text-center text-slate-500" colspan={bolehPeta ? 12 : 11}>
										{memuat
											? 'Memuat…'
											: 'Belum ada absensi untuk personel ini pada periode terpilih.'}
									</td>
								</tr>
							{/each}
						</tbody>
					</table>
				</div>

				<Pagination
					page={halamanDetail}
					bind:perPage={perPage}
					total={detail?.meta.total ?? 0}
					label="hari absensi"
					onchange={(p) => muatDetail(p)}
				/>
			</div>
		{/if}
	{/if}
</div>

{#snippet aksiVerifikasi()}
	<div class="flex justify-end gap-2">
		<button class="btn btn-ghost" onclick={tutupVerifikasi}>Batal</button>
		<button class="btn btn-primary" onclick={verifikasi}>
			<Icon name="check" size={16} /> Setujui
		</button>
	</div>
{/snippet}

<Modal
	open={!!pilihVerifikasi}
	title="Verifikasi Absensi"
	footer={aksiVerifikasi}
	onclose={tutupVerifikasi}
>
	{#if pilihVerifikasi}
		{@const status = statusHarian(pilihVerifikasi)}
		<div class="space-y-3 text-sm">
			<div class="rounded-lg bg-slate-50 p-3">
				<p class="font-medium text-slate-800">{pilihVerifikasi.personel_nama}</p>
				<p class="text-xs text-slate-500">
					{pilihVerifikasi.personel_pangkat} · {pilihVerifikasi.personel_nrp} ·
					{namaSatker(pilihVerifikasi)}
				</p>
				<p class="mt-1 text-xs text-slate-600">
					{tanggalSingkat(pilihVerifikasi.tanggal)} · Masuk:
					{pilihVerifikasi.masuk_jam ?? '—'} · Pulang: {pilihVerifikasi.pulang_jam ?? '—'}
				</p>
				<p class="mt-1 text-xs text-slate-600">
					Status: {status ? labelStatusGabungan(status, pilihVerifikasi.alih_dari, pilihVerifikasi.lanjut_status) : '—'}
					{#if pilihVerifikasi.menit_telat > 0}
						· Telat {pilihVerifikasi.menit_telat} menit
					{/if}
					· Radius: {pilihVerifikasi.luar_radius ? 'di luar' : 'di dalam'}
					· Liveness: {pilihVerifikasi.liveness_passed === true
						? 'lulus'
						: pilihVerifikasi.liveness_passed === false
							? 'gagal/fallback'
							: '-'}
				</p>
				{#if pilihVerifikasi.perlu_verifikasi_ids.length > 1}
					<p class="mt-1 text-xs text-amber-700">
						{pilihVerifikasi.perlu_verifikasi_ids.length} catatan absensi pada tanggal ini akan
						diverifikasi sekaligus.
					</p>
				{/if}
				<div class="mt-2 flex flex-wrap gap-1">
					{#if pilihVerifikasi.is_offline}<Badge tone="amber">offline</Badge>{/if}
					{#if pilihVerifikasi.is_mock_suspect}<Badge tone="red">mock GPS</Badge>{/if}
					{#if !pilihVerifikasi.is_offline && !pilihVerifikasi.is_mock_suspect && !pilihVerifikasi.luar_radius}
						<Badge tone="green">normal</Badge>
					{/if}
					<FaceMatchBadge
						skor={pilihVerifikasi.face_match_skor}
						lulus={pilihVerifikasi.face_match_lulus}
						tampilKosong
					/>
				</div>
			</div>

			{#if fotoVerifikasi}
				<img
					src={fotoVerifikasi}
					alt="Foto absensi {pilihVerifikasi.personel_nama}"
					class="max-h-64 w-full rounded-lg object-contain ring-1 ring-slate-200"
				/>
			{/if}

			<div>
				<label class="label" for="catatan">Catatan Verifikator</label>
				<textarea
					id="catatan"
					class="input h-24 resize-none"
					placeholder="Opsional, mis. alasan tetap disetujui"
					bind:value={catatan}
				></textarea>
			</div>
		</div>
	{/if}
</Modal>

<Modal
	open={!!galeri}
	title={galeri ? `Dokumentasi Absensi — ${galeri.nama}` : 'Dokumentasi Absensi'}
	lebar="max-w-4xl"
	onclose={tutupGaleri}
>
	{#if galeri}
		{#if galeri.memuat}
			<p class="py-8 text-center text-sm text-slate-500">Memuat dokumentasi…</p>
		{:else if galeri.item.length === 0}
			<p class="py-8 text-center text-sm text-slate-500">
				Belum ada foto dokumentasi absensi pada periode ini.
			</p>
		{:else}
			<div class="grid grid-cols-2 gap-3 sm:grid-cols-3">
				{#each galeri.item as foto}
					<figure class="overflow-hidden rounded-lg ring-1 ring-slate-200">
						<img
							src={foto.url}
							alt={foto.caption}
							class="h-40 w-full object-cover"
						/>
						<figcaption class="bg-slate-50 px-2 py-1 text-[11px] text-slate-600">
							{foto.caption}
						</figcaption>
					</figure>
				{/each}
			</div>
		{/if}
	{/if}
</Modal>

<Modal
	open={!!fotoDetail}
	title="Dokumentasi Absensi"
	lebar="max-w-3xl"
	onclose={tutupFotoDetail}
>
	{#if fotoDetail}
		<div class="space-y-2">
			<img
				src={fotoDetail.url}
				alt={fotoDetail.caption}
				class="max-h-[70vh] w-full rounded-lg object-contain ring-1 ring-slate-200"
			/>
			<p class="text-xs text-slate-500">{fotoDetail.caption}</p>
		</div>
	{/if}
</Modal>

<Modal
	open={!!petaDetail}
	title="Lokasi Absensi"
	lebar="max-w-3xl"
	onclose={() => (petaDetail = null)}
>
	{#if petaDetail}
		{@const adaMasuk =
			petaDetail.masuk_latitude !== null && petaDetail.masuk_longitude !== null}
		{@const adaPulang =
			petaDetail.pulang_latitude !== null && petaDetail.pulang_longitude !== null}
		<div class="space-y-4 text-sm">
			<div class="rounded-lg bg-slate-50 p-3">
				<div class="flex flex-wrap items-start justify-between gap-2">
					<div>
						<p class="font-medium text-slate-800">{petaDetail.personel_nama}</p>
						<p class="text-xs text-slate-500">
							{tanggalSingkat(petaDetail.tanggal)} · {petaDetail.personel_nrp}
						</p>
					</div>
					<div class="text-right text-xs text-slate-500">
						<p>Masuk: {petaDetail.masuk_jam ?? '—'}</p>
						<p>Pulang: {petaDetail.pulang_jam ?? '—'}</p>
						{#if petaDetail.luar_radius}
							<Badge tone="red">Luar radius</Badge>
						{:else}
							<Badge tone="green">Dalam radius</Badge>
						{/if}
					</div>
				</div>
			</div>
			{#if adaMasuk}
				<div class="space-y-2">
					<p class="text-xs font-semibold uppercase tracking-wide text-slate-500">
						Lokasi Masuk
					</p>
					<PetaLokasi
						latitude={petaDetail.masuk_latitude ?? 0}
						longitude={petaDetail.masuk_longitude ?? 0}
						label={`${petaDetail.personel_nama} · ${satkerMap.get(petaDetail.satker_id) ?? '-'} · Absensi masuk ${petaDetail.masuk_jam ?? ''}`}
					/>
				</div>
			{/if}
			{#if adaPulang}
				<div class="space-y-2">
					<p class="text-xs font-semibold uppercase tracking-wide text-slate-500">
						Lokasi Pulang
					</p>
					<PetaLokasi
						latitude={petaDetail.pulang_latitude ?? 0}
						longitude={petaDetail.pulang_longitude ?? 0}
						label={`${petaDetail.personel_nama} · ${satkerMap.get(petaDetail.satker_id) ?? '-'} · Absensi pulang ${petaDetail.pulang_jam ?? ''}`}
					/>
				</div>
			{/if}
			{#if !adaMasuk && !adaPulang}
				<p
					class="rounded-lg bg-amber-50 px-3 py-2 text-xs text-amber-800 ring-1 ring-amber-200"
				>
					Tidak ada koordinat lokasi untuk absensi ini.
				</p>
			{/if}
		</div>
	{/if}
</Modal>

<Modal
	open={!!pilihMatriks}
	title="Detail Absensi"
	lebar="max-w-4xl"
	onclose={tutupDetailMatriks}
>
	{#if pilihMatriks}
		{@const orang = pilihMatriks.personel}
		{@const hari = pilihMatriks.hari}
		{@const status = statusEfektif(hari)}
		{@const lat = hari.masuk_latitude ?? hari.pulang_latitude}
		{@const lng = hari.masuk_longitude ?? hari.pulang_longitude}
		{@const titikPeta = titikPetaHari(hari)}
		<div class="space-y-4 text-sm">
			<div class="rounded-lg bg-slate-50 p-3">
				<div class="flex flex-wrap items-start justify-between gap-2">
					<div>
						<p class="font-semibold text-slate-800">{orang.nama}</p>
						<p class="text-xs text-slate-500">{orang.pangkat} · {orang.nrp}</p>
						<p class="text-xs text-slate-500">
							{satkerMap.get(orang.satker_id) ?? orang.unit ?? '-'}
						</p>
					</div>
					<p class="text-xs font-medium text-slate-600">
						{tanggalSingkat(pilihMatriks.tanggal)}
					</p>
				</div>
				<div class="mt-2 flex flex-wrap gap-1">
					{#if status}
						<Badge tone={nadaStatus(status)}>{labelStatusGabungan(status, hari.alih_dari, hari.lanjut_status)}</Badge>
					{/if}
					{#if hari.tidak_absen}<Badge tone="slate">Tidak absen</Badge>{/if}
					{#if hari.lepas_dinas}<Badge tone="green">Lepas dinas</Badge>{/if}
					{#if hari.tc}<Badge tone="red">TC · tanpa check-out</Badge>{/if}
					{#if hari.liveness_passed === true}
						<Badge tone="green">Liveness lulus</Badge>
					{:else if hari.liveness_passed === false}
						<Badge tone="red">Liveness gagal</Badge>
					{/if}
					<FaceMatchBadge
						skor={hari.face_match_skor}
						lulus={hari.face_match_lulus}
						tampilKosong
					/>
					{#if hari.masuk_jam === null && hari.pulang_jam}
						<Badge tone="red">TM · tanpa check-in</Badge>
					{/if}
					{#if hari.jadwal_strong && status !== 'ph'}
						<Badge tone="blue">Jadwal Strong Point</Badge>
					{/if}
					{#if hari.tugas_luar}<Badge tone="amber">Tugas Luar (check-out di luar kantor)</Badge>{/if}
					{#if hari.luar_radius && !hari.tugas_luar}<Badge tone="red">Di luar radius</Badge>{/if}
					{#if hari.is_mock_suspect}<Badge tone="red">Mock GPS</Badge>{/if}
					{#if hari.is_offline}<Badge tone="amber">Offline</Badge>{/if}
					{#if hari.perlu_verifikasi}<Badge tone="amber">Perlu verifikasi</Badge>{/if}
				</div>
			</div>

			<div class="grid gap-3 sm:grid-cols-2">
				<div class="rounded-lg border border-emerald-200 bg-emerald-50/50 p-3">
					<p class="text-[11px] font-semibold uppercase tracking-wide text-emerald-700">
						Check-in
					</p>
					<p class="mt-1 font-mono text-xl font-semibold text-slate-800">
						{hari.masuk_jam ?? '-'}
					</p>
					{#if hari.masuk_kanal}
						<div class="mt-1">
							<KanalBadge kanal={hari.masuk_kanal} />
						</div>
					{/if}
					{#if hari.menit_telat > 0}
						<p class="text-xs font-medium text-amber-700">
							Telat {hari.menit_telat} menit
						</p>
					{:else}
						<p class="text-xs text-slate-400">Tidak telat</p>
					{/if}
				</div>
				<div class="rounded-lg border border-sky-200 bg-sky-50/50 p-3">
					<p class="text-[11px] font-semibold uppercase tracking-wide text-sky-700">
						Check-out
					</p>
					<p class="mt-1 font-mono text-xl font-semibold text-slate-800">
						{hari.pulang_jam ?? '-'}
					</p>
					{#if hari.pulang_kanal}
						<div class="mt-1">
							<KanalBadge kanal={hari.pulang_kanal} />
						</div>
					{/if}
					{#if hari.menit_pulang_cepat > 0}
						<p class="text-xs font-medium text-amber-700">
							Pulang cepat {hari.menit_pulang_cepat} menit
						</p>
					{:else}
						<p class="text-xs text-slate-400">
							{hari.pulang_jam ? 'Tidak pulang cepat' : 'Belum check-out'}
						</p>
					{/if}
				</div>
			</div>

			{#if hari.sesi_strong.length > 0}
				<div class="space-y-2">
					<p class="text-[11px] font-semibold uppercase tracking-wide text-slate-500">
						Sesi Strong Point
					</p>
					<div class="divide-y divide-slate-100 rounded-lg border border-slate-200">
						{#each hari.sesi_strong as sesi}
							<div class="flex flex-wrap items-start justify-between gap-2 p-3 text-xs">
								<div>
									<p class="font-semibold text-slate-700">
										{labelSesi(sesi)} · {sesi.jam_mulai}–{sesi.jam_selesai}
									</p>
									<p class="text-slate-500">{sesi.strong_point_nama}</p>
								</div>
								<div class="text-right">
									{#if sesi.masuk_jam || sesi.pulang_jam}
										<p class="font-mono text-slate-700">
											{sesi.masuk_jam ?? '–'}–{sesi.pulang_jam ?? ''}
										</p>
									{:else}
										<p class="text-slate-400">Belum check-in</p>
									{/if}
									<div class="mt-1 flex flex-wrap justify-end gap-1">
										{#if sesi.tc}<Badge tone="red">TC</Badge>{/if}
										{#if sesi.tidak_absen}<Badge tone="slate">TA</Badge>{/if}
										{#if menitSesi(sesi)}
											<span class="text-[10px] font-medium text-amber-700"
												>{menitSesi(sesi)}</span
											>
										{/if}
									</div>
								</div>
							</div>
						{/each}
					</div>
				</div>
			{/if}

			{#if lat !== null && lng !== null}
				<div class="space-y-2">
					<p class="text-[11px] font-semibold uppercase tracking-wide text-slate-500">
						Lokasi absensi
					</p>
					<p class="text-xs text-slate-600">
						{memuatAlamat ? 'Mencari alamat…' : alamatMatriks ?? 'Alamat tidak ditemukan.'}
					</p>
					{#if bolehPeta}
						{#key titikPeta.map((t) => `${t.latitude},${t.longitude}`).join('|')}
							<PetaLokasi
								titik={titikPeta}
								label={`Lokasi ${orang.nama} · ${orang.satker_nama || satkerMap.get(orang.satker_id) || '-'}`}
							/>
						{/key}
					{/if}
				</div>
			{:else}
				<div
					class="rounded-lg border border-dashed border-slate-300 p-3 text-xs text-slate-500"
				>
					Lokasi tidak dicatat untuk status ini.
				</div>
			{/if}

			{#if fotoMasukMatriks || fotoPulangMatriks}
				<div class="grid gap-3 sm:grid-cols-2">
					{#if fotoMasukMatriks}
						<figure class="space-y-1">
							<img
								src={fotoMasukMatriks}
								alt="Foto check-in {orang.nama}"
								class="max-h-56 w-full rounded-lg object-contain ring-1 ring-slate-200"
							/>
							<figcaption class="text-[11px] text-slate-500">Foto check-in</figcaption>
						</figure>
					{/if}
					{#if fotoPulangMatriks}
						<figure class="space-y-1">
							<img
								src={fotoPulangMatriks}
								alt="Foto check-out {orang.nama}"
								class="max-h-56 w-full rounded-lg object-contain ring-1 ring-slate-200"
							/>
							<figcaption class="text-[11px] text-slate-500">Foto check-out</figcaption>
						</figure>
					{/if}
				</div>
			{/if}
		</div>
	{/if}
</Modal>

<Modal
	open={!!kategoriHarian}
	title={kategoriHarian?.label ?? 'Rekap Harian'}
	lebar="max-w-3xl"
	onclose={tutupKategoriHarian}
>
	{#if kategoriHarian}
		{@const tanggal = filter.harian.tanggal}
		<div class="space-y-3 text-sm">
			<div class="rounded-lg bg-slate-50 p-3">
				<p class="text-sm font-semibold text-slate-800">
					{kategoriHarian.label} · {tanggalSingkat(tanggal)}
				</p>
				<p class="text-xs text-slate-500">
					{kategoriHarian.keterangan} · {kategoriHarian.orang.length} personel
				</p>
				{#if kategoriHarian.id === 'jadwal_ph'}
					<p class="text-[11px] font-medium">
						<span class="text-emerald-700">Sudah PH {kategoriHarian.phSudah ?? 0}</span>
						<span class="text-slate-400"> · </span>
						<span class="text-rose-600">Belum PH {kategoriHarian.phBelum ?? 0}</span>
					</p>
				{/if}
			</div>
			{#if kategoriHarian.orang.length === 0}
				<p
					class="rounded-lg border border-dashed border-slate-300 p-4 text-center text-sm text-slate-500"
				>
					Tidak ada personel pada kategori ini.
				</p>
			{:else}
				<div
					class="max-h-[65vh] divide-y divide-slate-100 overflow-auto rounded-lg border border-slate-200"
				>
					{#each kategoriHarian.orang as orang (orang.personel_id)}
						{@const hari = orang.hari[tanggal]}
						{@const status = hari ? statusEfektif(hari) : null}
						<div class="flex flex-wrap items-start justify-between gap-3 p-3">
							<div class="min-w-0">
								{#if hari}
									<button
										type="button"
										class="text-left font-medium text-slate-800 hover:text-navy-700 hover:underline"
										onclick={() => bukaDetailHarian(orang)}
									>
										{orang.nama}
									</button>
								{:else}
									<p class="font-medium text-slate-800">{orang.nama}</p>
								{/if}
								<p class="text-[11px] text-slate-500">
									{orang.pangkat} · {orang.nrp}
								</p>
								<p class="text-[11px] text-slate-400">
									{orang.unit || orang.satker_nama}
								</p>
								<div class="mt-1 flex flex-wrap gap-1">
									{#if status}
										<Badge tone={nadaStatus(status)}>{labelStatusGabungan(status, hari?.alih_dari, hari?.lanjut_status)}</Badge>
									{/if}
									{#if hari?.tidak_absen}<Badge tone="slate">TA</Badge>{/if}
									{#if hari?.lepas_dinas}<Badge tone="green">Lepas Dinas</Badge>{/if}
									{#if hari?.tc}<Badge tone="red">TC</Badge>{/if}
									<FaceMatchBadge
										skor={hari?.face_match_skor ?? null}
										lulus={hari?.face_match_lulus ?? null}
										ringkas
										tampilKosong
									/>
									{#if hari?.jadwal_strong && status !== 'ph'}
										<Badge tone="blue">Jadwal PH</Badge>
									{/if}
								</div>
							</div>
							<div class="text-right text-[11px] text-slate-600">
								{#if hari}
									{#if hari.sesi_strong.length > 0}
										{#each hari.sesi_strong as sesi}
											<p class="font-mono">
												{labelSesi(sesi)} {waktuSesi(sesi)}
												{#if sesi.tc}
													<span class="font-semibold text-rose-600">TC</span>
												{/if}
												{#if sesi.tidak_absen}
													<span class="font-semibold text-slate-400">TA</span>
												{/if}
											</p>
										{/each}
									{:else if !hari.tidak_absen && !hari.lepas_dinas}
										<p class="font-mono">{waktuMatriks(hari)}</p>
									{/if}
									{#if hari.tidak_absen}
										<p class="text-slate-400">Tidak absen</p>
									{/if}
								{/if}
								<button
									type="button"
									class="mt-1 text-[11px] font-medium text-navy-700 hover:underline"
									onclick={() => bukaDetailHarian(orang)}
								>
									Detail
								</button>
							</div>
						</div>
					{/each}
				</div>
			{/if}
		</div>
	{/if}
</Modal>

<Modal
	open={!!kategoriRekap}
	title={kategoriRekap?.label ?? 'Ringkasan Rekap'}
	lebar="max-w-3xl"
	onclose={tutupKategoriRekap}
>
	{#if kategoriRekap}
		<div class="space-y-3 text-sm">
			<div class="rounded-lg bg-slate-50 p-3">
				<p class="text-sm font-semibold text-slate-800">
					{kategoriRekap.label} · {rekapRentang}
				</p>
				<p class="text-xs text-slate-500">
					{kategoriRekap.keterangan} · {orangKategoriRekap.length} personel
				</p>
				{#if kategoriRekap.id === 'telat' && totalMenitTelat > 0}
					<p class="text-[11px] font-medium text-amber-700">
						{formatJumlah(totalMenitTelat)} menit keterlambatan total
					</p>
				{/if}
			</div>
			{#if orangKategoriRekap.length === 0}
				<p
					class="rounded-lg border border-dashed border-slate-300 p-4 text-center text-sm text-slate-500"
				>
					Tidak ada personel pada kategori ini.
				</p>
			{:else}
				<div
					class="max-h-[65vh] divide-y divide-slate-100 overflow-auto rounded-lg border border-slate-200"
				>
					{#each orangKategoriRekap as row (row.personel_id)}
						<div class="flex flex-wrap items-start justify-between gap-3 p-3">
							<div class="min-w-0">
								<p class="font-medium text-slate-800">{row.nama}</p>
								<p class="text-[11px] text-slate-500">{row.pangkat} · {row.nrp}</p>
								<p class="text-[11px] text-slate-400">{row.unit ?? '-'}</p>
							</div>
							<div class="text-right">
								<p class="text-lg font-semibold text-slate-800">
									{formatJumlah(kategoriRekap.ambil(row))}
								</p>
								{#if kategoriRekap.id === 'telat' && row.menit_telat > 0}
									<p class="text-[11px] text-amber-700">
										{formatJumlah(row.menit_telat)} menit
									</p>
								{/if}
							</div>
						</div>
					{/each}
				</div>
			{/if}
		</div>
	{/if}
</Modal>
