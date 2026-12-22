import AVFoundation
import SwiftUI
import UIKit

struct AbsensiFlowView: View {
    @EnvironmentObject private var environment: AppEnvironment

    let onSelesai: () -> Void
    let onBukaStrong: () -> Void

    @State private var viewModel: AbsensiViewModel?
    @State private var tampilScanner = false
    @State private var tampilKamera = false
    @State private var kodeManual = ""
    @State private var apelManual = false
    @State private var permintaanLokasi = LocationPermissionRequester()

    var body: some View {
        Group {
            if let viewModel {
                AbsensiKonten(
                    viewModel: viewModel,
                    kodeManual: $kodeManual,
                    apelManual: $apelManual,
                    bukaScanner: bukaScanner,
                    bukaKamera: bukaKamera,
                    ambilLokasi: ambilLokasi
                )
            } else {
                ProgressView("Menyiapkan absensi…")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(Warna.latar)
            }
        }
        .navigationTitle("Absensi")
        .task {
            if viewModel == nil {
                viewModel = AbsensiViewModel(
                    absensi: environment.absensiRepository,
                    queue: environment.absensiQueue,
                    session: environment.sessionStore,
                    onSelesai: onSelesai,
                    onBukaStrong: onBukaStrong
                )
            }
            await viewModel?.muatKonteks()
        }
        .fullScreenCover(isPresented: $tampilScanner) {
            QrScannerView(
                onHasil: { isi in
                    tampilScanner = false
                    Task {
                        await viewModel?.prosesQr(isi)
                    }
                },
                onBatal: {
                    tampilScanner = false
                }
            )
        }
        .fullScreenCover(isPresented: $tampilKamera) {
            SelfieCameraView(
                onHasil: { hasil, liveness in
                    viewModel?.terimaSelfie(hasil, liveness: liveness)
                    tampilKamera = false
                },
                onBatal: {
                    tampilKamera = false
                }
            )
        }
    }

    private func ambilLokasi() {
        guard let viewModel else { return }
        Task {
            if viewModel.locationService.status == .notDetermined {
                _ = await permintaanLokasi.mintaWhenInUse()
            }
            await viewModel.ambilLokasi()
        }
    }

    private func bukaScanner() {
        guard let viewModel else { return }
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .authorized:
            tampilScanner = true
        case .notDetermined:
            Task { @MainActor in
                let diberikan = await AVCaptureDevice.requestAccess(for: .video)
                if diberikan {
                    tampilScanner = true
                } else {
                    viewModel.galatQr = "Izin kamera diperlukan untuk memindai QR."
                }
            }
        default:
            viewModel.galatQr = "Izin kamera ditolak. Buka Profil → Izin Aplikasi atau gunakan input kode manual."
        }
    }

    private func bukaKamera() {
        guard let viewModel else { return }
        switch AVCaptureDevice.authorizationStatus(for: .video) {
        case .authorized:
            tampilKamera = true
        case .notDetermined:
            Task { @MainActor in
                let diberikan = await AVCaptureDevice.requestAccess(for: .video)
                if diberikan {
                    tampilKamera = true
                } else {
                    viewModel.galatFoto = "Izin kamera diperlukan untuk selfie absensi."
                }
            }
        default:
            viewModel.galatFoto = "Izin kamera ditolak. Buka Pengaturan untuk mengizinkan kamera."
        }
    }
}

// MARK: - Beranda

private struct AbsensiKonten: View {
    @ObservedObject var viewModel: AbsensiViewModel
    @Binding var kodeManual: String
    @Binding var apelManual: Bool
    let bukaScanner: () -> Void
    let bukaKamera: () -> Void
    let ambilLokasi: () -> Void

    var body: some View {
        switch viewModel.halaman {
        case .beranda:
            AbsensiBeranda(
                viewModel: viewModel,
                mulai: {
                    Task {
                        await viewModel.mulai()
                    }
                },
                muatUlang: {
                    Task {
                        await viewModel.muatKonteks()
                    }
                }
            )
        case .status:
            AbsensiStatusView(viewModel: viewModel)
        case .piket:
            AbsensiPiketView(viewModel: viewModel)
        case .scan:
            AbsensiScanView(
                viewModel: viewModel,
                kodeManual: $kodeManual,
                apelManual: $apelManual,
                bukaScanner: bukaScanner
            )
        case .lokasi:
            AbsensiLokasiView(
                viewModel: viewModel,
                ambilLokasi: ambilLokasi
            )
        case .selfie:
            AbsensiSelfieView(
                viewModel: viewModel,
                bukaKamera: bukaKamera
            )
        case .selesai:
            AbsensiSelesaiView(viewModel: viewModel)
        }
    }
}

