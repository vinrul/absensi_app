import SwiftUI

struct ProfileChangePasswordView: View {
    @EnvironmentObject private var appSession: AppSession
    @Environment(\.dismiss) private var dismiss

    @State private var passwordLama = ""
    @State private var passwordBaru = ""
    @State private var konfirmasi = ""

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                Kartu {
                    VStack(alignment: .leading, spacing: 12) {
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
                        if let galat = appSession.galat {
                            KotakPesan(galat, jenis: .galat)
                        }

                        KotakPesan(
                            "Setelah password diubah, seluruh sesi dan antrean offline dicabut. Anda harus login kembali.",
                            jenis: .info
                        )

                        TombolUtama(
                            teks: "Simpan Password",
                            memuat: appSession.memuat,
                            aktif: bisaSimpan,
                            aksi: simpan
                        )
                    }
                }
            }
            .padding(16)
        }
        .scrollDismissesKeyboard(.interactively)
        .background(Warna.latar)
        .navigationTitle("Ganti Password")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .topBarLeading) {
                Button("Batal") { dismiss() }
            }
        }
        .onChange(of: passwordLama) { _ in
            appSession.galat = nil
        }
        .onChange(of: passwordBaru) { _ in
            appSession.galat = nil
        }
        .onChange(of: konfirmasi) { _ in
            appSession.galat = nil
        }
    }

    private var bisaSimpan: Bool {
        !passwordLama.isEmpty
            && !passwordBaru.isEmpty
            && passwordBaru == konfirmasi
            && passwordBaru != passwordLama
            && !appSession.memuat
    }

    private func simpan() {
        guard bisaSimpan else { return }
        Task {
            await appSession.gantiPassword(
                lama: passwordLama,
                baru: passwordBaru
            )
            if appSession.status == .belumLogin {
                dismiss()
            }
        }
    }
}
