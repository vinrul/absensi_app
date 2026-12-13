import SwiftUI

struct ChangePasswordView: View {
    @Bindable var session: AppSession

    @State private var passwordLama = ""
    @State private var passwordBaru = ""
    @State private var konfirmasi = ""

    var body: some View {
        ScrollView {
            VStack(spacing: 20) {
                VStack(spacing: 10) {
                    Image("Logo")
                        .resizable()
                        .scaledToFit()
                        .frame(width: 80, height: 92)

                    Text("Ganti Password")
                        .font(Tipografi.judul)
                        .foregroundStyle(Warna.tinta)

                    Text("Password awal harus diganti sebelum melanjutkan.")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                        .multilineTextAlignment(.center)
                }
                .padding(.top, 32)

                Kartu {
                    VStack(alignment: .leading, spacing: 14) {
                        InputTeks(
                            label: "Password lama",
                            teks: $passwordLama,
                            aman: true
                        )
                        InputTeks(
                            label: "Password baru",
                            teks: $passwordBaru,
                            aman: true
                        )
                        InputTeks(
                            label: "Ulangi password baru",
                            teks: $konfirmasi,
                            aman: true
                        )

                        if !konfirmasi.isEmpty && passwordBaru != konfirmasi {
                            KotakPesan(
                                "Konfirmasi password belum sama.",
                                jenis: .galat
                            )
                        }
                        if let galat = session.galat {
                            KotakPesan(galat, jenis: .galat)
                        }

                        KotakPesan(
                            "Setelah password diubah, seluruh sesi dicabut dan Anda harus login kembali.",
                            jenis: .info
                        )

                        TombolUtama(
                            teks: "Simpan Password",
                            memuat: session.memuat,
                            aktif: bisaSimpan,
                            aksi: simpan
                        )
                    }
                }

                TombolKedua(teks: "Keluar dari akun") {
                    Task {
                        await session.logout()
                    }
                }
            }
            .padding(16)
        }
        .scrollDismissesKeyboard(.interactively)
        .background(Warna.latar)
        .onChange(of: passwordLama) { _, _ in
            session.galat = nil
        }
        .onChange(of: passwordBaru) { _, _ in
            session.galat = nil
        }
        .onChange(of: konfirmasi) { _, _ in
            session.galat = nil
        }
    }

    private var bisaSimpan: Bool {
        !passwordLama.isEmpty
            && !passwordBaru.isEmpty
            && passwordBaru == konfirmasi
            && passwordBaru != passwordLama
            && !session.memuat
    }

    private func simpan() {
        guard bisaSimpan else { return }
        Task {
            await session.gantiPassword(
                lama: passwordLama,
                baru: passwordBaru
            )
        }
    }
}
