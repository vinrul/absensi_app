import XCTest
@testable import SiapBali

@MainActor
final class ServerClockTests: XCTestCase {
    override func setUp() {
        super.setUp()
        StubURLProtocol.reset()
    }

    override func tearDown() {
        StubURLProtocol.reset()
        super.tearDown()
    }

    func testSinkronMengisiOffsetZonaDanBadgePalsu() async {
        let sesi = FakeSession(accessToken: "akses-1", refreshToken: nil)
        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/waktu")
            XCTAssertNil(request.value(forHTTPHeaderField: "Authorization"))
            let body = Data(
                """
                {
                  "epoch_ms": 1797129090635,
                  "tanggal": "2026-12-13",
                  "jam": "10:31:30",
                  "zona": "Asia/Makassar",
                  "palsu": true
                }
                """.utf8
            )
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: body
            )
        }

        let konfigurasi = URLSessionConfiguration.ephemeral
        konfigurasi.protocolClasses = [StubURLProtocol.self]
        let urlSession = URLSession(configuration: konfigurasi)
        let api = ApiClient(
            baseURL: URL(string: "https://example.test/api/v1/")!,
            session: sesi,
            urlSession: urlSession
        )
        let clock = ServerClock(api: api)

        await clock.sinkron()

        XCTAssertTrue(clock.tersinkron)
        XCTAssertTrue(clock.palsu)
        XCTAssertEqual(clock.zona, "Asia/Makassar")
        XCTAssertEqual(clock.zonaTampil, "WITA")
        XCTAssertFalse(clock.jamTampil.isEmpty)
        XCTAssertFalse(clock.tanggalTampil.isEmpty)
    }
}
