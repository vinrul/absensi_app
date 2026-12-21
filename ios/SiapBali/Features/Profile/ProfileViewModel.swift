import Combine
import Foundation

enum PangkatSemua {
    static let polri = [
        "BHARADA", "BHARATU", "BHARAKA", "ABRIPDA", "ABRIPTU", "ABRIPKA",
        "BRIPDA", "BRIPTU", "BRIGPOL", "BRIPKA", "AIPDA", "AIPTU",
        "IPDA", "IPTU", "AKP", "KOMPOL", "AKBP", "KOMBES POL",
        "BRIGJEN POL", "IRJEN POL", "KOMJEN POL", "JENDERAL POL"
    ]

    static let asn = [
        "JURU MUDA (I/A)", "JURU MUDA TINGKAT I (I/B)", "JURU (I/C)",
        "JURU TINGKAT I (I/D)", "PENGATUR MUDA (II/A)",
        "PENGATUR MUDA TINGKAT I (II/B)", "PENGATUR (II/C)",
        "PENGATUR TINGKAT I (II/D)", "PENATA MUDA (III/A)",
        "PENATA MUDA TINGKAT I (III/B)", "PENATA (III/C)",
        "PENATA TINGKAT I (III/D)", "PEMBINA (IV/A)",
        "PEMBINA TINGKAT I (IV/B)", "PEMBINA UTAMA MUDA (IV/C)",
        "PEMBINA UTAMA MADYA (IV/D)", "PEMBINA UTAMA (IV/E)"
    ]

    static let pppk = ["PPPK/III", "PPPK/V", "PPPK/VII", "PPPK/IX"]

    static let semua = polri + asn + pppk

    static func opsi(termasuk nilai: String) -> [String] {
        let bersih = nilai.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !bersih.isEmpty, !semua.contains(bersih) else {
            return semua
        }
        return [bersih] + semua
    }
}

@MainActor
final class ProfileViewModel: ObservableObject {
    private let auth: AuthRepository
    private let onPengguna: (User) -> Void

    @Published private(set) var pengguna: User
    @Published private(set) var memuat = false
    @Published private(set) var menyimpan = false
    @Published private(set) var mengunggah = false
    @Published private(set) var fotoVersi = UUID().uuidString
    @Published var galat: String?
    @Published var info: String?

    @Published var nama: String
    @Published var pangkat: String
    @Published var jabatan: String
    @Published var phone: String
    @Published var email: String

    init(
        auth: AuthRepository,
        pengguna: User,
        onPengguna: @escaping (User) -> Void = { _ in }
    ) {
        self.auth = auth
        self.pengguna = pengguna
        self.onPengguna = onPengguna
        self.nama = pengguna.nama
        self.pangkat = pengguna.pangkat
        self.jabatan = pengguna.jabatan
        self.phone = pengguna.phone ?? ""
        self.email = pengguna.email ?? ""
    }

    var opsiPangkat: [String] {
        PangkatSemua.opsi(termasuk: pangkat)
    }

    var berubah: Bool {
        nama.trimmingCharacters(in: .whitespacesAndNewlines) != pengguna.nama
            || pangkat.trimmingCharacters(in: .whitespacesAndNewlines) != pengguna.pangkat
            || jabatan.trimmingCharacters(in: .whitespacesAndNewlines) != pengguna.jabatan
            || phone.trimmingCharacters(in: .whitespacesAndNewlines) != (pengguna.phone ?? "")
            || email.trimmingCharacters(in: .whitespacesAndNewlines) != (pengguna.email ?? "")
    }

    var bolehSimpan: Bool {
        berubah && validasi() == nil && !menyimpan && !mengunggah
    }

    func muat() async {
        guard !memuat else { return }
        memuat = true
        defer { memuat = false }
        do {
            let terbaru = try await auth.me()
            terapkan(terbaru)
        } catch {
            info = "Menampilkan data tersimpan. Profil server belum dapat diperbarui."
        }
    }

    func simpan() async {
        if let pesanValidasi = validasi() {
            galat = pesanValidasi
            return
        }
        guard berubah else { return }

        menyimpan = true
        galat = nil
        info = nil
        defer { menyimpan = false }

        let namaBersih = nama.trimmingCharacters(in: .whitespacesAndNewlines)
        let pangkatBersih = pangkat.trimmingCharacters(in: .whitespacesAndNewlines)
        let jabatanBersih = jabatan.trimmingCharacters(in: .whitespacesAndNewlines)
        let phoneBersih = phone.trimmingCharacters(in: .whitespacesAndNewlines)
        let emailBersih = email.trimmingCharacters(in: .whitespacesAndNewlines)

        do {
            let terbaru = try await auth.updateProfile(
                UbahProfilRequest(
                    nama: namaBersih.isEmpty ? nil : namaBersih,
                    pangkat: pangkatBersih.isEmpty ? nil : pangkatBersih,
                    jabatan: jabatanBersih.isEmpty ? nil : jabatanBersih,
                    phone: phoneBersih.isEmpty ? nil : phoneBersih,
                    email: emailBersih.isEmpty ? nil : emailBersih
                )
            )
            terapkan(terbaru)
            info = "Profil berhasil diperbarui."
        } catch {
            galat = pesan(error)
        }
    }

    func unggahFoto(_ data: Data) async {
        mengunggah = true
        galat = nil
        info = nil
        defer { mengunggah = false }

        do {
            let jpeg = try FotoProfil.proses(data)
            let terbaru = try await auth.uploadFoto(data: jpeg)
            terapkan(terbaru)
            fotoVersi = UUID().uuidString
            info = "Foto profil berhasil diperbarui."
        } catch {
            galat = pesan(error)
        }
    }

    private func terapkan(_ terbaru: User) {
        pengguna = terbaru
        nama = terbaru.nama
        pangkat = terbaru.pangkat
        jabatan = terbaru.jabatan
        phone = terbaru.phone ?? ""
        email = terbaru.email ?? ""
        onPengguna(terbaru)
    }

    private func validasi() -> String? {
        let namaBersih = nama.trimmingCharacters(in: .whitespacesAndNewlines)
        if namaBersih.count < 3 {
            return "Nama minimal 3 karakter."
        }
        if namaBersih.count > 120 {
            return "Nama maksimal 120 karakter."
        }

        let jabatanBersih = jabatan.trimmingCharacters(in: .whitespacesAndNewlines)
        if !jabatanBersih.isEmpty && jabatanBersih.count < 3 {
            return "Jabatan minimal 3 karakter."
        }
        if jabatanBersih.count > 120 {
            return "Jabatan maksimal 120 karakter."
        }

        let phoneBersih = phone.trimmingCharacters(in: .whitespacesAndNewlines)
        if !phoneBersih.isEmpty {
            let diizinkan = CharacterSet(charactersIn: "0123456789+- ()")
            if phoneBersih.count > 30
                || !phoneBersih.unicodeScalars.allSatisfy({ diizinkan.contains($0) }) {
                return "Nomor telepon tidak valid."
            }
        }

        let emailBersih = email.trimmingCharacters(in: .whitespacesAndNewlines)
        if !emailBersih.isEmpty
            && (!emailBersih.contains("@") || emailBersih.count > 120) {
            return "Alamat email tidak valid."
        }

        return nil
    }

    private func pesan(_ error: Error) -> String {
        if let api = error as? ApiError {
            return api.errorDescription ?? "Terjadi kesalahan"
        }
        return error.localizedDescription
    }
}