private struct AbsensiBeranda: View {
    @ObservedObject var viewModel: AbsensiViewModel
    let mulai: () -> Void
    let muatUlang: () -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Kartu {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("Absensi")
                            .font(Tipografi.judul)
                            .foregroundStyle(Warna.tinta)
                        Text("Pilih status, ambil lokasi, lalu kirim")
                            .font(Tipografi.badan)
                            .foregroundStyle(Warna.tintaLembut)
                    }
                }

                if let galat = viewModel.galat {
                    VStack(alignment: .leading, spacing: 8) {
                        KotakPesan(galat, jenis: .galat)
                        TombolKedua(teks: "Muat Ulang", aksi: muatUlang)
                    }
                }

                if viewModel.memuatKonteks && viewModel.konteks == nil {
                    ProgressView("Memeriksa status absensi…")
                        .frame(maxWidth: .infinity)
                        .padding()
                }

                if let konteks = viewModel.konteks {
                    Kartu {
                        VStack(alignment: .leading, spacing: 10) {
                            Text("Status Absensi")
                                .font(Tipografi.judulKecil)
                                .foregroundStyle(Warna.tinta)
                            Text(LabelAbsensi.ringkasanKonteks(konteks))
                                .font(Tipografi.badan)
                                .foregroundStyle(Warna.tintaLembut)

                            if let catatan = konteks.catatan, !catatan.isEmpty {
                                Text(catatan)
                                    .font(Tipografi.kecil)
                                    .foregroundStyle(Warna.tintaLembut)
                            }

                            if konteks.adaJadwalStrong {
                                Divider()
                                ForEach(konteks.jadwalStrong) { sesi in
                                    HStack {
                                        VStack(alignment: .leading, spacing: 2) {
                                            Text("\(LabelAbsensi.sesi(sesi.sesi)) · \(sesi.jamMulai)–\(sesi.jamSelesai)")
                                                .font(Tipografi.label)
                                                .foregroundStyle(Warna.tinta)
                                            Text(sesi.strongPointNama)
                                                .font(Tipografi.kecil)
                                                .foregroundStyle(Warna.tintaLembut)
                                        }
                                        Spacer()
                                        Text(statusSesi(sesi))
                                            .font(Tipografi.kecil)
                                            .foregroundStyle(
                                                sesi.sudahMasuk || sesi.sudahPulang
                                                    ? Warna.brand
                                                    : Warna.tintaLembut
                                            )
                                    }
                                }
                                TombolKedua(teks: "Buka Strong Point") {
                                    viewModel.bukaStrongPoint()
                                }
                            }
                        }
                    }
                }

                if viewModel.perluArahStrong {
                    Kartu {
                        VStack(alignment: .leading, spacing: 10) {
                            Text("Strong Point")
                                .font(Tipografi.judulKecil)
                                .foregroundStyle(Warna.tinta)
                            Text("Sesi strong point sedang berjalan. Check-in/out PH dilakukan melalui menu Strong Point.")
                                .font(Tipografi.badan)
                                .foregroundStyle(Warna.tintaLembut)
                            TombolUtama(teks: "Buka Strong Point") {
                                viewModel.bukaStrongPoint()
                            }
                        }
                    }
                } else if let konteks = viewModel.konteks {
                    Kartu {
                        VStack(alignment: .leading, spacing: 10) {
                            if konteks.aksi == "selesai" {
                                KotakPesan(
                                    "Absensi hari ini sudah lengkap. Scan berikutnya dapat dilakukan besok.",
                                    jenis: .sukses
                                )
                            } else {
                                Text(konteks.aksi == "checkout"
                                    ? "Check-out tidak perlu memilih status lagi."
                                    : "Status Dinas Kantor memerlukan QR titik dinas atau titik apel.")
                                    .font(Tipografi.kecil)
                                    .foregroundStyle(Warna.tintaLembut)

                                TombolUtama(
                                    teks: konteks.aksi == "checkout"
                                        ? "Check-out Sekarang"
                                        : "Mulai Absensi",
                                    memuat: viewModel.memuatKonteks,
                                    aksi: mulai
                                )
                            }
                        }
                    }
                }
            }
            .padding(16)
        }
        .background(Warna.latar)
    }

    private func statusSesi(_ sesi: KonteksStrong) -> String {
        if sesi.sudahPulang {
            return "Selesai"
        }
        if sesi.sudahMasuk {
            return "Sudah check-in"
        }
        if sesi.bisaMasuk {
            return "Siap check-in"
        }
        return "Di luar jendela"
    }
}

