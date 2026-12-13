import XCTest
@testable import SiapBali

@MainActor
final class AppSessionTests: XCTestCase {
    private let kunciWizard = "wizard_izin_selesai"

    override func setUp() {
        super.setUp()
        StubURLProtocol.reset()
        UserDefaults.standard.removeObject(forKey: kunciWizard)
    }

    override func tearDown() {
        StubURLProtocol.reset()
        UserDefaults.standard.removeObject(forKey: kunciWizard)
        super.tearDown()
    }

    func testLoginMustChangePasswordLangsungKeGantiPassword() async {
        let sesi = buatSesi(mustChangePassword: true)

        await sesi.login(nrp: "99999991", password: "rahasia")

        XCTAssertEqual(sesi.status, .harusGantiPassword)
        XCTAssertEqual(sesi.pengguna?.nama, "Budi")
        XCTAssertNil(sesi.galat)
    }

    func testLoginBaruMasukWizardLaluSiap() async {
        let sesi = buatSesi(mustChangePassword: false)

        await sesi.login(nrp: "99999991", password: "rahasia")

        XCTAssertEqual(sesi.status, .wizardIzin)
        XCTAssertFalse(UserDefaults.standard.bool(forKey: kunciWizard))

        sesi.selesaiWizard()

        XCTAssertEqual(sesi.status, .siap)
        XCTAssertTrue(UserDefaults.standard.bool(forKey: kunciWizard))
    }

    private func buatSesi(mustChangePassword: Bool) -> AppSession {
        let keychain = FakeKeychain()
        let sessionStore = SessionStore(keychain: keychain)
        let konfigurasi = URLSessionConfiguration.ephemeral
        konfigurasi.protocolClasses = [StubURLProtocol.self]
        let urlSession = URLSession(configuration: konfigurasi)
        let api = ApiClient(
            baseURL: URL(string: "https://example.test/api/v1/")!,
            session: sessionStore,
            urlSession: urlSession
        )
        let auth = AuthRepository(api: api, session: sessionStore)

        let nilai = mustChangePassword ? "true" : "false"
        let json = Data(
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
                "must_change_password": \(nilai)
              }
            }
            """.utf8
        )

        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/auth/login")
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: json
            )
        }

        return AppSession(authRepository: auth, sessionStore: sessionStore)
    }
}
