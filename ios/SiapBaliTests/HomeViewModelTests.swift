import XCTest
@testable import SiapBali

@MainActor
final class HomeViewModelTests: XCTestCase {
    func testMuatMengisiHariIniDanKonteks() async throws {
        let provider = FakeAbsensiProvider(
            hariIni: .success(try Self.fixtureHariIni()),
            konteks: .success(try Self.fixtureKonteks())
        )
        var sinkronDipanggil = false
        let viewModel = HomeViewModel(absensi: provider) {
            sinkronDipanggil = true
        }

        await viewModel.muat()

        XCTAssertTrue(sinkronDipanggil)
        XCTAssertEqual(viewModel.hariIni?.tanggal, "2026-12-13")
        XCTAssertEqual(viewModel.hariIni?.masuk?.statusKehadiran, "dinas_kantor")
        XCTAssertEqual(viewModel.konteks?.aksi, "checkin")
        XCTAssertEqual(viewModel.konteks?.jadwalStrong.count, 1)
        XCTAssertEqual(
            viewModel.konteks?.jadwalStrong.first?.strongPointNama,
            "Pos Pantau Kuta"
        )
        XCTAssertNil(viewModel.galat)
        XCTAssertFalse(viewModel.offline)
    }

    func testGangguanJaringanMenandaiOffline() async {
        let provider = FakeAbsensiProvider(
            hariIni: .failure(ApiError.network("Tidak dapat terhubung")),
            konteks: .failure(ApiError.network("Tidak dapat terhubung"))
        )
        let viewModel = HomeViewModel(absensi: provider) {}

        await viewModel.muat()

        XCTAssertTrue(viewModel.offline)
        XCTAssertNotNil(viewModel.galat)
        XCTAssertNil(viewModel.hariIni)
        XCTAssertNil(viewModel.konteks)
    }

    func testSebagianDataGagalTetapMenampilkanYangBerhasil() async throws {
        let provider = FakeAbsensiProvider(
            hariIni: .success(try Self.fixtureHariIni()),
            konteks: .failure(ApiError.http(
                status: 500,
                code: "server",
                message: "Kesalahan server"
            ))
        )
        let viewModel = HomeViewModel(absensi: provider) {}

        await viewModel.muat()

        XCTAssertNotNil(viewModel.hariIni)
        XCTAssertNil(viewModel.konteks)
        XCTAssertNotNil(viewModel.galat)
        XCTAssertFalse(viewModel.offline)
    }

    // MARK: - Fixture

    private static func fixtureHariIni() throws -> AbsensiHariIni {
        let data = Data(
            """
            {
              "tanggal": "2026-12-13",
              "masuk": {
                "id": "a1",
                "tanggal": "2026-12-13",
                "jenis": "masuk",
                "status_kehadiran": "dinas_kantor",
                "jam": "07:12"
              },
              "pulang": null
            }
            """.utf8
        )
        return try JSONDecoder().decode(AbsensiHariIni.self, from: data)
    }

    private static func fixtureKonteks() throws -> KonteksAbsensi {
        let data = Data(
            """
            {
              "tanggal": "2026-12-13",
              "jam": "10:31",
              "aksi": "checkin",
              "jenis": "masuk",
              "status_terkunci": null,
              "catatan": null,
              "buka_kantor": "07:00",
              "tutup_kantor": "15:30",
              "ada_jadwal_strong": true,
              "ada_jadwal_strong_pagi": false,
              "strong_terbuka": false,
              "jadwal_strong": [
                {
                  "jadwal_ph_id": "jadwal-1",
                  "strong_point_nama": "Pos Pantau Kuta",
                  "latitude": -8.72,
                  "longitude": 115.17,
                  "radius_m": 20,
                  "jam_mulai": "16:00",
                  "jam_selesai": "18:00",
                  "sesi": "sore",
                  "sudah_masuk": false,
                  "sudah_pulang": false,
                  "bisa_masuk": true,
                  "bisa_pulang": false
                }
              ]
            }
            """.utf8
        )
        return try JSONDecoder().decode(KonteksAbsensi.self, from: data)
    }
}

private actor FakeAbsensiProvider: AbsensiProviding {
    private let hasilHariIni: Result<AbsensiHariIni, Error>
    private let hasilKonteks: Result<KonteksAbsensi, Error>

    init(
        hariIni: Result<AbsensiHariIni, Error>,
        konteks: Result<KonteksAbsensi, Error>
    ) {
        self.hasilHariIni = hariIni
        self.hasilKonteks = konteks
    }

    func hariIni() async throws -> AbsensiHariIni {
        try hasilHariIni.get()
    }

    func konteks() async throws -> KonteksAbsensi {
        try hasilKonteks.get()
    }

    func riwayat(dari: String, sampai: String) async throws -> [Absensi] {
        throw ApiError.http(status: 500, code: nil, message: "tidak dipakai")
    }

    func titikTerdekat(
        latitude: Double,
        longitude: Double,
        akurasi: Double
    ) async throws -> TitikTerdekatResponse {
        TitikTerdekatResponse()
    }

    func titikApelKode(_ kode: String) async throws -> TitikApel {
        throw ApiError.http(status: 404, code: nil, message: "tidak dipakai")
    }

    func kirim(_ request: AbsensiRequest) async throws -> AbsensiResponse {
        throw ApiError.http(status: 500, code: nil, message: "tidak dipakai")
    }
}
