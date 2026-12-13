import Foundation

protocol StrongPointProviding: Sendable {
    func jadwalSaya(dari: String, sampai: String) async throws -> [JadwalPhSaya]
    func absensiSaya(dari: String, sampai: String) async throws -> [AbsensiPh]
    func kirim(_ request: AbsensiPhRequest) async throws -> AbsensiPh
}

/// Akses data jadwal, riwayat, dan absensi Strong Point.
actor StrongPointRepository: StrongPointProviding {
    private let api: ApiClient

    init(api: ApiClient) {
        self.api = api
    }

    func jadwalSaya(dari: String, sampai: String) async throws -> [JadwalPhSaya] {
        try await api.request(.phJadwalSaya(dari: dari, sampai: sampai))
    }

    func absensiSaya(dari: String, sampai: String) async throws -> [AbsensiPh] {
        try await api.request(.phAbsensiSaya(dari: dari, sampai: sampai))
    }

    func kirim(_ request: AbsensiPhRequest) async throws -> AbsensiPh {
        let body = try await api.encode(request)
        return try await api.request(.phAbsensi, body: body)
    }
}
