import AVFoundation
import SwiftUI
import UIKit

struct StrongPointView: View {
    @EnvironmentObject private var environment: AppEnvironment

    let refreshToken: Int
    let onSelesai: () -> Void

    @State private var viewModel: StrongPointViewModel?
    @State private var tampilKamera = false
    @State private var permintaanLokasi = LocationPermissionRequester()

    init(
        refreshToken: Int = 0,
        onSelesai: @escaping () -> Void = {}
    ) {
        self.refreshToken = refreshToken
        self.onSelesai = onSelesai
    }

    var body: some View {
        Group {
            if let viewModel {
                StrongPointKonten(
                    viewModel: viewModel,
                    ambilLokasi: ambilLokasi,
                    bukaKamera: bukaKamera
                )
            } else {
                ProgressView("Menyiapkan strong point…")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(Warna.latar)
            }
        }
        .navigationTitle("Strong Point")
        .task {
            if viewModel == nil {
                viewModel = StrongPointViewModel(
                    strongPoint: environment.strongPointRepository,
                    queue: environment.strongPointQueue,
                    sekarang: { environment.serverClock.sekarang },
                    tanggalHariIni: { tanggalServer },
                    onSelesai: onSelesai
                )
            }
            await viewModel?.muat()
            await viewModel?.sinkronkanAntrean()
        }
        .onChange(of: refreshToken) { _ in
            Task {
                await viewModel?.muat()
            }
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

    private var tanggalServer: String {
        let tanggal = environment.serverClock.tanggalServer
        return tanggal.isEmpty ? WaktuWITA.tanggal(Date()) : tanggal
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
                    viewModel.galatFoto = "Izin kamera diperlukan untuk selfie strong point."
                }
            }
        default:
            viewModel.galatFoto = "Izin kamera ditolak. Buka Pengaturan untuk mengizinkan kamera."
        }
    }
}

// MARK: - Daftar sesi

private struct StrongPointKonten: View {
    @ObservedObject var viewModel: StrongPointViewModel
    let ambilLokasi: () -> Void
    let bukaKamera: () -> Void

    var body: some View {
        switch viewModel.halaman {
        case .daftar:
            StrongPointDaftarView(
                viewModel: viewModel,
                sinkronAntrean: {
                    Task {
                        await viewModel.sinkronkanAntrean()
                    }
                }
            )
        case .lokasi:
            StrongPointLokasiView(
                viewModel: viewModel,
                ambilLokasi: ambilLokasi
            )
        case .selfie:
            StrongPointSelfieView(
                viewModel: viewModel,
                bukaKamera: bukaKamera
            )
        case .selesai:
            StrongPointSelesaiView(viewModel: viewModel)
        }
    }
}

