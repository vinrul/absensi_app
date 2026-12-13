import SwiftUI

struct HistoryView: View {
    @Environment(AppEnvironment.self) private var environment

    @State private var viewModel: HistoryViewModel?
    @State private var dari = Date()
    @State private var sampai = Date()
    @State private var sudahSiap = false
    @State private var galatRentang: String?

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                kartuFilter

                if let galatRentang {
                    KotakPesan(galatRentang, jenis: .galat)
                }
                if let galat = viewModel?.galat {
                    KotakPesan(galat, jenis: .galat)
                }
                if viewModel?.offline == true {
                    KotakPesan(
                        "Sebagian data riwayat tidak dapat dimuat. Periksa jaringan lalu muat ulang.",
                        jenis: .info
                    )
                }

                if let viewModel {
                    kartuRingkasan(viewModel)
                    if viewModel.memuat && viewModel.harian.isEmpty {
                        ProgressView("Memuat riwayat…")
                            .frame(maxWidth: .infinity)
                            .padding()
                    } else if viewModel.harian.isEmpty {
                        Kartu {
                            VStack(alignment: .leading, spacing: 6) {
                                Text("Belum Ada Riwayat")
                                    .font(Tipografi.judulKecil)
                                    .foregroundStyle(Warna.tinta)
                                Text("Tidak ada absensi pada rentang tanggal ini.")
                                    .font(Tipografi.badan)
                                    .foregroundStyle(Warna.tintaLembut)
                            }
                        }
                    } else {
                        ForEach(viewModel.harian) { hari in
                            kartuHarian(hari)
                        }
                    }
                } else {
                    ProgressView("Menyiapkan riwayat…")
                        .frame(maxWidth: .infinity)
                        .padding()
                }
            }
            .padding(16)
        }
        .background(Warna.latar)
        .navigationTitle("Riwayat Absensi")
        .environment(\.locale, Locale(identifier: "id_ID"))
        .environment(\.timeZone, WaktuWITA.zona)
        .task {
            guard !sudahSiap else { return }
            if viewModel == nil {
                viewModel = HistoryViewModel(
                    absensi: environment.absensiRepository,
                    strongPoint: environment.strongPointRepository
                )
            }
            let acuan = waktuAcuan
            sampai = acuan
            dari = FormatTanggal.awalBulan(acuan)
            sudahSiap = true
            await muat()
        }
        .refreshable {
            await muat()
        }
    }

    private var kartuFilter: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 10) {
                Text("Rentang Tanggal")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)

                DatePicker("Dari", selection: $dari, displayedComponents: .date)
                    .font(Tipografi.badan)
                DatePicker("Sampai", selection: $sampai, displayedComponents: .date)
                    .font(Tipografi.badan)

                HStack(spacing: 8) {
                    TombolKedua(teks: "Bulan Ini") {
                        let acuan = waktuAcuan
                        dari = FormatTanggal.awalBulan(acuan)
                        sampai = acuan
                        Task { await muat() }
                    }
                    TombolKedua(teks: "Tampilkan") {
                        Task { await muat() }
                    }
                }
            }
        }
    }

    private func kartuRingkasan(_ viewModel: HistoryViewModel) -> some View {
        Kartu {
            HStack(alignment: .center) {
                VStack(alignment: .leading, spacing: 3) {
                    Text(FormatTanggal.rentang(
                        dari: FormatTanggal.queryString(dari),
                        sampai: FormatTanggal.queryString(sampai)
                    ))
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)
                    Text("\(viewModel.harian.count) tanggal memiliki catatan")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                }
                Spacer()
                if viewModel.memuat {
                    ProgressView()
                        .tint(Warna.brand)
                }
            }
        }
    }

    private func kartuHarian(_ hari: RiwayatHarian) -> some View {
        Kartu {
            VStack(alignment: .leading, spacing: 9) {
                Text(FormatTanggal.panjang(hari.tanggal))
                    .font(Tipografi.label)
                    .fontWeight(.semibold)
                    .foregroundStyle(Warna.tinta)

                ForEach(hari.status) { status in
                    VStack(alignment: .leading, spacing: 2) {
                        HStack(spacing: 6) {
                            Text(status.label)
                                .font(Tipografi.badan)
                                .foregroundStyle(Warna.tinta)
                            if status.viaApel {
                                Text("Apel")
                                    .font(Tipografi.kecil)
                                    .foregroundStyle(Warna.brandTua)
                                    .padding(.horizontal, 6)
                                    .padding(.vertical, 2)
                                    .background(Warna.brand.opacity(0.12))
                                    .clipShape(Capsule())
                            }
                        }
                        Text(
                            "Masuk: \(status.masuk.joined(separator: ", ").nilJikaKosong ?? "-")"
                                + "   ·   Pulang: \(status.pulang.joined(separator: ", ").nilJikaKosong ?? "-")"
                        )
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                    }
                }

                ForEach(hari.strong) { sesi in
                    VStack(alignment: .leading, spacing: 2) {
                        Text("Strong Point \(LabelAbsensi.sesi(sesi.sesi)) · \(sesi.jam) · \(sesi.titik)")
                            .font(Tipografi.badan)
                            .foregroundStyle(Warna.tinta)
                        Text(teksRealisasi(sesi))
                            .font(Tipografi.kecil)
                            .foregroundStyle(sesi.masuk == nil ? Warna.tintaLembut : Warna.brandTua)
                    }
                }

                if hari.status.isEmpty && hari.strong.isEmpty {
                    Text("Tidak ada catatan absensi.")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                }
            }
        }
    }

    private func teksRealisasi(_ sesi: SesiStrongRiwayat) -> String {
        guard let masuk = sesi.masuk else {
            return "Belum check-in"
        }
        var teks = "Masuk \(masuk)"
        if sesi.menitTelat > 0 {
            teks += " · telat \(sesi.menitTelat) menit"
        }
        if let pulang = sesi.pulang {
            teks += " · Pulang \(pulang)"
            if sesi.menitPulangCepat > 0 {
                teks += " · pulang cepat \(sesi.menitPulangCepat) menit"
            }
        } else {
            teks += " · belum check-out"
        }
        return teks
    }

    private var waktuAcuan: Date {
        environment.serverClock.tersinkron
            ? environment.serverClock.sekarang
            : Date()
    }

    private func muat() async {
        guard let viewModel else { return }
        let dariQuery = FormatTanggal.queryString(dari)
        let sampaiQuery = FormatTanggal.queryString(sampai)
        guard dariQuery <= sampaiQuery else {
            galatRentang = "Tanggal mulai harus sebelum atau sama dengan tanggal selesai."
            return
        }
        galatRentang = nil
        await viewModel.muat(dari: dariQuery, sampai: sampaiQuery)
    }
}

private extension String {
    var nilJikaKosong: String? {
        isEmpty ? nil : self
    }
}
