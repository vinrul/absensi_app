import XCTest
@testable import SiapBali

final class StrongPointQueueTests: XCTestCase {
    private var fileURL: URL!

    override func setUp() {
        super.setUp()
        StubURLProtocol.reset()
        fileURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("antrean-ph-\(UUID().uuidString).json")
    }

    override func tearDown() {
        StubURLProtocol.reset()
        try? FileManager.default.removeItem(at: fileURL)
        super.tearDown()
    }

    func testTambahDedupeDanPersisten() async {
        let store = StrongPointQueueStore(fileURL: fileURL)
        let request = request(uuid: "a")

        await store.tambah(AbsensiPhAntrean(request: request))
        await store.tambah(AbsensiPhAntrean(request: request))
        let jumlah = await store.jumlah()
        XCTAssertEqual(jumlah, 1)

        let storeBaru = StrongPointQueueStore(fileURL: fileURL)
        let daftar = await storeBaru.daftar()
        XCTAssertEqual(daftar.count, 1)
        XCTAssertEqual(daftar.first?.jadwalPhId, "jadwal-1")

        await storeBaru.hapus("a")
        let sisa = await storeBaru.jumlah()
        XCTAssertEqual(sisa, 0)
    }

    func testServiceHapusItemDariAntrean() async {
        let (service, _) = await buatLayanan()
        await service.tambah(request(uuid: "a"))
        await service.tambah(request(uuid: "b"))
        await service.hapus("a")

        let daftar = await service.daftar()
        XCTAssertEqual(daftar.map(\.clientUuid), ["b"])
    }