// MARK: - Status

private struct AbsensiStatusView: View {
    @ObservedObject var viewModel: AbsensiViewModel

    private let kolom = [
        GridItem(.flexible(), spacing: 10),
        GridItem(.flexible(), spacing: 10)
    ]

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                TombolKembali(judul: "Pilih Status Kehadiran") {
                    viewModel.kembali()
                }

                Text("Pilih status sebelum mengambil lokasi dan selfie.")
                    .font(Tipografi.badan)
                    .foregroundStyle(Warna.tintaLembut)

                LazyVGrid(columns: kolom, spacing: 10) {
                    ForEach(AbsensiViewModel.daftarStatus) { opsi in
                        let aktif = viewModel.opsiAktif(opsi.kode)
                        Button {
                            viewModel.pilihStatus(opsi.kode)
                        } label: {
                            VStack(alignment: .leading, spacing: 6) {
                                HStack(spacing: 6) {
                                    Image(systemName: opsi.ikon)
                                        .font(.system(size: 15))
                                    Text(opsi.label)
                                        .font(Tipografi.label)
                                        .fontWeight(.medium)
                                        .lineLimit(2)
                                }
                                .foregroundStyle(aktif ? Warna.tinta : Warna.tintaLembut)

                                Text(
                                    viewModel.alasanTidakAktif(opsi.kode)
                                        ?? opsi.keterangan
                                )
                                .font(Tipografi.kecil)
                                .foregroundStyle(
                                    aktif ? Warna.tintaLembut : Warna.galat
                                )
                                .lineLimit(3)
                            }
                            .frame(
                                maxWidth: .infinity,
                                minHeight: 86,
                                alignment: .topLeading
                            )
                            .padding(12)
                            .background(aktif ? Warna.kartu : Warna.garis.opacity(0.25))
                            .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
                            .overlay {
                                RoundedRectangle(cornerRadius: 14, style: .continuous)
                                    .stroke(
                                        aktif ? Warna.garis : Warna.garis.opacity(0.5),
                                        lineWidth: 1
                                    )
                            }
                        }
                        .buttonStyle(.plain)
                        .disabled(!aktif)
                    }
                }

                Kartu {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("PH / Strong Point")
                            .font(Tipografi.judulKecil)
                            .foregroundStyle(Warna.tinta)
                        Text("Check-in dan check-out PH dilakukan di menu Strong Point, bukan melalui alur absensi harian.")
                            .font(Tipografi.kecil)
                            .foregroundStyle(Warna.tintaLembut)
                        TombolKedua(teks: "Buka Strong Point") {
                            viewModel.bukaStrongPoint()
                        }
                    }
                }
            }
            .padding(16)
        }
        .background(Warna.latar)
    }
}

// MARK: - Piket

private struct AbsensiPiketView: View {
    @ObservedObject var viewModel: AbsensiViewModel

    private let kolom = [
        GridItem(.flexible(), spacing: 10),
        GridItem(.flexible(), spacing: 10)
    ]

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                TombolKembali(judul: "Pilih Jenis Piket") {
                    viewModel.kembali()
                }

                Text("Pilih durasi piket atau lepas dinas. Piket bebas cukup check-in tanpa kewajiban radius.")
                    .font(Tipografi.badan)
                    .foregroundStyle(Warna.tintaLembut)

