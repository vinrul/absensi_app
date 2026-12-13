import XCTest
@testable import SiapBali

final class HistoryViewModelTests: XCTestCase {
    override func setUp() {
        super.setUp()
        StubURLProtocol.reset()
    }

    override func tearDown() {
        StubURLProtocol.reset()
        super.tearDown()
    }

    func testRepositoryRiwayatMemakaiRentangTanggal() async {
        let keychain = FakeKeychain()
        let session = SessionStore(keychain: keychain)
        await session.simpanLogin(
            accessToken: "akses-1",
            refreshToken: "segar-1",
            user: User(id: "u1", nama: "Budi")
        )
        let konfigurasi = URLSessionConfiguration.ephemeral
        konfigurasi.protocolClasses = [StubURLProtocol.self]
        let api = ApiClient(
            baseURL: URL(string: "https://example.test/api/v1/")!,
            session: session,
            urlSession: URLSession(configuration: konfigurasi)
        )

        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/absensi/saya")
            XCTAssertTrue((request.url?.query ?? "").contains("dari=2026-12-01"))
            XCTAssertTrue((request.url?.query ?? "").contains("sampai=2026-12-13"))
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: Data(
                    """
                    [{
                      "id": "a1",
                      "tanggal": "2026-12-13",
                      "jenis": "masuk",
                      "status_kehadiran": "dinas_kantor",
                      "jam": "07:05"
                    }]
                    """.utf8
                )
            )
        }

        let repository = AbsensiRepository(api: api)
        let hasil = try! await repository.riwayat(dari: "2026-12-01", sampai: "2026-12-13")
        XCTAssertEqual(hasil.count, 1)
        XCTAssertEqual(hasil.first?.statusKehadiran, "dinas_kantor")
        StubURLProtocol.reset()
    }

    func testRiwayatMenggabungkanAbsensiDanStrongPoint() {
        let absensi = [
            absensiUji(id: "a1", tanggal: "2026-12-13", jenis: "masuk", status: "dinas_kantor", jam: "07:05"),
            absensiUji(id: "a2", tanggal: "2026-12-13", jenis: "pulang", status: "dinas_kantor", jam: "15:35"),
            absensiUji(id: "a3", tanggal: "2026-12-13", jenis: "masuk", status: "dinas_kantor", jam: "06:30", viaApel: true),
            absensiUji(id: "a4", tanggal: "2026-12-13", jenis: "masuk", status: "ph", jam: "10:05"),
            absensiUji(id: "a5", tanggal: "2026-12-12", jenis: "masuk", status: "cuti", jam: "08:00")
        ]
        let jadwal = [
            JadwalPhSaya(
                id: "j1",
                strongPointNama: "Pos Pantau Kuta",
                latitude: -8.72,
                longitude: 115.17,
                radiusM: 20,
                tanggal: "2026-12-13",
                jamMulai: "10:00",
                jamSelesai: "12:00",
                sesi: "pagi"
            )
        ]
        let absensiPh = [
            absensiPhUji(id: "p1", jadwalId: "j1", jenis: "masuk", jam: "10:05", telat: 5),
            absensiPhUji(id: "p2", jadwalId: "j1", jenis: "pulang", jam: "12:10")
        ]

        let hasil = RiwayatBuilder.susun(
            absensi: absensi,
            jadwal: jadwal,
            absensiPh: absensiPh
        )

        XCTAssertEqual(hasil.map(\.tanggal), ["2026-12-13", "2026-12-12"])
        let hari = hasil[0]
        XCTAssertEqual(hari.status.count, 2)
        XCTAssertFalse(hari.status.contains { $0.kode == "ph" })
        XCTAssertTrue(hari.status.contains { $0.label == "Dinas Kantor (Apel)" && $0.viaApel })
        XCTAssertEqual(hari.status.first { !$0.viaApel }?.masuk, ["07:05"])

        XCTAssertEqual(hari.strong.count, 1)
        XCTAssertEqual(hari.strong.first?.masuk, "10:05")
        XCTAssertEqual(hari.strong.first?.pulang, "12:10")
        XCTAssertEqual(hari.strong.first?.menitTelat, 5)
        XCTAssertEqual(hari.strong.first?.titik, "Pos Pantau Kuta")
        XCTAssertEqual(hasil[1].status.first?.kode, "cuti")
    }

    func testJadwalTanpaRealisasiTetapTampil() {
        let jadwal = JadwalPhSaya(
            id: "j2",
            strongPointNama: "Pos Denpasar",
            latitude: -8.65,
            longitude: 115.22,
            tanggal: "2026-12-14",
            jamMulai: "16:00",
            jamSelesai: "18:00",
            sesi: "sore"
        )

        let hasil = RiwayatBuilder.susun(absensi: [], jadwal: [jadwal], absensiPh: [])

        XCTAssertEqual(hasil.count, 1)
        XCTAssertEqual(hasil.first?.strong.first?.masuk, nil)
        XCTAssertEqual(hasil.first?.strong.first?.titik, "Pos Denpasar")
    }

    private func absensiUji(
        id: String,
        tanggal: String,
        jenis: String,
        status: String,
        jam: String,
        viaApel: Bool = false
    ) -> Absensi {
        let json = """
        {
          "id": "\(id)",
          "tanggal": "\(tanggal)",
          "jenis": "\(jenis)",
          "status_kehadiran": "\(status)",
          "jam": "\(jam)",
          "via_apel": \(viaApel)
        }
        """
        return try! JSONDecoder().decode(Absensi.self, from: Data(json.utf8))
    }

    private func absensiPhUji(
        id: String,
        jadwalId: String,
        jenis: String,
        jam: String,
        telat: Int = 0
    ) -> AbsensiPh {
        let json = """
        {
          "id": "\(id)",
          "jadwal_ph_id": "\(jadwalId)",
          "jenis": "\(jenis)",
          "jam": "\(jam)",
          "captured_at": "2026-12-13T02:05:00Z",
          "menit_telat": \(telat)
        }
        """
        return try! JSONDecoder().decode(AbsensiPh.self, from: Data(json.utf8))
    }
}