    func testSinkronMengirimDanMenghapusAntrean() async {
        let (service, _) = await buatLayanan()
        await service.tambah(request(uuid: "a"))
        await service.tambah(request(uuid: "b"))

        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/ph/absensi")
            XCTAssertEqual(request.httpMethod, "POST")
            let body = self.body(request)
            let teks = String(data: body, encoding: .utf8) ?? ""
            XCTAssertTrue(teks.contains("\"is_offline\":true"))
            XCTAssertTrue(teks.contains("\"liveness_passed\":true"))
            XCTAssertTrue(teks.contains("\"liveness_challenge\":\"kedip_tengok\""))
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: Data(
                    """
                    {
                      "id": "ph-1",
                      "jadwal_ph_id": "jadwal-1",
                      "jenis": "masuk",
                      "jam": "10:00",
                      "captured_at": "2026-12-13T02:00:00Z",
                      "dalam_radius": true
                    }
                    """.utf8
                )
            )
        }

        let hasil = await service.sinkronkan()
        XCTAssertEqual(hasil.berhasil, 2)
        XCTAssertEqual(hasil.ditolak, 0)
        let sisa = await service.jumlah()
        XCTAssertEqual(sisa, 0)
    }

    func testPenolakan4xxDihapusDariAntrean() async {
        let (service, _) = await buatLayanan()
        await service.tambah(request(uuid: "a"))

        StubURLProtocol.setHandler { _ in
            .init(
                statusCode: 422,
                headers: ["Content-Type": "application/json"],
                body: Data(
                    """
                    {"error":{"code":"unprocessable","message":"Di luar radius strong point"}}
                    """.utf8
                )
            )
        }

        let hasil = await service.sinkronkan()
        XCTAssertEqual(hasil.berhasil, 0)
        XCTAssertEqual(hasil.ditolak, 1)
        let sisa = await service.jumlah()
        XCTAssertEqual(sisa, 0)
    }

    func testGangguanServerMempertahankanAntrean() async {
        let (service, _) = await buatLayanan()
        await service.tambah(request(uuid: "a"))

        StubURLProtocol.setHandler { _ in
            .init(
                statusCode: 500,
                headers: ["Content-Type": "application/json"],
                body: Data("{}".utf8)
            )
        }

        let hasil = await service.sinkronkan()
        XCTAssertEqual(hasil.berhasil, 0)
        XCTAssertEqual(hasil.ditolak, 0)
        let sisa = await service.jumlah()
        XCTAssertEqual(sisa, 1)
    }

    func testUnauthorizedMempertahankanAntrean() async {
        let (service, _) = await buatLayanan()
        await service.tambah(request(uuid: "a"))

        StubURLProtocol.setHandler { request in
            let path = request.url?.path ?? ""
            if path.hasSuffix("/auth/refresh") {
                return .init(
                    statusCode: 401,
                    headers: ["Content-Type": "application/json"],
                    body: Data("{}".utf8)
                )
            }
            return .init(
                statusCode: 401,
                headers: ["Content-Type": "application/json"],
                body: Data("{}".utf8)
            )
        }

        let hasil = await service.sinkronkan()
        XCTAssertEqual(hasil.berhasil, 0)
        XCTAssertEqual(hasil.ditolak, 0)
        let sisa = await service.jumlah()
        XCTAssertEqual(sisa, 1)
    }

    func testRepositoryMemuatJadwalDanAbsensiDenganRentangTanggal() async {
        let (_, api) = await buatLayanan()
        let repository = StrongPointRepository(api: api)

        StubURLProtocol.setHandler { request in
            let path = request.url?.path ?? ""
            let query = request.url?.query ?? ""
            XCTAssertTrue(query.contains("dari=2026-12-13"))
            XCTAssertTrue(query.contains("sampai=2026-12-13"))

            if path.hasSuffix("/ph/jadwal/saya") {
                return .init(
                    statusCode: 200,
                    headers: ["Content-Type": "application/json"],
                    body: Data(
                        """
                        [{
                          "id": "jadwal-1",
                          "satker_id": "satker-1",
                          "strong_point_id": "titik-1",
                          "strong_point_nama": "Pos Pantau Kuta",
                          "latitude": -8.72,
                          "longitude": 115.17,
                          "radius_m": 20,
                          "tanggal": "2026-12-13",
                          "jam_mulai": "10:00",
                          "jam_selesai": "12:00",
                          "sesi": "pagi",
                          "regu": "A",
                          "peran": "Anggota"
                        }]
                        """.utf8
                    )
                )
            }

            XCTAssertTrue(path.hasSuffix("/ph/absensi/saya"))
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: Data(
                    """
                    [{
                      "id": "ph-1",
                      "jadwal_ph_id": "jadwal-1",
                      "jenis": "masuk",
                      "jam": "10:05",
                      "captured_at": "2026-12-13T02:05:00Z",
                      "dalam_radius": true
                    }]
                    """.utf8
                )
            )
        }

        let jadwal = try! await repository.jadwalSaya(dari: "2026-12-13", sampai: "2026-12-13")
        let absensi = try! await repository.absensiSaya(dari: "2026-12-13", sampai: "2026-12-13")
        XCTAssertEqual(jadwal.first?.strongPointNama, "Pos Pantau Kuta")
        XCTAssertEqual(jadwal.first?.radiusM, 20)
        XCTAssertEqual(absensi.first?.jadwalPhId, "jadwal-1")
    }

    // MARK: - Helper

    private func buatLayanan() async -> (StrongPointQueueService, ApiClient) {
        let keychain = FakeKeychain()
        let session = SessionStore(keychain: keychain)
        await session.simpanLogin(
            accessToken: "akses-1",
            refreshToken: "segar-1",
            user: User(id: "u1", nama: "Budi")
        )
        let konfigurasi = URLSessionConfiguration.ephemeral
        konfigurasi.protocolClasses = [StubURLProtocol.self]
        let urlSession = URLSession(configuration: konfigurasi)
        let api = ApiClient(
            baseURL: URL(string: "https://example.test/api/v1/")!,
            session: session,
            urlSession: urlSession
        )
        let service = StrongPointQueueService(
            api: api,
            store: StrongPointQueueStore(fileURL: fileURL)
        )
        return (service, api)
    }

    private func request(uuid: String) -> AbsensiPhRequest {
        AbsensiPhRequest(
            clientUuid: uuid,
            jadwalPhId: "jadwal-1",
            jenis: "masuk",
            capturedAt: "2026-12-13T02:00:00Z",
            latitude: -8.65,
            longitude: 115.22,
            akurasiM: 5,
            isMockSuspect: false,
            isOffline: false,
            fotoBase64: "abc",
            lanjutStatus: nil,
            livenessPassed: true,
            livenessChallenge: "kedip_tengok",
            livenessSkor: 1.0
        )
    }

    private func body(_ request: URLRequest) -> Data {
        if let data = request.httpBody {
            return data
        }
        guard let stream = request.httpBodyStream else {
            return Data()
        }

        stream.open()
        defer { stream.close() }

        var data = Data()
        let ukuran = 4_096
        let buffer = UnsafeMutablePointer<UInt8>.allocate(capacity: ukuran)
        defer { buffer.deallocate() }

        while true {
            let dibaca = stream.read(buffer, maxLength: ukuran)
            if dibaca <= 0 {
                break
            }
            data.append(buffer, count: dibaca)
        }
        return data
    }
}