                LazyVGrid(columns: kolom, spacing: 10) {
                    ForEach(AbsensiViewModel.daftarPiket) { opsi in
                        let aktif = viewModel.opsiAktif(
                            opsi.kode == "lepas_dinas" ? "lepas_dinas" : "piket"
                        )
                        Button {
                            viewModel.pilihPiket(opsi.kode)
                        } label: {
                            VStack(alignment: .leading, spacing: 6) {
                                HStack(spacing: 6) {
                                    Image(systemName: opsi.ikon)
                                        .font(.system(size: 15))
                                    Text(opsi.label)
                                        .font(Tipografi.label)
                                        .fontWeight(.medium)
                                        .lineLimit(2)
                                }
                                .foregroundStyle(aktif ? Warna.tinta : Warna.tintaLembut)

                                Text(opsi.keterangan)
                                    .font(Tipografi.kecil)
                                    .foregroundStyle(aktif ? Warna.tintaLembut : Warna.galat)
                                    .lineLimit(3)
                            }
                            .frame(
                                maxWidth: .infinity,
                                minHeight: 86,
                                alignment: .topLeading
                            )
                            .padding(12)
                            .background(aktif ? Warna.kartu : Warna.garis.opacity(0.25))
                            .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
                            .overlay {
                                RoundedRectangle(cornerRadius: 14, style: .continuous)
                                    .stroke(
                                        aktif ? Warna.garis : Warna.garis.opacity(0.5),
                                        lineWidth: 1
                                    )
                            }
                        }
                        .buttonStyle(.plain)
                        .disabled(!aktif)
                    }
                }
            }
            .padding(16)
        }
        .background(Warna.latar)
    }
}

// MARK: - Scan QR

private struct AbsensiScanView: View {
    @ObservedObject var viewModel: AbsensiViewModel
    @Binding var kodeManual: String
    @Binding var apelManual: Bool
    let bukaScanner: () -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                TombolKembali(
                    judul: viewModel.checkout
                        ? "Scan QR Check-out"
                        : "Scan QR Check-in"
                ) {
                    viewModel.kembali()
                }

                Kartu {
                    VStack(alignment: .leading, spacing: 10) {
                        Text(
                            viewModel.checkout
                                ? "Scan QR Titik Dinas"
                                : "Scan QR Titik Dinas / Apel"
                        )
                        .font(Tipografi.judulKecil)
                        .foregroundStyle(Warna.tinta)

                        Text(
                            viewModel.checkout
                                ? "Check-out wajib memakai QR titik dinas. QR titik apel hanya untuk check-in."
                                : "Pindai QR titik dinas atau QR titik apel, atau masukkan 12 karakter kode secara manual."
                        )
                        .font(Tipografi.badan)
                        .foregroundStyle(Warna.tintaLembut)

                        BarisInfo(label: "Kode QR", nilai: viewModel.kodeQr ?? "Belum dipindai")
                        if let jenis = viewModel.jenisQr {
                            BarisInfo(
                                label: "Jenis QR",
                                nilai: jenis == "apel" ? "Titik Apel" : "Titik Dinas"
                            )
                        }
                        if let titikApel = viewModel.titikApel {
                            BarisInfo(label: "Titik Apel", nilai: titikApel.nama)
                            BarisInfo(label: "Radius Apel", nilai: "\(titikApel.radiusM) meter")
                        } else if viewModel.apelOffline {
                            BarisInfo(label: "Titik Apel", nilai: "Diverifikasi saat terhubung")
                        }

                        if viewModel.mencariApel {
                            KotakPesan("Memeriksa QR titik apel…", jenis: .info)
                        }

                        if let galat = viewModel.galatQr {
                            KotakPesan(galat, jenis: .galat)
                        }

                        TombolKedua(
                            teks: viewModel.kodeQr == nil ? "Buka Kamera Scan" : "Scan Ulang",
                            aksi: bukaScanner
                        )
                    }
                }

                Kartu {
                    VStack(alignment: .leading, spacing: 10) {
                        Text("Input Manual")
                            .font(Tipografi.judulKecil)
                            .foregroundStyle(Warna.tinta)

                        Picker("Jenis kode", selection: $apelManual) {
                            Text("Titik Dinas").tag(false)
                            Text("Titik Apel").tag(true)
                        }
                        .pickerStyle(.segmented)

                        InputTeks(
                            label: "Kode 12 karakter",
                            teks: $kodeManual,
                            keyboard: .asciiCapable,
                            identifier: "absensi_kode_qr"
                        )

                        TombolKedua(teks: "Gunakan Kode") {
                            Task {
                                await viewModel.gunakanKodeManual(
                                    kodeManual,
                                    apel: apelManual
                                )
                            }
                        }
                        .disabled(viewModel.mencariApel)
                    }
                }

