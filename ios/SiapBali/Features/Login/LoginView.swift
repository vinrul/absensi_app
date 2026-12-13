import SwiftUI

struct LoginView: View {
    @Bindable var session: AppSession

    @State private var nrp = ""
    @State private var password = ""
    @FocusState private var fokus: Field?

    private enum Field {
        case nrp
        case password
    }

    var body: some View {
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
                .padding(.top, 40)

                Kartu {
                    VStack(alignment: .leading, spacing: 14) {
                        Text("Masuk")
                            .font(Tipografi.judulKecil)
                            .foregroundStyle(Warna.tinta)

                        InputTeks(
                            label: "NRP",
                            teks: $nrp,
                            keyboard: .numberPad,
                            identifier: "login_nrp"
                        )
                        .focused($fokus, equals: .nrp)

                        InputTeks(
                            label: "Password",
                            teks: $password,
                            aman: true,
                            identifier: "login_password"
                        )
                        .focused($fokus, equals: .password)
                        .onSubmit {
                            masuk()
                        }

                        if let info = session.info {
                            KotakPesan(info, jenis: .sukses)
                        }
                        if let galat = session.galat {
                            KotakPesan(galat, jenis: .galat)
                        }

                        TombolUtama(
                            teks: "Masuk",
                            memuat: session.memuat,
                            aktif: bisaMasuk,
                            aksi: masuk
                        )
                    }
                }

                Text("Akun dibuat oleh admin satker. Tidak ada pendaftaran mandiri.")
                    .font(Tipografi.kecil)
                    .foregroundStyle(Warna.tintaLembut)
                    .multilineTextAlignment(.center)
                    .padding(.horizontal, 24)
            }
            .padding(16)
        }
        .scrollDismissesKeyboard(.interactively)
        .background(Warna.latar)
        .toolbar {
            ToolbarItemGroup(placement: .keyboard) {
                Spacer()
                Button("Selesai") {
                    fokus = nil
                }
            }
        }
        .onChange(of: nrp) { _, _ in
            session.galat = nil
        }
        .onChange(of: password) { _, _ in
            session.galat = nil
        }
    }

    private var bisaMasuk: Bool {
        !nrp.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            && !password.isEmpty
            && !session.memuat
    }

    private func masuk() {
        guard bisaMasuk else { return }
        fokus = nil
        Task {
            await session.login(nrp: nrp, password: password)
        }
    }
}
