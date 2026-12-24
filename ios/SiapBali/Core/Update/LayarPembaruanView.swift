import SwiftUI

/// Layar blocking saat server menolak versi lama (HTTP 426) atau pemeriksaan
/// `/aplikasi/versi` menyatakan wajib update. Tidak ada tombol lanjut.
struct LayarPembaruanView: View {
    let info: InfoPembaruanWajib
    @Environment(\.openURL) private var openURL

    private var urlToko: URL? {
        let alamat = info.storeUrl?.trimmingCharacters(in: .whitespacesAndNewlines)
        if let alamat, !alamat.isEmpty, let url = URL(string: alamat) {
            return url
        }
        return URL(string: "https://apps.apple.com/id/app/id6846654876")
    }

    var body: some View {
        ZStack {
            Warna.latar.ignoresSafeArea()

            ScrollView {
                VStack(spacing: 20) {
                    VStack(spacing: 10) {
                        Image("Logo")
                            .resizable()
                            .scaledToFit()
                            .frame(width: 96, height: 110)

                        Text("SIAP Bali")
                            .font(Tipografi.judul)
                            .foregroundStyle(Warna.tinta)

                        Text("Sistem Informasi Absensi Parame Bali")
                            .font(Tipografi.kecil)
                            .foregroundStyle(Warna.tintaLembut)
                            .multilineTextAlignment(.center)
                    }
                    .padding(.top, 32)

                    Kartu {
                        VStack(alignment: .leading, spacing: 12) {
                            Text("Perbarui Aplikasi")
                                .font(Tipografi.judulKecil)
                                .foregroundStyle(Warna.tinta)

                            Text(
                                info.message.isEmpty
                                    ? "Versi aplikasi Anda sudah tidak didukung. Silakan perbarui SIAP Bali."
                                    : info.message
                            )
                            .font(Tipografi.kecil)
                            .foregroundStyle(Warna.tintaLembut)

                            if !info.minVersionName.isEmpty {
                                BarisInfo(label: "Versi minimum", nilai: info.minVersionName)
                            }

                            KotakPesan(
                                "Pembaruan dipasang melalui App Store. Setelah selesai, buka kembali aplikasi.",
                                jenis: .info
                            )
                        }
                    }

                    TombolUtama(teks: "Buka App Store") {
                        if let urlToko {
                            openURL(urlToko)
                        }
                    }

                    Text("Aplikasi tidak dapat dipakai sebelum diperbarui.")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 24)
                }
                .padding(16)
            }
        }
        .accessibilityIdentifier("layar_pembaruan")
    }
}
