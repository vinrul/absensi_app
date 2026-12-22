import XCTest
@testable import SiapBali

@MainActor
final class PembaruanAplikasiTests: XCTestCase {
    override func setUp() {
        super.setUp()
        StubURLProtocol.reset()
    }

    override func tearDown() {
        StubURLProtocol.reset()
        super.tearDown()
    }

    func testVersiLebihBaruMembandingkanKomponenNumerik() {
        XCTAssertTrue(PembaruanAplikasi.versiLebihBaru("1.0.2", daripada: "1.0.1"))
        XCTAssertTrue(PembaruanAplikasi.versiLebihBaru("1.1", daripada: "1.0.9"))
        XCTAssertTrue(PembaruanAplikasi.versiLebihBaru("1.0.10", daripada: "1.0.9"))
        XCTAssertTrue(PembaruanAplikasi.versiLebihBaru("2.0.0", daripada: "1.9.9"))
        XCTAssertFalse(PembaruanAplikasi.versiLebihBaru("1.0.1", daripada: "1.0.1"))
        XCTAssertFalse(PembaruanAplikasi.versiLebihBaru("1.0.0", daripada: "1.0"))
        XCTAssertFalse(PembaruanAplikasi.versiLebihBaru("1.0", daripada: "1.0.1"))
    }

    func testParseResponsLookupAppStore() {
        let data = Data(
            """
            {"resultCount":1,"results":[{"version":"1.0.2","trackViewUrl":"https://apps.apple.com/id/app/id6846654876"}]}
            """.utf8
        )
        let hasil = PembaruanAplikasi.parse(data: data)
        XCTAssertEqual(hasil?.versiTerbaru, "1.0.2")
        XCTAssertEqual(hasil?.url.absoluteString, "https://apps.apple.com/id/app/id6846654876")
    }

    func testParseResponsKosongMenghasilkanNil() {
        let data = Data(#"{"resultCount":0,"results":[]}"#.utf8)
        XCTAssertNil(PembaruanAplikasi.parse(data: data))
    }

    func testPeriksaSekaliMenampilkanPembaruanDiProduksi() async {
        let konfigurasi = URLSessionConfiguration.ephemeral
        konfigurasi.protocolClasses = [StubURLProtocol.self]
        let sesi = URLSession(configuration: konfigurasi)
        StubURLProtocol.setHandler { _ in
            let body = Data(
                """
                {"resultCount":1,"results":[{"version":"1.0.2","trackViewUrl":"https://apps.apple.com/id/app/id6846654876"}]}
                """.utf8
            )
            return StubURLProtocol.Response(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: body
            )
        }

        let pemeriksa = PembaruanAplikasi(
            urlSession: sesi,
            idApp: "6846654876",
            versiSekarang: "1.0.1",
            produksi: true
        )
        await pemeriksa.periksaSekali()

        XCTAssertEqual(pemeriksa.info?.versiTerbaru, "1.0.2")
        XCTAssertEqual(StubURLProtocol.requests.count, 1)
        XCTAssertTrue(
            StubURLProtocol.requests.first?.url?.absoluteString
                .contains("itunes.apple.com/lookup?id=6846654876") ?? false
        )

        pemeriksa.tutup()
        XCTAssertNil(pemeriksa.info)
    }

    func testNonProduksiTidakMemeriksaJaringan() async {
        let pemeriksa = PembaruanAplikasi(
            versiSekarang: "1.0.1",
            produksi: false
        )
        await pemeriksa.periksaSekali()
        XCTAssertNil(pemeriksa.info)
        XCTAssertTrue(StubURLProtocol.requests.isEmpty)
    }
}
