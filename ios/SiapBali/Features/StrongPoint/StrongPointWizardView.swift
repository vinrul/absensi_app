import SwiftUI
import UIKit

// MARK: - Lokasi

struct StrongPointLokasiView: View {
    @ObservedObject var viewModel: StrongPointViewModel
    let ambilLokasi: () -> Void

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                TombolKembaliStrong(judul: "\(viewModel.judulAksi) Strong Point") {
                    viewModel.kembali()
                }

                Text("Langkah 1 dari 2")
                    .font(Tipografi.kecil)
                    .foregroundStyle(Warna.tintaLembut)

                if let sesi = viewModel.sesiDipilih {
                    Kartu {
                        VStack(alignment: .leading, spacing: 6) {
                            Text("\(LabelAbsensi.sesi(sesi.sesi)) · \(sesi.jamMulai)–\(sesi.jamSelesai)")
                                .font(Tipografi.judulKecil)
                                .foregroundStyle(Warna.tinta)
                            Text(viewModel.namaTitik ?? sesi.strongPointNama)
                                .font(Tipografi.badan)
                                .foregroundStyle(Warna.tintaLembut)
                            if let regu = sesi.regu, !regu.isEmpty {
                                Text("Regu \(regu)")
                                    .font(Tipografi.kecil)
                                    .foregroundStyle(Warna.tintaLembut)
                            }
                            BarisInfo(label: "Aksi", nilai: viewModel.judulAksi)
                            BarisInfo(label: "Radius", nilai: viewModel.labelRadius ?? "-")
                        }
                    }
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
                            teks: viewModel.lat == nil ? "Ambil Lokasi" : "Perbarui Lokasi",
                            aktif: !viewModel.mengambilLokasi,
                            aksi: ambilLokasi
                        )
                    }
                }

                if let galat = viewModel.galatLokasi {
                    KotakPesan(galat, jenis: .galat)
                }

                if let lat = viewModel.lat, let lng = viewModel.lng {
                    kartuRadius(lat: lat, lng: lng)
                } else {
                    KotakPesan(
                        "Ambil lokasi terlebih dahulu untuk memvalidasi radius strong point.",
                        jenis: .info
                    )
                }

                if !viewModel.aksiMasihValid {
                    KotakPesan(
                        "Jendela check-in/check-out sudah berubah. Kembali ke daftar lalu muat ulang jadwal.",
                        jenis: .galat
                    )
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
            if viewModel.lat == nil && !viewModel.mengambilLokasi {
                ambilLokasi()
            }
        }
    }

    private func kartuRadius(lat: Double, lng: Double) -> some View {
        let warna = viewModel.dalamRadius ? Warna.sukses : Warna.galat
        return VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 8) {
                Image(systemName: viewModel.dalamRadius
                    ? "checkmark.circle.fill"
                    : "exclamationmark.triangle.fill")
                    .foregroundStyle(warna)
                Text(viewModel.dalamRadius ? "Lokasi Terverifikasi" : "Di Luar Radius")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(warna)
            }

            Text(keteranganRadius)
                .font(Tipografi.badan)
                .foregroundStyle(Warna.tintaLembut)

            BarisInfo(
                label: "Koordinat",
                nilai: String(format: "%.6f, %.6f", lat, lng)
            )
            BarisInfo(
                label: "Jarak",
                nilai: viewModel.jarakMeter.map {
                    String(format: "%.0f meter", $0)
                } ?? "-"
            )
            BarisInfo(
                label: "Akurasi",
                nilai: viewModel.akurasi.map {
                    String(format: "± %.0f meter", $0)
                } ?? "-"
            )
            BarisInfo(
                label: "Radius",
                nilai: viewModel.labelRadius ?? "-"
            )
        }
        .padding(14)
        .background(warna.opacity(0.08))
        .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
        .overlay {
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .stroke(warna.opacity(0.35), lineWidth: 1)
        }
    }

    private var keteranganRadius: String {
        guard let sesi = viewModel.sesiDipilih else {
            return "Pilih sesi strong point terlebih dahulu."
        }
        let nama = viewModel.namaTitik ?? sesi.strongPointNama
        let radius = viewModel.labelRadius ?? "-"
        if viewModel.dalamRadius {
            return "Anda berada dalam radius \(radius) dari \(nama), dengan toleransi akurasi GPS."
        }
        return "Anda berada di luar radius \(radius) dari \(nama). Dekati titik lalu perbarui lokasi."
    }
}

// MARK: - Selfie dan kirim

struct StrongPointSelfieView: View {
    @ObservedObject var viewModel: StrongPointViewModel
    let bukaKamera: () -> Void

    private let pilihanLanjut: [PilihanLanjutPh] = [
        PilihanLanjutPh(
            id: "selesai",
            label: "Selesai",
            keterangan: "Tidak melanjutkan dinas setelah strong point."
        ),
        PilihanLanjutPh(
            id: "dinas_kantor",
            label: "Lanjut Dinas Kantor",
            keterangan: "Tanpa check-in lagi; check-out di kantor di akhir hari."
        ),
        PilihanLanjutPh(
            id: "dinas_luar",
            label: "Lanjut Dinas Luar",
            keterangan: "Check-out strong point menjadi awal Dinas Luar; check-out di akhir tugas."
        )
    ]

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                TombolKembaliStrong(judul: "Konfirmasi \(viewModel.judulAksi)") {
                    viewModel.kembali()
                }

                Text("Langkah 2 dari 2")
                    .font(Tipografi.kecil)
                    .foregroundStyle(Warna.tintaLembut)

