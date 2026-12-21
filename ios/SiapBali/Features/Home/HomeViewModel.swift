import Combine
import Foundation

@MainActor
final class HomeViewModel: ObservableObject {
    private let absensi: any AbsensiProviding
    private let sinkronJam: () async -> Void

    @Published private(set) var hariIni: AbsensiHariIni?
    @Published private(set) var konteks: KonteksAbsensi?
    @Published private(set) var memuat = false
    @Published private(set) var galatHariIni: String?
    @Published private(set) var galatKonteks: String?
    @Published private(set) var offline = false

    init(
        absensi: any AbsensiProviding,
        sinkronJam: @escaping () async -> Void
    ) {
        self.absensi = absensi
        self.sinkronJam = sinkronJam
    }

    var galat: String? {
        galatHariIni ?? galatKonteks
    }

    func muat() async {
        guard !memuat else { return }
        memuat = true
        galatHariIni = nil
        galatKonteks = nil
        offline = false
        defer { memuat = false }

        await sinkronJam()

        do {
            hariIni = try await absensi.hariIni()
        } catch {
            galatHariIni = pesan(error)
            offline = offline || adalahGangguanJaringan(error)
        }

        do {
            konteks = try await absensi.konteks()
        } catch {
            galatKonteks = pesan(error)
            offline = offline || adalahGangguanJaringan(error)
        }
    }

    private func pesan(_ error: Error) -> String {
        if let api = error as? ApiError {
            return api.errorDescription ?? "Terjadi kesalahan"
        }
        return error.localizedDescription
    }

    private func adalahGangguanJaringan(_ error: Error) -> Bool {
        if let api = error as? ApiError, case .network = api {
            return true
        }
        return false
    }
}
