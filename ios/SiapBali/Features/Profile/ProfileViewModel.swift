import Combine
import Foundation
import UIKit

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

struct FotoWajahTampil: Identifiable, Sendable {
    let id: String
    let createdAt: String
    let gambar: UIImage?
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
    @Published private(set) var fotoWajah: [FotoWajahTampil] = []
    @Published private(set) var memuatFotoWajah = false
    @Published private(set) var memprosesWajah = false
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
        await muatFotoWajah()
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

    func muatFotoWajah() async {
        memuatFotoWajah = true
        defer { memuatFotoWajah = false }
        do {
            let daftar = try await auth.daftarFotoWajah()
            var hasil: [FotoWajahTampil] = []
            for item in daftar {
                let data = try? await auth.fotoWajahData(fotoUrl: item.fotoUrl)
                hasil.append(
                    FotoWajahTampil(
                        id: item.id,
                        createdAt: item.createdAt,
                        gambar: data.flatMap { UIImage(data: $0) }
                    )
                )
            }
            fotoWajah = hasil
        } catch {
            // Pertahankan daftar terakhir bila jaringan gagal.
        }
    }

    func unggahFotoWajah(_ daftar: [Data]) async {
        guard !daftar.isEmpty else { return }
        galat = nil
        info = nil
        if daftar.count > 10 {
            galat = "Maksimal 10 foto per unggahan."
            return
        }
        if fotoWajah.count + daftar.count > 20 {
            galat = "Maksimal 20 foto wajah per personel."
            return
        }
        memprosesWajah = true
        defer { memprosesWajah = false }

        let hasil = await Task.detached(priority: .userInitiated) {
            var siap: [Data] = []
            var dilewati = 0
            var pesanGagal: String?
            for mentah in daftar {
                guard let gambar = UIImage(data: mentah) else {
                    dilewati += 1
                    if pesanGagal == nil {
                        pesanGagal = FotoWajahError.bukanGambar.errorDescription
                    }
                    continue
                }
                do {
                    siap.append(try FotoWajahProcessor.proses(gambar))
                } catch {
                    dilewati += 1
                    if pesanGagal == nil {
                        pesanGagal = (error as? LocalizedError)?.errorDescription
                            ?? error.localizedDescription
                    }
                }
            }
            return (siap, dilewati, pesanGagal)
        }.value

        if hasil.0.isEmpty {
            galat = hasil.2 ?? FotoWajahError.wajahTidakTerdeteksi.errorDescription
            return
        }
        await kirimFotoWajah(hasil.0, dilewati: hasil.1)
    }

    /// Unggah foto wajah yang sudah dipotong (hasil kamera).
    func unggahFotoWajahSiap(_ daftar: [Data]) async {
        guard !daftar.isEmpty else { return }
        galat = nil
        info = nil
        if daftar.count > 10 {
            galat = "Maksimal 10 foto per unggahan."
            return
        }
        if fotoWajah.count + daftar.count > 20 {
            galat = "Maksimal 20 foto wajah per personel."
            return
        }
        await kirimFotoWajah(daftar, dilewati: 0)
    }

    private func kirimFotoWajah(_ daftar: [Data], dilewati: Int) async {
        memprosesWajah = true
        defer { memprosesWajah = false }
        do {
            var berkas: [BerkasFotoWajah] = []
            for (indeks, jpeg) in daftar.enumerated() {
                berkas.append(
                    BerkasFotoWajah(
                        data: jpeg,
                        nama: "foto-wajah-\(indeks + 1).jpg",
                        mime: "image/jpeg"
                    )
                )
            }
            _ = try await auth.unggahFotoWajah(berkas)
            await muatFotoWajah()
            if dilewati > 0 {
                info = "\(daftar.count) foto wajah berhasil diunggah. \(dilewati) foto dilewati karena wajah tidak terdeteksi."
            } else {
                info = "\(daftar.count) foto wajah berhasil diunggah."
            }
        } catch {
            galat = pesan(error)
        }
    }

    func hapusFotoWajah(_ id: String) async {
        galat = nil
        info = nil
        memprosesWajah = true
        defer { memprosesWajah = false }
        do {
            try await auth.hapusFotoWajah(id: id)
            await muatFotoWajah()
            info = "Foto wajah dihapus."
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
