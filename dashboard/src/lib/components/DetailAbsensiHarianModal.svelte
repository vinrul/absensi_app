<script lang="ts">
	import { onMount } from 'svelte';
	import { apiBlobUrl } from '#lib/api/client';
	import { alamatDariKoordinat } from '#lib/geocode';
	import { bolehAksesPeta } from '#lib/stores/session.svelte';
	import { LABEL_STATUS_KEHADIRAN } from '#lib/types';
	import type { AbsensiHarian, StatusKehadiran } from '#lib/types';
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
		row: AbsensiHarian;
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

	const status = $derived<StatusKehadiran | null>(
		row.lanjut_status ?? row.status_masuk ?? row.status_pulang
	);

	const labelStatus = $derived.by(() => {
		if (row.lanjut_status === 'dinas_kantor') return 'PH → DK';
		if (row.lanjut_status === 'dinas_luar') return 'PH → DL';
		if (row.alih_dari === 'dinas_kantor' && status === 'dinas_luar') return 'DK → DL';
		return status ? LABEL_STATUS_KEHADIRAN[status] : '—';
	});

	const nadaStatus = $derived.by<'green' | 'amber' | 'red' | 'blue' | 'slate'>(() => {
		if (!status) return 'slate';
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
	});

	const titik = $derived.by<TitikPeta[]>(() => {
		const hasil: TitikPeta[] = [];
		if (row.masuk_latitude !== null && row.masuk_longitude !== null) {
			hasil.push({
				latitude: row.masuk_latitude,
				longitude: row.masuk_longitude,
				label: `Check-in ${row.masuk_jam ?? ''}`.trim(),
				jenis: 'masuk'
			});
		}
		if (row.pulang_latitude !== null && row.pulang_longitude !== null) {
			hasil.push({
				latitude: row.pulang_latitude,
				longitude: row.pulang_longitude,
				label: `Check-out ${row.pulang_jam ?? ''}`.trim(),
				jenis: 'pulang'
			});
		}
		return hasil;
	});

	let fotoMasuk = $state<string | null>(null);
	let fotoPulang = $state<string | null>(null);
	let alamat = $state<string | null>(null);
	let memuatAlamat = $state(false);

	function tanggalPanjang(tanggal: string) {
		return new Date(`${tanggal}T00:00:00`).toLocaleDateString('id-ID', {
			weekday: 'long',
			day: '2-digit',
			month: 'long',
			year: 'numeric'
		});
	}

	onMount(() => {
		let dibatalkan = false;

		const lat = row.masuk_latitude ?? row.pulang_latitude;
		const lng = row.masuk_longitude ?? row.pulang_longitude;
		if (lat !== null && lng !== null) {
			memuatAlamat = true;
			void alamatDariKoordinat(lat, lng).then((hasil) => {
				if (!dibatalkan) {
					alamat = hasil;
					memuatAlamat = false;
				}
			});
		}

		void (async () => {
			const daftarFoto: [string | null, (url: string) => void][] = [
				[row.foto_masuk_url ?? row.foto_url, (url) => (fotoMasuk = url)],
				[row.foto_pulang_url, (url) => (fotoPulang = url)]
			];
			for (const [path, simpan] of daftarFoto) {
				if (!path) continue;
				try {
					const url = await apiBlobUrl(path);
					if (dibatalkan) URL.revokeObjectURL(url);
					else simpan(url);
				} catch {
					// abaikan foto yang gagal dimuat
				}
			}
		})();

		return () => {
			dibatalkan = true;
			if (fotoMasuk) URL.revokeObjectURL(fotoMasuk);
			if (fotoPulang) URL.revokeObjectURL(fotoPulang);
		};
	});
</script>

