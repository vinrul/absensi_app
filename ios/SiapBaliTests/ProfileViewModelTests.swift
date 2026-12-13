import UIKit
import XCTest
@testable import SiapBali

@MainActor
final class ProfileViewModelTests: XCTestCase {
    override func setUp() {
        super.setUp()
        StubURLProtocol.reset()
    }

    override func tearDown() {
        StubURLProtocol.reset()
        super.tearDown()
    }

    func testSimpanProfilMengirimPatchDanMemperbaruiPengguna() async {
        let (viewModel, kotak) = await buatViewModel()
        viewModel.nama = "Nama Baru"

        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/auth/profile")
            XCTAssertEqual(request.httpMethod, "PATCH")
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: self.userJSON(nama: "Nama Baru")
            )
        }

        await viewModel.simpan()

        XCTAssertNil(viewModel.galat)
        XCTAssertEqual(viewModel.pengguna.nama, "Nama Baru")
        XCTAssertEqual(kotak.pengguna?.nama, "Nama Baru")
        XCTAssertTrue(viewModel.info?.contains("berhasil") == true)
    }

    func testValidasiEmailDitolakTanpaMemanggilServer() async {
        let (viewModel, _) = await buatViewModel()
        viewModel.email = "bukan-email"

        await viewModel.simpan()

        XCTAssertTrue(viewModel.galat?.localizedCaseInsensitiveContains("email") == true)
    }

    func testUnggahFotoMengirimMultipartDanMemperbaruiFoto() async {
        let (viewModel, kotak) = await buatViewModel()
        let renderer = UIGraphicsImageRenderer(size: CGSize(width: 12, height: 12))
        let png = renderer.image { konteks in
            UIColor.systemTeal.setFill()
            konteks.fill(CGRect(x: 0, y: 0, width: 12, height: 12))
        }.pngData()!

        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/auth/foto")
            XCTAssertEqual(request.httpMethod, "POST")
            let contentType = request.value(forHTTPHeaderField: "Content-Type") ?? ""
            XCTAssertTrue(contentType.contains("multipart/form-data"))
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: self.userJSON(nama: "Budi", fotoUrl: "auth/foto/u1")
            )
        }

        await viewModel.unggahFoto(png)

        XCTAssertNil(viewModel.galat)
        XCTAssertEqual(viewModel.pengguna.fotoUrl, "auth/foto/u1")
        XCTAssertEqual(kotak.pengguna?.fotoUrl, "auth/foto/u1")
        XCTAssertTrue(viewModel.info?.contains("Foto profil") == true)
    }

    // MARK: - Helper

    private func buatViewModel() async -> (ProfileViewModel, KotakPengguna) {
        let keychain = FakeKeychain()
        let session = SessionStore(keychain: keychain)
        let awal = userAwal()
        await session.simpanLogin(
            accessToken: "akses-1",
            refreshToken: "segar-1",
            user: awal
        )
        let konfigurasi = URLSessionConfiguration.ephemeral
        konfigurasi.protocolClasses = [StubURLProtocol.self]
        let api = ApiClient(
            baseURL: URL(string: "https://example.test/api/v1/")!,
            session: session,
            urlSession: URLSession(configuration: konfigurasi)
        )
        let auth = AuthRepository(api: api, session: session)
        let kotak = KotakPengguna()
        let viewModel = ProfileViewModel(
            auth: auth,
            pengguna: awal,
            onPengguna: { kotak.pengguna = $0 }
        )
        return (viewModel, kotak)
    }

    private func userAwal() -> User {
        User(
            id: "u1",
            nrp: "99999991",
            jenisAkun: "personel",
            nama: "Budi",
            pangkat: "BRIPKA",
            jabatan: "Bamin",
            satkerId: "s1",
            satkerNama: "Polda Bali",
            satkerLevel: "polda",
            roles: ["personel"]
        )
    }

    private func userJSON(nama: String, fotoUrl: String? = nil) -> Data {
        let foto = fotoUrl.map { "\"\($0)\"" } ?? "null"
        return Data(
            """
            {
              "id": "u1",
              "nrp": "99999991",
              "jenis_akun": "personel",
              "nama": "\(nama)",
              "pangkat": "BRIPKA",
              "jabatan": "Bamin",
              "satker_id": "s1",
              "satker_nama": "Polda Bali",
              "satker_level": "polda",
              "roles": ["personel"],
              "must_change_password": false,
              "foto_url": \(foto)
            }
            """.utf8
        )
    }
}

private final class KotakPengguna {
    var pengguna: User?
}
