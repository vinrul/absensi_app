import XCTest
@testable import SiapBali

final class AbsensiQueueTests: XCTestCase {
    override func setUp() {
        super.setUp()
        StubURLProtocol.reset()
    }

    override func tearDown() {
        StubURLProtocol.reset()
        super.tearDown()
    }

    func testTambahDedupeHapusDanPersisten() async {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("antrean-\(UUID().uuidString).json")
        let store = AbsensiQueueStore(fileURL: url)
        let item = AbsensiAntrean(
            clientUuid: "uuid-1",
            jenis: "masuk",
            statusKehadiran: "dinas_kantor",
            capturedAt: "2026-12-13T02:00:00Z",
            latitude: -8.65,
            longitude: 115.22,
            akurasiM: 5,
            isMockSuspect: false,
            fotoBase64: "abc",
            kodeTitik: "ABCDEF123456",
            kodeApel: nil
        )

        await store.tambah(item)
        await store.tambah(item)
        let jumlah = await store.jumlah()
        XCTAssertEqual(jumlah, 1)

        let storeBaru = AbsensiQueueStore(fileURL: url)
        let jumlahBaru = await storeBaru.jumlah()
        XCTAssertEqual(jumlahBaru, 1)
        let daftarBaru = await storeBaru.daftar()
        XCTAssertEqual(daftarBaru.first?.clientUuid, "uuid-1")

        await storeBaru.hapus("uuid-1")
        let kosong = await storeBaru.jumlah()
        XCTAssertEqual(kosong, 0)
        try? FileManager.default.removeItem(at: url)
    }

    func testSinkronMengirimDanMenghapusAntrean() async {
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
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("antrean-\(UUID().uuidString).json")
        let store = AbsensiQueueStore(fileURL: url)
        let service = AbsensiQueueService(
            api: api,
            session: session,
            store: store
        )

        await service.tambah(request(uuid: "a"))
        await service.tambah(request(uuid: "b"))

        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/absensi")
            XCTAssertEqual(request.httpMethod, "POST")
            let body = Data(
                """
                {
                  "data": {
                    "id": "absensi-1",
                    "tanggal": "2026-12-13",
                    "jenis": "masuk",
                    "status_kehadiran": "dinas_kantor",
                    "jam": "07:12"
                  },
                  "geofence": {
                    "titik_id": "t1",
                    "titik_nama": "Polda Bali",
                    "jarak_m": 10,
                    "radius_m": 20,
                    "dalam_radius": true
                  },
                  "server_time": "2026-12-13T00:12:00Z",
                  "aksi": "checkin"
                }
                """.utf8
            )
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: body
            )
        }

        let hasil = await service.sinkronkan()
        XCTAssertEqual(hasil.berhasil, 2)
        XCTAssertEqual(hasil.ditolak, 0)

        let sisa = await service.jumlah()
        XCTAssertEqual(sisa, 0)
        try? FileManager.default.removeItem(at: url)
    }

    func testAntreanSyncMemakaiIsOfflineTrue() {
        let antrean = AbsensiAntrean(
            clientUuid: "uuid-1",
            jenis: "pulang",
            statusKehadiran: "dinas_kantor",
            capturedAt: "2026-12-13T09:00:00Z",
            latitude: -8.65,
            longitude: 115.22,
            akurasiM: 5,
            isMockSuspect: false,
            fotoBase64: nil,
            kodeTitik: "ABCDEF123456",
            kodeApel: nil
        )
        let request = antrean.request(deviceId: "ios-1")
        XCTAssertTrue(request.isOffline)
        XCTAssertEqual(request.deviceId, "ios-1")
        XCTAssertEqual(request.kodeTitik, "ABCDEF123456")
    }

    func testServiceHapusItemDariAntrean() async {
        let keychain = FakeKeychain()
        let session = SessionStore(keychain: keychain)
        let konfigurasi = URLSessionConfiguration.ephemeral
        konfigurasi.protocolClasses = [StubURLProtocol.self]
        let api = ApiClient(
            baseURL: URL(string: "https://example.test/api/v1/")!,
            session: session,
            urlSession: URLSession(configuration: konfigurasi)
        )
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("antrean-\(UUID().uuidString).json")
        let service = AbsensiQueueService(
            api: api,
            session: session,
            store: AbsensiQueueStore(fileURL: url)
        )

        await service.tambah(request(uuid: "a"))
        await service.tambah(request(uuid: "b"))
        await service.hapus("a")

        let daftar = await service.daftar()
        XCTAssertEqual(daftar.map(\.clientUuid), ["b"])
        try? FileManager.default.removeItem(at: url)
    }

    private func request(uuid: String) -> AbsensiRequest {
        AbsensiRequest(
            clientUuid: uuid,
            jenis: "masuk",
            statusKehadiran: "dinas_kantor",
            capturedAt: "2026-12-13T00:00:00Z",
            latitude: -8.65,
            longitude: 115.22,
            akurasiM: 5,
            isMockSuspect: false,
            isOffline: false,
            deviceId: nil,
            fotoBase64: "abc",
            kodeTitik: "ABCDEF123456",
            kodeApel: nil
        )
    }
}
