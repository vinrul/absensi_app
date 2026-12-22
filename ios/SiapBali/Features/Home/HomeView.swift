import SwiftUI

struct HomeView: View {
    @EnvironmentObject private var environment: AppEnvironment
    @EnvironmentObject private var appSession: AppSession

    let refreshToken: Int
    let onBukaAbsensi: () -> Void

    @State private var viewModel: HomeViewModel?
    @State private var konfirmasiKeluar = false
    @State private var jumlahAntrean = 0

    init(
        refreshToken: Int = 0,
        onBukaAbsensi: @escaping () -> Void = {}
    ) {
        self.refreshToken = refreshToken
        self.onBukaAbsensi = onBukaAbsensi
    }

    var body: some View {
        Group {
            if let viewModel {
                HomeContent(
                    viewModel: viewModel,
                    pengguna: appSession.pengguna,
                    clock: environment.serverClock,
                    jumlahAntrean: jumlahAntrean,
                    aksiAbsen: onBukaAbsensi,
                    sinkronAntrean: sinkronkanAntrean
                )
            } else {
                ProgressView("Memuat beranda…")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(Warna.latar)
            }
        }
        .navigationTitle("Beranda")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .principal) {
                HStack(spacing: 8) {
                    Image("Logo")
                        .resizable()
                        .scaledToFit()
                        .frame(width: 28, height: 32)
                        .accessibilityHidden(true)

                    Text("Beranda")
                        .font(.system(size: 17, weight: .semibold))
                }
                .accessibilityElement(children: .combine)
            }
            ToolbarItem(placement: .topBarTrailing) {
                NavigationLink {
                    ProfileView()
                } label: {
                    Image(systemName: "person.crop.circle")
                }
                .accessibilityLabel("Profil")
            }
            ToolbarItem(placement: .topBarTrailing) {
                Menu {
                    Button {
                        Task {
                            await viewModel?.muat()
                            jumlahAntrean = await hitungAntrean()
                        }
                    } label: {
                        Label("Muat ulang", systemImage: "arrow.clockwise")
                    }

                    Button(role: .destructive) {
                        konfirmasiKeluar = true
                    } label: {
                        Label("Keluar", systemImage: "rectangle.portrait.and.arrow.right")
                    }
                } label: {
                    Image(systemName: "ellipsis.circle")
                }
            }
        }
        .task {
            if viewModel == nil {
                viewModel = HomeViewModel(
                    absensi: environment.absensiRepository,
                    sinkronJam: {
                        await environment.serverClock.sinkron()
                    }
                )
            }
            await viewModel?.muat()
            jumlahAntrean = await hitungAntrean()
        }
        .onAppear {
            Task {
                jumlahAntrean = await hitungAntrean()
            }
        }
        .onChange(of: refreshToken) { _ in
            Task {
                await viewModel?.muat()
                jumlahAntrean = await hitungAntrean()
            }
        }
        .confirmationDialog(
            "Keluar dari akun?",
            isPresented: $konfirmasiKeluar,
            titleVisibility: .visible
        ) {
            Button("Keluar", role: .destructive) {
                Task {
                    await appSession.logout()
                }
            }
            Button("Batal", role: .cancel) {}
        } message: {
            Text("Antrean offline pada perangkat ini juga akan dihapus.")
        }
    }

    private func sinkronkanAntrean() {
        Task {
            _ = await environment.absensiQueue.sinkronkan()
            _ = await environment.strongPointQueue.sinkronkan()
            jumlahAntrean = await hitungAntrean()
            await viewModel?.muat()
        }
    }

    private func hitungAntrean() async -> Int {
        let absensi = await environment.absensiQueue.jumlah()
        let strongPoint = await environment.strongPointQueue.jumlah()
        return absensi + strongPoint
    }
}

private struct HomeContent: View {
    @ObservedObject var viewModel: HomeViewModel
    let pengguna: User?
    @ObservedObject var clock: ServerClock
    let jumlahAntrean: Int
    let aksiAbsen: () -> Void
    let sinkronAntrean: () -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                kartuSapaan
                kartuJamServer

                if let galat = viewModel.galat {
                    VStack(alignment: .leading, spacing: 8) {
                        KotakPesan(galat, jenis: .galat)
                        TombolKedua(teks: "Muat Ulang") {
                            Task {
                                await viewModel.muat()
                            }
                        }
                    }
                }

                if viewModel.offline {
                    KotakPesan(
                        "Sebagian data tidak dapat dimuat. Periksa jaringan lalu muat ulang.",
                        jenis: .info
                    )
                }