                if viewModel.bisaCheckoutLuar {
                    Kartu {
                        VStack(alignment: .leading, spacing: 8) {
                            Text("Check-out di Luar Kantor?")
                                .font(Tipografi.judulKecil)
                                .foregroundStyle(Warna.tinta)
                            Text("Jika Anda sudah meninggalkan kantor untuk tugas luar dan tidak dapat kembali ke kantor, check-out dapat dilakukan di luar radius tanpa scan QR. Status tetap Dinas Kantor.")
                                .font(Tipografi.kecil)
                                .foregroundStyle(Warna.tintaLembut)
                            TombolKedua(teks: "Check-out di Luar Kantor") {
                                viewModel.checkoutDiLuarKantor()
                            }
                        }
                    }
                }

                TombolUtama(
                    teks: "Lanjut ke Lokasi",
                    aktif: viewModel.kodeQr != nil && !viewModel.mencariApel,
                    aksi: {
                        viewModel.lanjutKeLokasi()
                    }
                )
            }
            .padding(16)
        }
        .background(Warna.latar)
    }
}

// MARK: - Lokasi

private struct AbsensiLokasiView: View {
    @ObservedObject var viewModel: AbsensiViewModel
    let ambilLokasi: () -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                TombolKembali(judul: "Validasi Lokasi (GPS)") {
                    viewModel.kembali()
                }

                Kartu {
                    VStack(alignment: .leading, spacing: 10) {
                        AttendanceMapView(
                            latitude: viewModel.lat,
                            longitude: viewModel.lng,
                            titik: viewModel.titikPeta
                        )

                        if viewModel.mengambilLokasi {
                            HStack(spacing: 8) {
                                ProgressView()
                                Text("Mengambil lokasi…")
                                    .font(Tipografi.kecil)
                                    .foregroundStyle(Warna.tintaLembut)
                            }
                        }

                        TombolKedua(
                            teks: viewModel.lat == nil
                                ? "Ambil Lokasi"
                                : "Perbarui Lokasi",
                            aktif: !viewModel.mengambilLokasi,
                            aksi: ambilLokasi
                        )
                    }
                }

                if let galat = viewModel.galatLokasi {
                    KotakPesan(galat, jenis: .galat)
                }

                if let lat = viewModel.lat, let lng = viewModel.lng {
                    kartuStatus(lat: lat, lng: lng)
                } else if !viewModel.butuhLokasi {
                    KotakPesan(
                        "Status Cuti/Izin/Sakit/Pendidikan/Lepas Dinas tidak mewajibkan lokasi.",
                        jenis: .info
                    )
                } else {
                    KotakPesan(
                        "Ambil lokasi terlebih dahulu untuk melanjutkan absensi.",
                        jenis: .info
                    )
                }

                if viewModel.perluScan,
                   viewModel.jenisQr == "titik",
                   viewModel.kodeQr != nil,
                   !viewModel.qrValid,
                   !viewModel.daftarKodeQr.isEmpty {
                    KotakPesan(
                        "QR yang dipindai bukan untuk titik dinas terdekat. Kembali lalu pindai QR yang terpasang di titik ini.",
                        jenis: .galat
                    )
                }

                if viewModel.bisaCheckoutLuar {
                    Kartu {
                        VStack(alignment: .leading, spacing: 8) {
                            Text("Check-out di Luar Kantor?")
                                .font(Tipografi.judulKecil)
                                .foregroundStyle(Warna.tinta)
                            Text("Jika Anda sudah meninggalkan kantor untuk tugas luar dan tidak dapat kembali ke kantor, check-out dapat dilakukan di luar radius tanpa scan QR. Status tetap Dinas Kantor.")
                                .font(Tipografi.kecil)
                                .foregroundStyle(Warna.tintaLembut)
                            TombolKedua(teks: "Check-out di Luar Kantor") {
                                viewModel.checkoutDiLuarKantor()
                            }
                        }
                    }
                }