                if let sesi = viewModel.sesiDipilih {
                    Kartu {
                        VStack(alignment: .leading, spacing: 8) {
                            Text("Ringkasan")
                                .font(Tipografi.judulKecil)
                                .foregroundStyle(Warna.tinta)
                            BarisInfo(label: "Aksi", nilai: viewModel.judulAksi)
                            BarisInfo(
                                label: "Sesi",
                                nilai: "\(LabelAbsensi.sesi(sesi.sesi)) \(sesi.jamMulai)–\(sesi.jamSelesai)"
                            )
                            BarisInfo(label: "Titik", nilai: viewModel.namaTitik ?? sesi.strongPointNama)
                            BarisInfo(
                                label: "Lokasi",
                                nilai: koordinat
                            )
                            if let jarak = viewModel.jarakMeter {
                                BarisInfo(
                                    label: "Jarak",
                                    nilai: String(format: "%.0f meter", jarak)
                                )
                            }
                        }
                    }
                }

                if viewModel.bisaLanjut {
                    Kartu {
                        VStack(alignment: .leading, spacing: 8) {
                            Text("Lanjutan setelah Strong Point")
                                .font(Tipografi.judulKecil)
                                .foregroundStyle(Warna.tinta)
                            Text("Pilih kegiatan setelah check-out strong point pagi.")
                                .font(Tipografi.kecil)
                                .foregroundStyle(Warna.tintaLembut)
                            ForEach(pilihanLanjut) { opsi in
                                let terpilih = viewModel.lanjutStatus == opsi.id
                                Button {
                                    viewModel.pilihLanjut(opsi.id)
                                } label: {
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(opsi.label)
                                            .font(Tipografi.label)
                                            .foregroundStyle(Warna.tinta)
                                        Text(opsi.keterangan)
                                            .font(Tipografi.kecil)
                                            .foregroundStyle(Warna.tintaLembut)
                                    }
                                    .frame(maxWidth: .infinity, alignment: .leading)
                                    .padding(12)
                                    .background(terpilih ? Warna.brand.opacity(0.12) : Color.white)
                                    .overlay(
                                        RoundedRectangle(cornerRadius: 12)
                                            .stroke(
                                                terpilih ? Warna.brand : Warna.garis,
                                                lineWidth: terpilih ? 2 : 1
                                            )
                                    )
                                    .clipShape(RoundedRectangle(cornerRadius: 12))
                                }
                                .buttonStyle(.plain)
                            }
                        }
                    }
                }

                Kartu {
                    VStack(alignment: .leading, spacing: 10) {
                        Text("Selfie Wajib")
                            .font(Tipografi.judulKecil)
                            .foregroundStyle(Warna.tinta)
                        Text("Selfie wajib untuk check-in dan check-out strong point. Wajah diperiksa di perangkat dengan liveness (kedip + tengok), foto diperkecil otomatis.")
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

                        Text(teksSelfie)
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

                if !viewModel.aksiMasihValid {
                    KotakPesan(
                        "Jendela check-in/check-out sudah berubah. Kembali ke daftar lalu muat ulang jadwal.",
                        jenis: .galat
                    )
                }

                if let galat = viewModel.galat {
                    KotakPesan(galat, jenis: .galat)
                }

                TombolUtama(
                    teks: "Kirim Strong Point",
                    memuat: viewModel.mengirim,
                    aktif: viewModel.bolehKirim,
                    aksi: {
                        Task {
                            await viewModel.kirim()
                        }
                    }
                )

                Text("Bila jaringan terputus, data strong point disimpan otomatis di perangkat dan dikirim saat koneksi tersedia.")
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

    private var teksSelfie: String {
        guard viewModel.fotoBase64 != nil else { return "Belum ada selfie." }
        let ukuran = "Selfie siap diunggah (±\(viewModel.ukuranFotoKb ?? 0) KB)."
        if viewModel.liveness?.lulus == true {
            return "\(ukuran) Liveness terverifikasi (kedip + tengok)."
        }
        return ukuran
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

private struct PilihanLanjutPh: Identifiable {
    let id: String
    let label: String
    let keterangan: String
}

struct StrongPointSelesaiView: View {
    @ObservedObject var viewModel: StrongPointViewModel

    var body: some View {
        VStack(spacing: 18) {
            Image(systemName: "checkmark.circle.fill")
                .font(.system(size: 64))
                .foregroundStyle(Warna.sukses)
                .padding(.top, 40)

            Text("Strong Point Tercatat")
                .font(Tipografi.judul)
                .foregroundStyle(Warna.tinta)

            KotakPesan(
                viewModel.pesanSukses ?? "Strong point berhasil diproses.",
                jenis: .sukses
            )
            .padding(.horizontal, 24)

            TombolUtama(teks: "Kembali ke Daftar") {
                Task {
                    await viewModel.selesai()
                }
            }
            .padding(.horizontal, 24)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Warna.latar)
    }
}

// MARK: - Komponen

private struct TombolKembaliStrong: View {
    let judul: String
    let aksi: () -> Void

    var body: some View {
        HStack(spacing: 4) {
            Button(action: aksi) {
                HStack(spacing: 2) {
                    Image(systemName: "chevron.left")
                    Text("Kembali")
                }
                .font(Tipografi.kecil)
                .foregroundStyle(Warna.brandTua)
            }
            .buttonStyle(.plain)

            Spacer(minLength: 8)

            Text(judul)
                .font(Tipografi.label)
                .foregroundStyle(Warna.tinta)
                .lineLimit(1)
        }
    }
}
