import SwiftUI

struct OfflineQueueView: View {
    @EnvironmentObject private var environment: AppEnvironment

    @State private var antreanAbsensi: [AbsensiAntrean] = []
    @State private var antreanStrongPoint: [AbsensiPhAntrean] = []
    @State private var memuat = false
    @State private var memproses = false
    @State private var pesan: String?
    @State private var targetHapus: TargetHapus?
    @State private var tampilKonfirmasiHapus = false

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                Kartu {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("Antrean Offline")
                            .font(Tipografi.judul)
                            .foregroundStyle(Warna.tinta)
                        Text("Data tersimpan di perangkat sampai berhasil dikirim ke server.")
                            .font(Tipografi.badan)
                            .foregroundStyle(Warna.tintaLembut)
                    }
                }

                if let pesan {
                    KotakPesan(pesan, jenis: .info)
                }

                if memuat {
                    ProgressView("Memuat antrean…")
                        .frame(maxWidth: .infinity)
                        .padding()
                } else if antreanAbsensi.isEmpty && antreanStrongPoint.isEmpty {
                    Kartu {
                        VStack(alignment: .leading, spacing: 6) {
                            Text("Tidak Ada Antrean")
                                .font(Tipografi.judulKecil)
                                .foregroundStyle(Warna.tinta)
                            Text("Semua data absensi dan strong point sudah tersinkron.")
                                .font(Tipografi.badan)
                                .foregroundStyle(Warna.tintaLembut)
                        }
                    }
                } else {
                    if !antreanAbsensi.isEmpty {
                        kartuAbsensi
                    }
                    if !antreanStrongPoint.isEmpty {
                        kartuStrongPoint
                    }

                    TombolUtama(
                        teks: "Kirim Semua Antrean",
                        memuat: memproses,
                        aktif: !memproses,
                        aksi: sinkronkan
                    )
                }

                TombolKedua(teks: "Muat Ulang") {
                    Task { await muat() }
                }
            }
            .padding(16)
        }
        .background(Warna.latar)
        .navigationTitle("Antrean Offline")
        .task { await muat() }
        .refreshable { await muat() }
        .confirmationDialog(
            "Hapus data dari antrean?",
            isPresented: $tampilKonfirmasiHapus,
            titleVisibility: .visible
        ) {
            Button("Hapus", role: .destructive) {
                Task { await hapusTarget() }
            }
            Button("Batal", role: .cancel) {}
        } message: {
            Text("Data yang dihapus tidak akan dikirim ke server.")
        }
    }

    private var kartuAbsensi: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 10) {
                Text("Absensi Harian")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)

                ForEach(antreanAbsensi) { item in
                    VStack(alignment: .leading, spacing: 3) {
                        HStack {
                            Text(item.jenis == "pulang" ? "Check-out" : "Check-in")
                                .font(Tipografi.label)
                                .foregroundStyle(Warna.tinta)
                            Text(LabelAbsensi.status(item.statusKehadiran, piketJenis: item.piketJenis))
                                .font(Tipografi.kecil)
                                .foregroundStyle(Warna.tintaLembut)
                            Spacer()
                            Button("Hapus", role: .destructive) {
                                targetHapus = .absensi(item.clientUuid)
                                tampilKonfirmasiHapus = true
                            }
                            .font(Tipografi.kecil)
                        }
                        Text(
                            "\(tanggalDari(item.capturedAt)) · \(WaktuWITA.jamDariISO(item.capturedAt) ?? "-")"
                                + (item.fotoBase64 == nil ? "" : " · Ada foto")
                        )
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                        if let kode = item.kodeTitik {
                            Text("QR titik: \(kode)")
                                .font(Tipografi.kecil)
                                .foregroundStyle(Warna.tintaLembut)
                        }
                        if let kode = item.kodeApel {
                            Text("QR apel: \(kode)")
                                .font(Tipografi.kecil)
                                .foregroundStyle(Warna.tintaLembut)
                        }
                    }
                    .padding(.vertical, 4)
                }
            }
        }
    }

    private var kartuStrongPoint: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 10) {
                Text("Strong Point")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)

                ForEach(antreanStrongPoint) { item in
                    VStack(alignment: .leading, spacing: 3) {
                        HStack {
                            Text(item.jenis == "pulang" ? "Check-out" : "Check-in")
                                .font(Tipografi.label)
                                .foregroundStyle(Warna.tinta)
                            Spacer()
                            Button("Hapus", role: .destructive) {
                                targetHapus = .strongPoint(item.clientUuid)
                                tampilKonfirmasiHapus = true
                            }
                            .font(Tipografi.kecil)
                        }
                        Text(
                            "\(tanggalDari(item.capturedAt)) · \(WaktuWITA.jamDariISO(item.capturedAt) ?? "-")"
                                + (item.fotoBase64 == nil ? "" : " · Ada foto")
                        )
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                        Text("Jadwal \(item.jadwalPhId.prefix(8))")
                            .font(Tipografi.kecil)
                            .foregroundStyle(Warna.tintaLembut)
                    }
                    .padding(.vertical, 4)
                }
            }
        }
    }

    private func muat() async {
        memuat = true
        defer { memuat = false }
        antreanAbsensi = await environment.absensiQueue.daftar()
        antreanStrongPoint = await environment.strongPointQueue.daftar()
    }

    private func sinkronkan() {
        Task {
            memproses = true
            pesan = nil
            defer { memproses = false }

            let absensi = await environment.absensiQueue.sinkronkan()
            let strong = await environment.strongPointQueue.sinkronkan()
            await muat()

            let berhasil = absensi.berhasil + strong.berhasil
            let ditolak = absensi.ditolak + strong.ditolak
            if berhasil > 0 {
                pesan = "Terkirim \(berhasil) data."
                    + (ditolak > 0 ? " \(ditolak) ditolak server dan dihapus." : "")
            } else if ditolak > 0 {
                pesan = "\(ditolak) data ditolak server dan dihapus dari antrean."
            } else if !antreanAbsensi.isEmpty || !antreanStrongPoint.isEmpty {
                pesan = "Antrean belum dapat dikirim. Periksa jaringan lalu coba lagi."
            } else {
                pesan = "Tidak ada antrean yang perlu dikirim."
            }
        }
    }

    private func hapusTarget() async {
        guard let targetHapus else { return }
        switch targetHapus {
        case .absensi(let id):
            await environment.absensiQueue.hapus(id)
        case .strongPoint(let id):
            await environment.strongPointQueue.hapus(id)
        }
        self.targetHapus = nil
        await muat()
        pesan = "Data dihapus dari antrean."
    }

    private func tanggalDari(_ iso: String) -> String {
        guard let tanggal = WaktuWITA.dateDariISO(iso) else { return "-" }
        return FormatTanggal.pendek(WaktuWITA.tanggal(tanggal))
    }
}

private enum TargetHapus {
    case absensi(String)
    case strongPoint(String)
}