                TombolUtama(
                    teks: "Lanjut ke Selfie",
                    aktif: viewModel.bolehLanjutLokasi,
                    aksi: {
                        viewModel.lanjutKeSelfie()
                    }
                )
            }
            .padding(16)
        }
        .background(Warna.latar)
        .task {
            if viewModel.butuhLokasi && viewModel.lat == nil && !viewModel.mengambilLokasi {
                ambilLokasi()
            }
        }
    }

    private func kartuStatus(lat: Double, lng: Double) -> some View {
        let warna = !viewModel.butuhRadius
            ? Warna.info
            : (viewModel.dalamRadius
                ? Warna.sukses
                : (viewModel.offlineLokasi ? Warna.peringatan : Warna.galat))
        let ikon = !viewModel.butuhRadius || viewModel.dalamRadius
            ? "checkmark.circle.fill"
            : "exclamationmark.triangle.fill"

        return VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                Image(systemName: ikon)
                    .foregroundStyle(warna)
                Text(judulLokasi)
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(warna)
            }

            Text(keteranganLokasi)
                .font(Tipografi.badan)
                .foregroundStyle(Warna.tintaLembut)

            BarisInfo(
                label: "Status",
                nilai: "\(viewModel.judulAksi) \(LabelAbsensi.status(viewModel.status, piketJenis: viewModel.piketJenis))"
            )
            if viewModel.perluScan {
                BarisInfo(label: "QR", nilai: viewModel.kodeQr ?? "Belum dipindai")
            }
            BarisInfo(
                label: "Koordinat",
                nilai: String(format: "%.6f, %.6f", lat, lng)
            )
            BarisInfo(
                label: "Jarak",
                nilai: viewModel.jarakTampil.map {
                    String(format: "%.0f meter", $0)
                } ?? "Menghitung…"
            )
            BarisInfo(
                label: "Akurasi",
                nilai: viewModel.akurasi.map {
                    String(format: "± %.0f meter", $0)
                } ?? "-"
            )
            if viewModel.perluScan {
                BarisInfo(
                    label: "Titik QR",
                    nilai: viewModel.titikQrCocok?.nama ?? "Validasi server"
                )
            }
        }
        .padding(14)
        .background(warna.opacity(0.08))
        .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
        .overlay {
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .stroke(warna.opacity(0.35), lineWidth: 1)
        }
    }

    private var judulLokasi: String {
        if !viewModel.butuhRadius {
            return "Lokasi Tercatat"
        }
        if viewModel.dalamRadius {
            return "Lokasi Terverifikasi"
        }
        if viewModel.offlineLokasi {
            return "Lokasi Belum Terverifikasi"
        }
        return "Di Luar Radius"
    }

    private var keteranganLokasi: String {
        if !viewModel.butuhRadius {
            return "Status ini tidak mewajibkan absensi di dalam radius kantor."
        }
        if viewModel.dalamRadius {
            return "Anda berada dalam radius \(viewModel.radiusTampil ?? 20) meter dari \(viewModel.namaTitik ?? "titik absensi")."
        }
        if viewModel.offlineLokasi {
            return "Server tidak terjangkau. Lokasi akan divalidasi saat absensi terkirim."
        }
        return "Absensi wajib di dalam radius \(viewModel.namaTitik ?? "titik absensi"). Dekati lokasi lalu perbarui."
    }
}

// MARK: - Selfie dan kirim

private struct AbsensiSelfieView: View {
    @ObservedObject var viewModel: AbsensiViewModel
    let bukaKamera: () -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                TombolKembali(
                    judul: viewModel.checkout
                        ? "Konfirmasi Check-out"
                        : "Konfirmasi Check-in"
                ) {
                    viewModel.kembali()
                }