                kartuStatusHariIni
                kartuAksiAbsensi
                kartuStrongPoint
                NavigationLink {
                    HistoryView()
                } label: {
                    kartuRiwayat
                }
                .buttonStyle(.plain)
                if jumlahAntrean > 0 {
                    kartuAntrean
                }
            }
            .padding(16)
        }
        .background(Warna.latar)
        .refreshable {
            await viewModel.muat()
        }
        .overlay {
            if viewModel.memuat && viewModel.hariIni == nil && viewModel.konteks == nil {
                ProgressView()
                    .padding(20)
                    .background(.regularMaterial)
                    .clipShape(RoundedRectangle(cornerRadius: 16))
            }
        }
    }

    private var kartuSapaan: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 12) {
                HStack(alignment: .center, spacing: 12) {
                    fotoProfil

                    VStack(alignment: .leading, spacing: 3) {
                        Text("\(sapaan), \(nama)")
                            .font(Tipografi.judulKecil)
                            .foregroundStyle(Warna.tinta)
                        Text("\(pangkat) · \(jabatan)")
                            .font(Tipografi.kecil)
                            .foregroundStyle(Warna.tintaLembut)
                        Text(satker)
                            .font(Tipografi.kecil)
                            .foregroundStyle(Warna.tintaLembut)
                    }
                }

                HStack(spacing: 6) {
                    Image(systemName: "person.text.rectangle")
                        .font(.system(size: 12))
                    Text(peran)
                        .font(Tipografi.kecil)
                }
                .foregroundStyle(Warna.brandTua)
            }
        }
    }

    @ViewBuilder
    private var fotoProfil: some View {
        if let pengguna, pengguna.fotoUrl != nil {
            AuthenticatedImage(
                personelId: pengguna.id,
                versi: pengguna.fotoUrl ?? "",
                ukuran: 56
            )
        } else {
            ZStack {
                Circle()
                    .fill(Warna.brand.opacity(0.12))
                Image(systemName: "person.fill")
                    .font(.system(size: 22))
                    .foregroundStyle(Warna.brand)
            }
            .frame(width: 56, height: 56)
            .overlay {
                Circle().stroke(Warna.garis, lineWidth: 1)
            }
        }
    }

    private var kartuJamServer: some View {
        Kartu {
            HStack(alignment: .top, spacing: 12) {
                Image(systemName: "clock.fill")
                    .font(.system(size: 20))
                    .foregroundStyle(Warna.brand)

                VStack(alignment: .leading, spacing: 3) {
                    Text(clock.jamTampil)
                        .font(.system(size: 34, weight: .bold, design: .rounded))
                        .monospacedDigit()
                        .foregroundStyle(Warna.tinta)
                    Text("\(clock.tanggalTampil) · \(clock.zonaTampil)")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                    if !clock.tersinkron {
                        Text("Menghubungkan jam server…")
                            .font(Tipografi.kecil)
                            .foregroundStyle(Warna.peringatan)
                    }
                }

                Spacer(minLength: 0)

                #if DEBUG
                if clock.palsu {
                    Text("PALSU")
                        .font(Tipografi.kecil)
                        .fontWeight(.bold)
                        .padding(.horizontal, 8)
                        .padding(.vertical, 4)
                        .background(Warna.peringatan.opacity(0.15))
                        .foregroundStyle(Warna.peringatan)
                        .clipShape(Capsule())
                }
                #endif
            }
        }
    }

    private var kartuStatusHariIni: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 10) {
                Text("Status Hari Ini")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)

                if let hariIni = viewModel.hariIni {
                    if let masuk = hariIni.masuk {
                        BarisInfo(
                            label: "Masuk",
                            nilai: "\(masuk.jam) · \(LabelAbsensi.status(masuk.statusKehadiran, piketJenis: masuk.piketJenis))"
                        )
                    } else {
                        Text("Belum ada check-in.")
                            .font(Tipografi.badan)
                            .foregroundStyle(Warna.tintaLembut)
                    }

                    if let pulang = hariIni.pulang {
                        BarisInfo(
                            label: "Pulang",
                            nilai: "\(pulang.jam) · \(LabelAbsensi.status(pulang.statusKehadiran, piketJenis: pulang.piketJenis))"
                        )
                    }

                    if hariIni.masuk != nil && hariIni.pulang != nil {
                        KotakPesan(
                            "Absensi hari ini sudah lengkap.",
                            jenis: .sukses
                        )
                    }
                } else if viewModel.memuat {
                    Text("Memeriksa absensi hari ini…")
                        .font(Tipografi.badan)
                        .foregroundStyle(Warna.tintaLembut)
                } else {
                    Text("Data absensi hari ini belum tersedia.")
                        .font(Tipografi.badan)
                        .foregroundStyle(Warna.tintaLembut)
                }
            }
        }
    }

    private var kartuAksiAbsensi: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 10) {
                Text("Absensi")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)

                Text(LabelAbsensi.ringkasanKonteks(viewModel.konteks))
                    .font(Tipografi.badan)
                    .foregroundStyle(Warna.tintaLembut)

                if let konteks = viewModel.konteks {
                    switch konteks.aksi {
                    case "selesai":
                        KotakPesan(
                            "Absensi hari ini sudah lengkap. Scan berikutnya dapat dilakukan besok.",
                            jenis: .sukses
                        )
                    case "checkout":
                        TombolUtama(
                            teks: "Check-out Sekarang",
                            aksi: aksiAbsen
                        )
                    default:
                        TombolUtama(
                            teks: "Mulai Absensi",
                            aksi: aksiAbsen
                        )
                    }

                    Text("Buka tab Absensi untuk memulai alur lengkap.")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                } else if viewModel.memuat {
                    Text("Memuat konteks absensi…")
                        .font(Tipografi.badan)
                        .foregroundStyle(Warna.tintaLembut)
                } else {
                    Text("Konteks absensi belum tersedia.")
                        .font(Tipografi.badan)
                        .foregroundStyle(Warna.tintaLembut)
                }
            }
        }
    }

    private var kartuAntrean: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 10) {
                Text("Antrean Offline")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)
                Text("\(jumlahAntrean) data absensi/strong point menunggu dikirim ke server.")
                    .font(Tipografi.badan)
                    .foregroundStyle(Warna.tintaLembut)
                TombolKedua(teks: "Kirim Antrean Sekarang", aksi: sinkronAntrean)
                NavigationLink {
                    OfflineQueueView()
                } label: {
                    HStack(spacing: 6) {
                        Image(systemName: "tray.full")
                        Text("Kelola Antrean")
                            .font(Tipografi.kecil)
                        Spacer()
                        Image(systemName: "chevron.right")
                            .font(Tipografi.kecil)
                    }
                    .foregroundStyle(Warna.brandTua)
                }
                .buttonStyle(.plain)
            }
        }
    }

    private var kartuRiwayat: some View {
        Kartu {
            HStack(spacing: 10) {
                Image(systemName: "clock.arrow.circlepath")
                    .foregroundStyle(Warna.brand)
                VStack(alignment: .leading, spacing: 2) {
                    Text("Riwayat Absensi")
                        .font(Tipografi.label)
                        .foregroundStyle(Warna.tinta)
                    Text("Lihat absensi harian dan strong point per tanggal")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                }
                Spacer()
                Image(systemName: "chevron.right")
                    .font(Tipografi.kecil)
                    .foregroundStyle(Warna.tintaLembut)
            }
        }
    }

    private var kartuStrongPoint: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 10) {
                Text("Strong Point Hari Ini")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)

                if let jadwal = viewModel.konteks?.jadwalStrong, !jadwal.isEmpty {
                    ForEach(jadwal) { sesi in
                        VStack(alignment: .leading, spacing: 4) {
                            HStack {
                                Text("\(LabelAbsensi.sesi(sesi.sesi)) · \(sesi.jamMulai)–\(sesi.jamSelesai)")
                                    .font(Tipografi.label)
                                    .foregroundStyle(Warna.tinta)
                                Spacer()
                                Text(teksStatusSesi(sesi))
                                    .font(Tipografi.kecil)
                                    .foregroundStyle(warnaStatusSesi(sesi))
                            }
                            Text("\(sesi.strongPointNama) · radius \(sesi.radiusM) m")
                                .font(Tipografi.kecil)
                                .foregroundStyle(Warna.tintaLembut)
                        }
                        .padding(.vertical, 4)
                    }
                } else {
                    Text("Tidak ada jadwal strong point hari ini.")
                        .font(Tipografi.badan)
                        .foregroundStyle(Warna.tintaLembut)
                }
            }
        }
    }

    private var nama: String {
        pengguna?.nama ?? "-"
    }

    private var pangkat: String {
        pengguna?.pangkat ?? "-"
    }

    private var jabatan: String {
        pengguna?.jabatan ?? "-"
    }

    private var satker: String {
        pengguna?.satkerNama ?? "-"
    }

    private var peran: String {
        pengguna?.peranUtama ?? "Personel"
    }

    private var sapaan: String {
        let jam = Calendar.current.component(.hour, from: clock.sekarang)
        switch jam {
        case 4..<11:
            return "Selamat pagi"
        case 11..<15:
            return "Selamat siang"
        case 15..<19:
            return "Selamat sore"
        default:
            return "Selamat malam"
        }
    }

    private func teksStatusSesi(_ sesi: KonteksStrong) -> String {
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

    private func warnaStatusSesi(_ sesi: KonteksStrong) -> Color {
        if sesi.sudahPulang {
            return Warna.sukses
        }
        if sesi.sudahMasuk || sesi.bisaMasuk {
            return Warna.brand
        }
        return Warna.tintaLembut
    }
}