private struct StrongPointDaftarView: View {
    @ObservedObject var viewModel: StrongPointViewModel
    let sinkronAntrean: () -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Kartu {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("Strong Point")
                            .font(Tipografi.judul)
                            .foregroundStyle(Warna.tinta)
                        Text("Check-in dan check-out sesuai jadwal, lokasi, dan selfie.")
                            .font(Tipografi.badan)
                            .foregroundStyle(Warna.tintaLembut)
                    }
                }

                if let galat = viewModel.galat {
                    KotakPesan(galat, jenis: .galat)
                }

                if viewModel.offline {
                    KotakPesan(
                        "Sebagian data strong point tidak dapat dimuat. Periksa jaringan lalu muat ulang.",
                        jenis: .info
                    )
                }

                if viewModel.memuat && viewModel.jadwal.isEmpty {
                    ProgressView("Memuat jadwal strong point…")
                        .frame(maxWidth: .infinity)
                        .padding()
                }

                if !viewModel.antrean.isEmpty {
                    kartuAntrean
                }

                if let pesan = viewModel.pesanAntrean {
                    KotakPesan(pesan, jenis: .info)
                }

                if viewModel.sesiHariIni.isEmpty {
                    if !viewModel.memuat {
                        Kartu {
                            VStack(alignment: .leading, spacing: 8) {
                                Text("Tidak Ada Jadwal")
                                    .font(Tipografi.judulKecil)
                                    .foregroundStyle(Warna.tinta)
                                Text("Tidak ada jadwal strong point untuk Anda hari ini. Hubungi admin satker bila jadwal belum tersedia.")
                                    .font(Tipografi.badan)
                                    .foregroundStyle(Warna.tintaLembut)
                            }
                        }
                    }
                } else {
                    ForEach(viewModel.sesiHariIni) { sesi in
                        kartuSesi(sesi)
                    }
                }

                TombolKedua(teks: "Muat Ulang") {
                    Task {
                        await viewModel.muat()
                        await viewModel.sinkronkanAntrean()
                    }
                }

                Text("Antrean strong point disimpan di perangkat dan dikirim otomatis saat jaringan tersedia.")
                    .font(Tipografi.kecil)
                    .foregroundStyle(Warna.tintaLembut)
            }
            .padding(16)
        }
        .background(Warna.latar)
        .refreshable {
            await viewModel.muat()
        }
    }

    private func kartuSesi(_ sesi: SesiStrongPointHariIni) -> some View {
        Kartu {
            VStack(alignment: .leading, spacing: 10) {
                HStack(alignment: .top, spacing: 10) {
                    VStack(alignment: .leading, spacing: 3) {
                        Text("\(LabelAbsensi.sesi(sesi.jadwal.sesi)) · \(sesi.jadwal.jamMulai)–\(sesi.jadwal.jamSelesai)")
                            .font(Tipografi.label)
                            .foregroundStyle(Warna.tinta)
                        Text(sesi.titikNama)
                            .font(Tipografi.badan)
                            .foregroundStyle(Warna.tintaLembut)
                    }
                    Spacer(minLength: 0)
                    Text(sesi.labelStatus)
                        .font(Tipografi.kecil)
                        .fontWeight(.semibold)
                        .foregroundStyle(warnaStatus(sesi))
                        .padding(.horizontal, 8)
                        .padding(.vertical, 4)
                        .background(warnaStatus(sesi).opacity(0.12))
                        .clipShape(Capsule())
                }

                if let regu = sesi.jadwal.regu?.nilJikaKosong {
                    Text("Regu \(regu)")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                }
                if let peran = sesi.jadwal.peran?.nilJikaKosong {
                    Text("Peran: \(peran)")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                }
                if let catatan = sesi.jadwal.catatan?.nilJikaKosong {
                    Text(catatan)
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                }

                Divider()

                BarisInfo(
                    label: "Radius",
                    nilai: sesi.jadwal.sesuaiPenempatan
                        ? "Sesuai titik penempatan"
                        : "\(sesi.jadwal.radiusM) meter dari titik"
                )
                BarisInfo(
                    label: "Check-in",
                    nilai: teksCheckIn(sesi)
                )
                BarisInfo(
                    label: "Check-out",
                    nilai: teksCheckOut(sesi)
                )

                if sesi.menungguKirim {
                    KotakPesan(
                        "Sebagian data sesi ini menunggu dikirim ke server.",
                        jenis: .info
                    )
                }

                if sesi.bisaMasuk {
                    TombolUtama(teks: "Check-in Strong Point") {
                        viewModel.pilihSesi(sesi.jadwal, jenis: "masuk")
                    }
                } else if sesi.bisaPulang {
                    TombolCheckOut(teks: "Check-out Strong Point") {
                        viewModel.pilihSesi(sesi.jadwal, jenis: "pulang")
                    }
                } else if sesi.selesai {
                    KotakPesan(
                        "Sesi strong point ini sudah selesai.",
                        jenis: .sukses
                    )
                } else if let alasan = sesi.alasan {
                    Text(alasan)
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                }
            }
        }
    }

    private var kartuAntrean: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 10) {
                Text("Antrean Strong Point")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)
                Text("\(viewModel.antrean.count) absensi strong point menunggu dikirim.")
                    .font(Tipografi.badan)
                    .foregroundStyle(Warna.tintaLembut)
                ForEach(viewModel.antrean) { item in
                    HStack {
                        Text(item.jenis == "pulang" ? "Check-out" : "Check-in")
                            .font(Tipografi.kecil)
                        Spacer()
                        Text(jamAntrean(item))
                            .font(Tipografi.kecil)
                            .foregroundStyle(Warna.tintaLembut)
                    }
                }
                TombolKedua(teks: "Kirim Antrean Sekarang", aksi: sinkronAntrean)
            }
        }
    }

    private func jamAntrean(_ item: AbsensiPhAntrean) -> String {
        let nama = viewModel.jadwal
            .first { $0.id == item.jadwalPhId }?
            .strongPointNama
        let jam = WaktuWITA.jamDariISO(item.capturedAt) ?? "-"
        return [nama, jam].compactMap { $0 }.joined(separator: " · ")
    }

    private func teksCheckIn(_ sesi: SesiStrongPointHariIni) -> String {
        guard let jam = sesi.jamMasuk else {
            return "Belum check-in"
        }
        if sesi.menitTelat > 0 {
            return "\(jam) · telat \(sesi.menitTelat) menit"
        }
        return jam
    }

    private func teksCheckOut(_ sesi: SesiStrongPointHariIni) -> String {
        guard let jam = sesi.jamPulang else {
            return sesi.adaMasuk ? "Belum check-out" : "-"
        }
        if sesi.menitPulangCepat > 0 {
            return "\(jam) · pulang cepat \(sesi.menitPulangCepat) menit"
        }
        return jam
    }

    private func warnaStatus(_ sesi: SesiStrongPointHariIni) -> Color {
        if sesi.selesai {
            return Warna.sukses
        }
        if sesi.menungguKirim {
            return Warna.peringatan
        }
        if sesi.terbuka || sesi.bisaMasuk {
            return Warna.brand
        }
        return Warna.tintaLembut
    }
}

private struct TombolCheckOut: View {
    let teks: String
    let aksi: () -> Void

    var body: some View {
        Button(action: aksi) {
            Text(teks)
                .font(Tipografi.label)
                .fontWeight(.semibold)
                .frame(maxWidth: .infinity)
                .padding(.vertical, 14)
                .background(Warna.galat)
                .foregroundStyle(.white)
                .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
        }
        .buttonStyle(.plain)
    }
}

private extension String {
    var nilJikaKosong: String? {
        let bersih = trimmingCharacters(in: .whitespacesAndNewlines)
        return bersih.isEmpty ? nil : bersih
    }
}
