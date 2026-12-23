<script lang="ts">
	import { onMount } from 'svelte';
	import { api, apiBlobUrl, ApiError } from '#lib/api/client';
	import { alamatDariKoordinat } from '#lib/geocode';
	import { bolehAksesPeta } from '#lib/stores/session.svelte';
	import type { AbsensiPh, RekapPhHarian } from '#lib/types';
	import Badge from './Badge.svelte';
	import FaceMatchBadge from './FaceMatchBadge.svelte';
	import KanalBadge from './KanalBadge.svelte';
	import Modal from './Modal.svelte';
	import PetaLokasi from './PetaLokasi.svelte';

	let {
		row,
		satkerNama = '',
		onclose
	}: {
		row: RekapPhHarian;
		satkerNama?: string;
		onclose?: () => void;
	} = $props();

	type TitikPeta = {
		latitude: number;
		longitude: number;
		label: string;
		jenis: 'masuk' | 'pulang';
	};

	const bolehPeta = $derived(bolehAksesPeta());

	let absensi = $state<AbsensiPh[]>([]);
	let memuat = $state(true);
	let error = $state<string | null>(null);
	let fotoMasuk = $state<string | null>(null);
	let fotoPulang = $state<string | null>(null);
	let alamat = $state<string | null>(null);
	let memuatAlamat = $state(false);

	const masuk = $derived(absensi.find((a) => a.jenis === 'masuk') ?? null);
	const pulang = $derived(absensi.find((a) => a.jenis === 'pulang') ?? null);

	const titik = $derived.by<TitikPeta[]>(() => {
		const hasil: TitikPeta[] = [];
		const latMasuk = masuk?.latitude ?? row.masuk_latitude;
		const lngMasuk = masuk?.longitude ?? row.masuk_longitude;
		if (latMasuk !== null && latMasuk !== undefined && lngMasuk !== null && lngMasuk !== undefined) {
			hasil.push({
				latitude: latMasuk,
				longitude: lngMasuk,
				label: `Check-in ${row.masuk_jam ?? ''}`.trim(),
				jenis: 'masuk'
			});
		}
		if (
			pulang?.latitude !== null &&
			pulang?.latitude !== undefined &&
			pulang?.longitude !== null &&
			pulang?.longitude !== undefined
		) {
			hasil.push({
				latitude: pulang.latitude,
				longitude: pulang.longitude,
				label: `Check-out ${row.pulang_jam ?? ''}`.trim(),
				jenis: 'pulang'
			});
		}
		return hasil;
	});

	const livenessGagal = $derived(
		masuk?.liveness_passed === false || pulang?.liveness_passed === false
	);
	const livenessLulus = $derived(
		!livenessGagal && (masuk?.liveness_passed === true || pulang?.liveness_passed === true)
	);
	const livenessSkor = $derived(masuk?.liveness_skor ?? pulang?.liveness_skor ?? null);
	const luarRadius = $derived(
		(masuk !== null && !masuk.dalam_radius) || (pulang !== null && !pulang.dalam_radius)
	);
	const isMock = $derived(
		masuk?.is_mock_suspect === true || pulang?.is_mock_suspect === true
	);
	const isOffline = $derived(masuk?.is_offline === true || pulang?.is_offline === true);
	const perluVerifikasi = $derived(
		masuk?.perlu_verifikasi === true || pulang?.perlu_verifikasi === true
	);
	const kanalMasuk = $derived(masuk?.kanal ?? row.masuk_kanal ?? null);
	const kanalPulang = $derived(pulang?.kanal ?? row.pulang_kanal ?? null);

	function tanggalPanjang(tanggal: string) {
		return new Date(`${tanggal}T00:00:00`).toLocaleDateString('id-ID', {
			weekday: 'long',
			day: '2-digit',
			month: 'long',
			year: 'numeric'
		});
	}

	function labelSesi(sesi: string | null) {
		if (sesi === 'pagi') return 'Pagi';
		if (sesi === 'sore') return 'Sore';
		return 'Sesi';
	}

	function formatMenit(nilai: number) {
		if (nilai <= 60) return `${nilai} mnt`;
		const jam = Math.floor(nilai / 60);
		const sisa = nilai % 60;
		return `${jam}:${String(sisa).padStart(2, '0')}`;
	}

	function ringkasLokasi(a: AbsensiPh | null): string | null {
		if (!a) return null;
		const bagian: string[] = [];
		if (a.jarak_m !== null) bagian.push(`Jarak ${Math.round(a.jarak_m)} m`);
		if (a.akurasi_m !== null) bagian.push(`Akurasi ${Math.round(a.akurasi_m)} m`);
		return bagian.length > 0 ? bagian.join(' · ') : null;
	}

	const lokasiMasuk = $derived(ringkasLokasi(masuk));
	const lokasiPulang = $derived(ringkasLokasi(pulang));

	onMount(() => {
		let dibatalkan = false;
		void (async () => {
			try {
				const data = await api<AbsensiPh[]>(`/ph/absensi/jadwal/${row.jadwal_ph_id}`);
				if (dibatalkan) return;
				const milik = data.filter((a) => a.personel_id === row.personel_id);
				absensi = milik;
				const masukData = milik.find((a) => a.jenis === 'masuk');
				const pulangData = milik.find((a) => a.jenis === 'pulang');

				const latAlamat =
					masukData?.latitude ?? row.masuk_latitude ?? pulangData?.latitude ?? null;
				const lngAlamat =
					masukData?.longitude ?? row.masuk_longitude ?? pulangData?.longitude ?? null;
				if (latAlamat !== null && lngAlamat !== null) {
					memuatAlamat = true;
					void alamatDariKoordinat(latAlamat, lngAlamat).then((hasil) => {
						if (!dibatalkan) {
							alamat = hasil;
							memuatAlamat = false;
						}
					});
				}

				if (masukData?.foto_url) {
					try {
						const url = await apiBlobUrl(masukData.foto_url);
						if (dibatalkan) URL.revokeObjectURL(url);
						else fotoMasuk = url;
					} catch {
						// abaikan foto yang gagal dimuat
					}
				}
				if (pulangData?.foto_url) {
					try {
						const url = await apiBlobUrl(pulangData.foto_url);
						if (dibatalkan) URL.revokeObjectURL(url);
						else fotoPulang = url;
					} catch {
						// abaikan foto yang gagal dimuat
					}
				}
			} catch (err) {
				if (!dibatalkan) {
					error =
						err instanceof ApiError
							? err.message
							: 'Gagal memuat detail absensi strong point';
				}
			} finally {
				if (!dibatalkan) memuat = false;
			}
		})();

		return () => {
			dibatalkan = true;
			if (fotoMasuk) URL.revokeObjectURL(fotoMasuk);
			if (fotoPulang) URL.revokeObjectURL(fotoPulang);
		};
	});
