import Combine
import Foundation

/// Status dan aksi sesi yang mengatur layar root.
@MainActor
final class AppSession: ObservableObject {
    enum Status: Equatable {
        case memuat
        case belumLogin
        case harusGantiPassword
        case wizardIzin
        case siap
    }

    private static let kunciWizard = "wizard_izin_selesai"

    private let authRepository: AuthRepository
    private let sessionStore: SessionStore
    private let absensiQueue: AbsensiQueueService?
    private let strongPointQueue: StrongPointQueueService?
    private var sudahDipulihkan = false

    @Published private(set) var status: Status = .memuat
    @Published private(set) var pengguna: User?
    @Published private(set) var memuat = false
    @Published var galat: String?
    @Published var info: String?

    init(
        authRepository: AuthRepository,
        sessionStore: SessionStore,
        absensiQueue: AbsensiQueueService? = nil,
        strongPointQueue: StrongPointQueueService? = nil
    ) {
        self.authRepository = authRepository
        self.sessionStore = sessionStore
        self.absensiQueue = absensiQueue
        self.strongPointQueue = strongPointQueue
    }

    func restore() async {
        guard !sudahDipulihkan else { return }
        sudahDipulihkan = true
        status = .memuat
        galat = nil

        guard await sessionStore.accessToken() != nil else {
            pengguna = nil
            status = .belumLogin
            return
        }

        let tersimpan = await sessionStore.pengguna()
        pengguna = tersimpan

        do {
            let terbaru = try await authRepository.me()
            pengguna = terbaru
            tentukanStatus()
        } catch let error as ApiError {
            if error.statusCode == 401 {
                await sessionStore.clearSession()
                pengguna = nil
                status = .belumLogin
                return
            }
            if let tersimpan {
                pengguna = tersimpan
                tentukanStatus()
                galat = "Tidak dapat memperbarui profil. Menampilkan data tersimpan."
            } else {
                pengguna = nil
                status = .belumLogin
                galat = error.errorDescription
            }
        } catch {
            if let tersimpan {
                pengguna = tersimpan
                tentukanStatus()
                galat = "Tidak dapat memperbarui profil. Menampilkan data tersimpan."
            } else {
                pengguna = nil
                status = .belumLogin
                galat = error.localizedDescription
            }
        }
    }

    func login(nrp: String, password: String) async {
        let nrpBersih = nrp.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !nrpBersih.isEmpty, !password.isEmpty else {
            galat = "NRP dan password wajib diisi"
            return
        }

        memuat = true
        galat = nil
        info = nil
        defer { memuat = false }

        do {
            pengguna = try await authRepository.login(nrp: nrpBersih, password: password)
            tentukanStatus()
        } catch {
            galat = pesan(error)
        }
    }

    func selesaiWizard() {
        UserDefaults.standard.set(true, forKey: Self.kunciWizard)
        info = nil
        status = .siap
    }

    /// Menyamakan pengguna di UI setelah profil diperbarui dari layar Profil.
    func terapkanPengguna(_ pengguna: User) {
        self.pengguna = pengguna
    }

    func gantiPassword(lama: String, baru: String) async {
        memuat = true
        galat = nil
        info = nil
        defer { memuat = false }

        do {
            await PushNotificationManager.shared.hapusToken()
            try await authRepository.changePassword(
                oldPassword: lama,
                newPassword: baru
            )
            await absensiQueue?.kosongkan()
            await strongPointQueue?.kosongkan()
            pengguna = nil
            status = .belumLogin
            info = "Password berhasil diubah. Silakan login kembali."
        } catch {
            galat = pesan(error)
        }
    }

    func logout() async {
        memuat = true
        defer { memuat = false }
        await PushNotificationManager.shared.hapusToken()
        await authRepository.logout()
        await absensiQueue?.kosongkan()
        await strongPointQueue?.kosongkan()
        pengguna = nil
        status = .belumLogin
        info = nil
        galat = nil
    }

    func bersihkanPesan() {
        galat = nil
        info = nil
    }

    private func tentukanStatus() {
        guard let pengguna else {
            status = .belumLogin
            return
        }
        if pengguna.mustChangePassword {
            status = .harusGantiPassword
            return
        }
        if !UserDefaults.standard.bool(forKey: Self.kunciWizard) {
            status = .wizardIzin
            return
        }
        status = .siap
    }

    private func pesan(_ error: Error) -> String {
        if let api = error as? ApiError {
            return api.errorDescription ?? "Terjadi kesalahan"
        }
        return error.localizedDescription
    }
}
