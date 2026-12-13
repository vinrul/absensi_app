import Foundation

protocol AbsensiProviding: Sendable {
    func hariIni() async throws -> AbsensiHariIni
    func konteks() async throws -> KonteksAbsensi
    func riwayat(dari: String, sampai: String) async throws -> [Absensi]
    func titikTerdekat(
        latitude: Double,
        longitude: Double,
        akurasi: Double
    ) async throws -> TitikTerdekatResponse
    func titikApelKode(_ kode: String) async throws -> TitikApel
    func kirim(_ request: AbsensiRequest) async throws -> AbsensiResponse
}

/// Akses data absensi untuk Beranda.
actor AbsensiRepository: AbsensiProviding {
    private let api: ApiClient

    init(api: ApiClient) {
        self.api = api
    }

    func hariIni() async throws -> AbsensiHariIni {
        try await api.request(.absensiHariIni)
    }

    func konteks() async throws -> KonteksAbsensi {
        try await api.request(.absensiKonteks)
    }

    func riwayat(dari: String, sampai: String) async throws -> [Absensi] {
        try await api.request(.absensiSaya(dari: dari, sampai: sampai))
    }

    func titikTerdekat(
        latitude: Double,
        longitude: Double,
        akurasi: Double
    ) async throws -> TitikTerdekatResponse {
        try await api.request(
            .absensiTitikTerdekat(
                latitude: latitude,
                longitude: longitude,
                akurasi: akurasi
            )
        )
    }

    func titikApelKode(_ kode: String) async throws -> TitikApel {
        try await api.request(.titikApelKode(kode: kode))
    }

    func kirim(_ request: AbsensiRequest) async throws -> AbsensiResponse {
        let body = try await api.encode(request)
        return try await api.request(.absensi, body: body)
    }
}