</script>

<Modal open={true} title="Detail Absensi Strong Point" lebar="max-w-4xl" {onclose}>
	<div class="space-y-4 text-sm">
		<div class="rounded-lg bg-slate-50 p-3">
			<div class="flex flex-wrap items-start justify-between gap-2">
				<div>
					<p class="font-semibold text-slate-800">{row.nama}</p>
					<p class="text-xs text-slate-500">{row.pangkat} · {row.nrp}</p>
					<p class="text-xs text-slate-500">{row.unit || satkerNama || '-'}</p>
				</div>
				<p class="text-xs font-medium text-slate-600">{tanggalPanjang(row.tanggal)}</p>
			</div>
			<p class="mt-2 text-xs text-slate-600">
				{labelSesi(row.sesi)} · {row.jam_mulai}–{row.jam_selesai} · {row.strong_point_nama}
				{#if row.regu}
					· Regu {row.regu}
				{/if}
			</p>
			<div class="mt-2 flex flex-wrap gap-1">
				{#if !row.masuk_jam}
					<Badge tone="red">TA · tidak melakukan strong point</Badge>
				{:else if !row.pulang_jam}
					<Badge tone="amber">TC · tanpa check-out</Badge>
				{:else}
					<Badge tone="green">Lengkap</Badge>
				{/if}
				{#if row.lanjut_status}
					<Badge tone="amber">
						Lanjut {row.lanjut_status === 'dinas_kantor' ? 'Dinas Kantor' : 'Dinas Luar'}
					</Badge>
				{/if}
				{#if livenessLulus}
					<Badge tone="green">
						Liveness lulus{livenessSkor !== null ? ` · ${livenessSkor.toFixed(2)}` : ''}
					</Badge>
				{:else if livenessGagal}
					<Badge tone="red">
						Liveness gagal{livenessSkor !== null ? ` · ${livenessSkor.toFixed(2)}` : ''}
					</Badge>
				{/if}
				<FaceMatchBadge skor={row.face_match_skor} lulus={row.face_match_lulus} tampilKosong />
				{#if luarRadius}<Badge tone="red">Di luar radius</Badge>{/if}
				{#if isMock}<Badge tone="red">Mock GPS</Badge>{/if}
				{#if isOffline}<Badge tone="amber">Offline</Badge>{/if}
				{#if perluVerifikasi}<Badge tone="amber">Perlu verifikasi</Badge>{/if}
			</div>
		</div>

		{#if error}
			<p class="rounded-lg border border-rose-200 bg-rose-50 p-3 text-xs text-rose-700">
				{error}
			</p>
		{:else if memuat}
			<p class="rounded-lg border border-slate-200 bg-slate-50 p-3 text-xs text-slate-500">
				Memuat detail…
			</p>
		{/if}

		<div class="grid gap-3 sm:grid-cols-2">
			<div class="rounded-lg border border-emerald-200 bg-emerald-50/50 p-3">
				<p class="text-[11px] font-semibold uppercase tracking-wide text-emerald-700">
					Check-in
				</p>
				<p class="mt-1 font-mono text-xl font-semibold text-slate-800">
					{row.masuk_jam ?? '-'}
				</p>
				{#if kanalMasuk}
					<div class="mt-1">
						<KanalBadge kanal={kanalMasuk} />
					</div>
				{/if}
				{#if row.menit_telat > 0}
					<p class="text-xs font-medium text-amber-700">
						Telat {formatMenit(row.menit_telat)}
					</p>
				{:else}
					<p class="text-xs text-slate-400">Tidak telat</p>
				{/if}
				{#if lokasiMasuk}
					<p class="mt-1 text-[11px] text-slate-500">{lokasiMasuk}</p>
				{/if}
			</div>
			<div class="rounded-lg border border-sky-200 bg-sky-50/50 p-3">
				<p class="text-[11px] font-semibold uppercase tracking-wide text-sky-700">
					Check-out
				</p>
				<p class="mt-1 font-mono text-xl font-semibold text-slate-800">
					{row.pulang_jam ?? '-'}
				</p>
				{#if kanalPulang}
					<div class="mt-1">
						<KanalBadge kanal={kanalPulang} />
					</div>
				{/if}
				{#if row.menit_pulang_cepat > 0}
					<p class="text-xs font-medium text-amber-700">
						Pulang cepat {formatMenit(row.menit_pulang_cepat)}
					</p>
				{:else}
					<p class="text-xs text-slate-400">
						{row.pulang_jam ? 'Tidak pulang cepat' : 'Belum check-out'}
					</p>
				{/if}
				{#if lokasiPulang}
					<p class="mt-1 text-[11px] text-slate-500">{lokasiPulang}</p>
				{/if}
			</div>
		</div>

		{#if titik.length > 0}
			<div class="space-y-2">
				<p class="text-[11px] font-semibold uppercase tracking-wide text-slate-500">
					Lokasi absensi
				</p>
				<p class="text-xs text-slate-600">
					{memuatAlamat ? 'Mencari alamat…' : alamat ?? 'Alamat tidak ditemukan.'}
				</p>
				{#if bolehPeta}
					{#key titik.map((t) => `${t.latitude},${t.longitude},${t.jenis}`).join('|')}
						<PetaLokasi {titik} label={`Lokasi ${row.nama} · ${row.strong_point_nama}`} />
					{/key}
				{/if}
			</div>
		{:else}
			<div
				class="rounded-lg border border-dashed border-slate-300 p-3 text-xs text-slate-500"
			>
				Lokasi tidak dicatat untuk sesi ini.
			</div>
		{/if}

		{#if fotoMasuk || fotoPulang}
			<div class="grid gap-3 sm:grid-cols-2">
				{#if fotoMasuk}
					<figure class="space-y-1">
						<img
							src={fotoMasuk}
							alt="Foto check-in {row.nama}"
							class="max-h-56 w-full rounded-lg object-contain ring-1 ring-slate-200"
						/>
						<figcaption class="text-[11px] text-slate-500">Foto check-in</figcaption>
					</figure>
				{/if}
				{#if fotoPulang}
					<figure class="space-y-1">
						<img
							src={fotoPulang}
							alt="Foto check-out {row.nama}"
							class="max-h-56 w-full rounded-lg object-contain ring-1 ring-slate-200"
						/>
						<figcaption class="text-[11px] text-slate-500">Foto check-out</figcaption>
					</figure>
				{/if}
			</div>
		{/if}
	</div>
</Modal>
