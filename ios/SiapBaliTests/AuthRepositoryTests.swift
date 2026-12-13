import XCTest
@testable import SiapBali

final class AuthRepositoryTests: XCTestCase {
    private static let loginJSON = Data(
        """
        {
          "access_token": "akses-1",
          "refresh_token": "segar-1",
          "token_type": "Bearer",
          "expires_in": 900,
          "user": {
            "id": "u1",
            "nrp": "99999991",
            "jenis_akun": "personel",
            "nama": "Budi",
            "pangkat": "BRIPKA",
            "jabatan": "Bamin",
            "satker_id": "s1",
            "satker_nama": "Polda Bali",
            "satker_level": "polda",
            "roles": ["personel"],
            "must_change_password": false
          }
        }
        """.utf8
    )

    override func setUp() {
        super.setUp()
        StubURLProtocol.reset()
    }

    override func tearDown() {
        StubURLProtocol.reset()
        super.tearDown()
    }

    func testLoginMengirimKanalIOSDanMenyimpanSesi() async throws {
        let keychain = FakeKeychain()
        let sesi = SessionStore(keychain: keychain)
        let api = buatApi(sesi)
        let repo = AuthRepository(api: api, session: sesi)

        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/auth/login")
            XCTAssertEqual(request.httpMethod, "POST")

            let body = try XCTUnwrap(
                Self.bodyData(request),
                "Body login tidak tersedia"
            )
            let objek = try XCTUnwrap(
                JSONSerialization.jsonObject(with: body) as? [String: Any]
            )
            XCTAssertEqual(objek["client"] as? String, "ios")
            XCTAssertEqual(objek["nrp"] as? String, "99999991")
            XCTAssertTrue(
                (objek["device_id"] as? String)?.hasPrefix("ios-") == true
            )

            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: Self.loginJSON
            )
        }

        let pengguna = try await repo.login(nrp: "99999991", password: "rahasia")

        XCTAssertEqual(pengguna.id, "u1")
        XCTAssertEqual(pengguna.nama, "Budi")

        let akses = await sesi.accessToken()
        let segar = await sesi.refreshToken()
        let deviceId = await sesi.deviceID()
        XCTAssertEqual(akses, "akses-1")
        XCTAssertEqual(segar, "segar-1")
        XCTAssertTrue(deviceId.hasPrefix("ios-"))
    }

    func testLogoutMenghapusSesiLokalWalauServerGagal() async throws {
        let keychain = FakeKeychain()
        let sesi = SessionStore(keychain: keychain)
        await sesi.simpanLogin(
            accessToken: "akses-1",
            refreshToken: "segar-1",
            user: User(id: "u1", nama: "Budi")
        )
        let api = buatApi(sesi)
        let repo = AuthRepository(api: api, session: sesi)

        StubURLProtocol.setHandler { _ in
            throw URLError(.notConnectedToInternet)
        }

        await repo.logout()

        let akses = await sesi.accessToken()
        let segar = await sesi.refreshToken()
        let pengguna = await sesi.pengguna()
        XCTAssertNil(akses)
        XCTAssertNil(segar)
        XCTAssertNil(pengguna)
    }

    private func buatApi(_ sesi: SessionStore) -> ApiClient {
        let konfigurasi = URLSessionConfiguration.ephemeral
        konfigurasi.protocolClasses = [StubURLProtocol.self]
        let urlSession = URLSession(configuration: konfigurasi)
        return ApiClient(
            baseURL: URL(string: "https://example.test/api/v1/")!,
            session: sesi,
            urlSession: urlSession
        )
    }

    private static func bodyData(_ request: URLRequest) -> Data? {
        if let body = request.httpBody {
            return body
        }
        guard let stream = request.httpBodyStream else {
            return nil
        }
        stream.open()
        defer { stream.close() }

        var data = Data()
        var buffer = [UInt8](repeating: 0, count: 1024)
        while stream.hasBytesAvailable {
            let terbaca = stream.read(&buffer, maxLength: buffer.count)
            if terbaca <= 0 {
                break
            }
            data.append(buffer, count: terbaca)
        }
        return data.isEmpty ? nil : data
    }
}