                Kartu {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("Ringkasan")
                            .font(Tipografi.judulKecil)
                            .foregroundStyle(Warna.tinta)
                        BarisInfo(label: "Aksi", nilai: viewModel.judulAksi)
                        BarisInfo(
                            label: "Status",
                            nilai: LabelAbsensi.status(
                                viewModel.status,
                                piketJenis: viewModel.piketJenis
                            )
                        )
                        BarisInfo(
                            label: "Liveness",
                            nilai: viewModel.liveness?.lulus == true
                                ? "Terverifikasi (kedip + tengok)"
                                : "Belum"
                        )
                        if let nama = viewModel.namaTitik {
                            BarisInfo(label: "Titik", nilai: nama)
                        }
                        if viewModel.perluScan {
                            BarisInfo(
                                label: "QR",
                                nilai: viewModel.kodeQr ?? "Belum dipindai"
                            )
                        }
                        BarisInfo(
                            label: "Lokasi",
                            nilai: koordinat
                        )
                    }
                }

                Kartu {
                    VStack(alignment: .leading, spacing: 10) {
                        Text("Selfie")
                            .font(Tipografi.judulKecil)
                            .foregroundStyle(Warna.tinta)
                        Text(
                            viewModel.wajibSelfie
                                ? "Selfie wajib untuk status ini. Wajah diperiksa di perangkat."
                                : "Selfie opsional untuk status Cuti/Izin/Sakit."
                        )
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)

                        if let gambar = gambarSelfie {
                            Image(uiImage: gambar)
                                .resizable()
                                .scaledToFill()
                                .frame(maxWidth: .infinity)
                                .frame(height: 180)
                                .clipShape(RoundedRectangle(cornerRadius: 14))
                        }

                        Text(
                            viewModel.fotoBase64 == nil
                                ? "Belum ada selfie."
                                : "Selfie siap diunggah (±\(viewModel.ukuranFotoKb ?? 0) KB)."
                        )
                        .font(Tipografi.kecil)
                        .foregroundStyle(
                            viewModel.fotoBase64 == nil
                                ? Warna.tintaLembut
                                : Warna.sukses
                        )

                        if let galat = viewModel.galatFoto {
                            KotakPesan(galat, jenis: .galat)
                        }

                        TombolKedua(
                            teks: viewModel.fotoBase64 == nil
                                ? "Ambil Selfie"
                                : "Ganti Selfie",
                            aksi: bukaKamera
                        )

                        if viewModel.galatFoto != nil {
                            TombolKedua(teks: "Buka Pengaturan") {
                                bukaPengaturan()
                            }
                        }
                    }
                }

                if let galat = viewModel.galat {
                    KotakPesan(galat, jenis: .galat)
                }

                TombolUtama(
                    teks: "Kirim Absensi",
                    memuat: viewModel.mengirim,
                    aktif: viewModel.bolehKirim,
                    aksi: {
                        Task {
                            await viewModel.kirim()
                        }
                    }
                )

                Text("Bila jaringan terputus, absensi disimpan otomatis di perangkat dan dikirim saat koneksi tersedia.")
                    .font(Tipografi.kecil)
                    .foregroundStyle(Warna.tintaLembut)
            }
            .padding(16)
        }
        .background(Warna.latar)
    }

    private var koordinat: String {
        guard let lat = viewModel.lat, let lng = viewModel.lng else {
            return "Tidak dilampirkan"
        }
        return String(format: "%.6f, %.6f", lat, lng)
    }

    private var gambarSelfie: UIImage? {
        guard let base64 = viewModel.fotoBase64,
              let data = Data(base64Encoded: base64) else {
            return nil
        }
        return UIImage(data: data)
    }

    private func bukaPengaturan() {
        guard let url = URL(string: UIApplication.openSettingsURLString) else {
            return
        }
        UIApplication.shared.open(url)
    }
}

// MARK: - Selesai

private struct AbsensiSelesaiView: View {
    @ObservedObject var viewModel: AbsensiViewModel

    var body: some View {
        VStack(spacing: 18) {
            Image(systemName: "checkmark.circle.fill")
                .font(.system(size: 64))
                .foregroundStyle(Warna.sukses)
                .padding(.top, 40)

            Text("Absensi Selesai")
                .font(Tipografi.judul)
                .foregroundStyle(Warna.tinta)

            KotakPesan(
                viewModel.pesanSukses ?? "Absensi berhasil diproses.",
                jenis: .sukses
            )
            .padding(.horizontal, 24)

            TombolUtama(teks: "Kembali ke Beranda") {
                viewModel.reset()
                viewModel.selesai()
            }
            .padding(.horizontal, 24)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Warna.latar)
    }
}

// MARK: - Komponen kecil

private struct TombolKembali: View {
    let judul: String
    let aksi: () -> Void

    var body: some View {
        HStack(spacing: 6) {
            Button("‹ Kembali", action: aksi)
                .font(Tipografi.label)
                .foregroundStyle(Warna.brandTua)
                .buttonStyle(.plain)

            Text(judul)
                .font(Tipografi.judulKecil)
                .foregroundStyle(Warna.tinta)
            Spacer()
        }
    }
}