<Modal open={true} title="Detail Absensi" lebar="max-w-4xl" {onclose}>
	<div class="space-y-4 text-sm">
		<div class="rounded-lg bg-slate-50 p-3">
			<div class="flex flex-wrap items-start justify-between gap-2">
				<div>
					<p class="font-semibold text-slate-800">{row.personel_nama}</p>
					<p class="text-xs text-slate-500">{row.personel_pangkat} · {row.personel_nrp}</p>
					<p class="text-xs text-slate-500">{satkerNama || row.unit || '-'}</p>
				</div>
				<p class="text-xs font-medium text-slate-600">{tanggalPanjang(row.tanggal)}</p>
			</div>
			<div class="mt-2 flex flex-wrap gap-1">
				<Badge tone={nadaStatus}>{labelStatus}</Badge>
				{#if row.tugas_luar}
					<Badge tone="amber">Tugas Luar (check-out di luar kantor)</Badge>
				{/if}
				{#if row.via_apel}
					<Badge tone="blue">
						Apel{row.titik_apel_nama ? ` · ${row.titik_apel_nama}` : ''}
					</Badge>
				{/if}
				{#if row.ph_hadir}<Badge tone="blue">Jadwal Strong Point</Badge>{/if}
				{#if row.liveness_passed === true}
					<Badge tone="green">Liveness lulus</Badge>
				{:else if row.liveness_passed === false}
					<Badge tone="red">Liveness gagal</Badge>
				{/if}
				<FaceMatchBadge skor={row.face_match_skor} lulus={row.face_match_lulus} tampilKosong />
				{#if row.masuk_jam === null && row.pulang_jam}
					<Badge tone="red">TM · tanpa check-in</Badge>
				{/if}
				{#if row.masuk_jam !== null && row.pulang_jam === null}
					<Badge tone="red">TC · tanpa check-out</Badge>
				{/if}
				{#if row.luar_radius && !row.tugas_luar}
					<Badge tone="red">Di luar radius</Badge>
				{/if}
				{#if row.is_mock_suspect}<Badge tone="red">Mock GPS</Badge>{/if}
				{#if row.is_offline}<Badge tone="amber">Offline</Badge>{/if}
				{#if row.perlu_verifikasi}<Badge tone="amber">Perlu verifikasi</Badge>{/if}
			</div>
		</div>

		<div class="grid gap-3 sm:grid-cols-2">
			<div class="rounded-lg border border-emerald-200 bg-emerald-50/50 p-3">
				<p class="text-[11px] font-semibold uppercase tracking-wide text-emerald-700">
					Check-in
				</p>
				<p class="mt-1 font-mono text-xl font-semibold text-slate-800">
					{row.masuk_jam ?? '-'}
				</p>
				{#if row.masuk_kanal}
					<div class="mt-1">
						<KanalBadge kanal={row.masuk_kanal} />
					</div>
				{/if}
				{#if row.menit_telat > 0}
					<p class="text-xs font-medium text-amber-700">
						Telat {row.menit_telat} menit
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
					{row.pulang_jam ?? '-'}
				</p>
				{#if row.pulang_kanal}
					<div class="mt-1">
						<KanalBadge kanal={row.pulang_kanal} />
					</div>
				{/if}
				{#if row.menit_pulang_cepat > 0}
					<p class="text-xs font-medium text-amber-700">
						Pulang cepat {row.menit_pulang_cepat} menit
					</p>
				{:else}
					<p class="text-xs text-slate-400">
						{row.pulang_jam ? 'Tidak pulang cepat' : 'Belum check-out'}
					</p>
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
						<PetaLokasi {titik} label={`Lokasi ${row.personel_nama}`} />
					{/key}
				{/if}
			</div>
		{:else}
			<div
				class="rounded-lg border border-dashed border-slate-300 p-3 text-xs text-slate-500"
			>
				Lokasi tidak dicatat untuk absensi ini.
			</div>
		{/if}

		{#if fotoMasuk || fotoPulang}
			<div class="grid gap-3 sm:grid-cols-2">
				{#if fotoMasuk}
					<figure class="space-y-1">
						<img
							src={fotoMasuk}
							alt="Foto check-in {row.personel_nama}"
							class="max-h-56 w-full rounded-lg object-contain ring-1 ring-slate-200"
						/>
						<figcaption class="text-[11px] text-slate-500">Foto check-in</figcaption>
					</figure>
				{/if}
				{#if fotoPulang}
					<figure class="space-y-1">
						<img
							src={fotoPulang}
							alt="Foto check-out {row.personel_nama}"
							class="max-h-56 w-full rounded-lg object-contain ring-1 ring-slate-200"
						/>
						<figcaption class="text-[11px] text-slate-500">Foto check-out</figcaption>
					</figure>
				{/if}
			</div>
		{/if}
	</div>
</Modal>
