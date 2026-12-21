import XCTest
@testable import SiapBali

@MainActor
final class AbsensiViewModelTests: XCTestCase {
    func testDinasKantorNonaktifDiLuarJam() async {
        let viewModel = buatViewModel(konteks: konteks(jam: "16:00"))
        await viewModel.muatKonteks()

        XCTAssertFalse(viewModel.opsiAktif("dinas_kantor"))
        XCTAssertEqual(
            viewModel.alasanTidakAktif("dinas_kantor"),
            "Di luar jam 07:00–15:30"
        )
    }

    func testDinasKantorNonaktifSaatStrongPagi() async {
        let viewModel = buatViewModel(konteks: konteks(strongPagi: true))
        await viewModel.muatKonteks()

        XCTAssertFalse(viewModel.opsiAktif("dinas_kantor"))
        XCTAssertEqual(
            viewModel.alasanTidakAktif("dinas_kantor"),
            "Hari ini wajib strong point pagi"
        )
    }

    func testDinasKantorNonaktifSaatStrongTerbuka() async {
        let viewModel = buatViewModel(konteks: konteks(strongTerbuka: true))
        await viewModel.muatKonteks()

        XCTAssertFalse(viewModel.opsiAktif("dinas_kantor"))
        XCTAssertTrue(viewModel.perluArahStrong)
    }

    func testCheckoutDinasKantorMasukScan() async {
        let viewModel = buatViewModel(
            konteks: konteks(
                aksi: "checkout",
                statusTerkunci: "dinas_kantor"
            )
        )
        await viewModel.muatKonteks()
        await viewModel.mulai()

        XCTAssertEqual(viewModel.halaman, .scan)
        XCTAssertTrue(viewModel.checkout)
        XCTAssertEqual(viewModel.status, "dinas_kantor")
        XCTAssertEqual(viewModel.jenis, "pulang")
    }

    func testCheckoutPHMengarahkanKeStrongPoint() async {
        let viewModel = buatViewModel(
            konteks: konteks(
                aksi: "checkout",
                statusTerkunci: "ph"
            )
        )
        await viewModel.muatKonteks()
        await viewModel.mulai()

        XCTAssertEqual(viewModel.halaman, .beranda)
        XCTAssertTrue(viewModel.perluArahStrong)
        XCTAssertNotNil(viewModel.galat)
    }

    func testCutiLangsungSelfieTanpaLokasi() async {
        let viewModel = buatViewModel(konteks: konteks())
        await viewModel.muatKonteks()
        viewModel.pilihStatus("cuti")

        XCTAssertEqual(viewModel.halaman, .selfie)
        XCTAssertFalse(viewModel.butuhLokasi)
        XCTAssertFalse(viewModel.wajibSelfie)
        XCTAssertTrue(viewModel.bolehKirim)
    }

    func testPHTidakAdaDiDaftarStatus() async {
        XCTAssertFalse(
            AbsensiViewModel.daftarStatus.contains { $0.kode == "ph" }
        )
        let viewModel = buatViewModel(konteks: konteks())
        await viewModel.muatKonteks()
        XCTAssertFalse(viewModel.opsiAktif("ph"))
    }

    func testQrTitikDiterimaDanValidTanpaDaftarTitik() async {
        let viewModel = buatViewModel(konteks: konteks())
        await viewModel.muatKonteks()
        await viewModel.prosesQr("SIAPBALI:TITIK:4B4FBB1E4567")

        XCTAssertEqual(viewModel.kodeQr, "4B4FBB1E4567")
        XCTAssertEqual(viewModel.jenisQr, "titik")
        XCTAssertTrue(viewModel.qrValid)
    }

    func testQrApelDitolakSaatCheckout() async {
        let viewModel = buatViewModel(
            konteks: konteks(
                aksi: "checkout",
                statusTerkunci: "dinas_kantor"
            )
        )
        await viewModel.muatKonteks()
        await viewModel.mulai()
        await viewModel.prosesQr("SIAPBALI:APEL:ABCDEF123456")

        XCTAssertNil(viewModel.kodeQr)
        XCTAssertNotNil(viewModel.galatQr)
    }

    func testKodeManualInvalidDitolak() async {
        let viewModel = buatViewModel(konteks: konteks())
        await viewModel.muatKonteks()
        await viewModel.gunakanKodeManual("XYZ", apel: false)

        XCTAssertNil(viewModel.kodeQr)
        XCTAssertNotNil(viewModel.galatQr)
    }

    // MARK: - Status baru: pendidikan, piket berdurasi/bebas, lepas dinas

    func testPiketMembukaWizardDanMemilihDurasi() async {
        let viewModel = buatViewModel(konteks: konteks())
        await viewModel.muatKonteks()
        viewModel.pilihStatus("piket")

        XCTAssertEqual(viewModel.halaman, .piket)
        XCTAssertNil(viewModel.status)

        viewModel.pilihPiket("delapan_jam")
        XCTAssertEqual(viewModel.status, "piket")
        XCTAssertEqual(viewModel.piketJenis, "delapan_jam")
        XCTAssertEqual(viewModel.halaman, .lokasi)
        XCTAssertTrue(viewModel.butuhRadius)
        XCTAssertTrue(viewModel.butuhLokasi)
    }

    func testPiketBebasTanpaRadius() async {
        let viewModel = buatViewModel(konteks: konteks())
        await viewModel.muatKonteks()
        viewModel.pilihStatus("piket")
        viewModel.pilihPiket("bebas")

        XCTAssertEqual(viewModel.status, "piket")
        XCTAssertEqual(viewModel.piketJenis, "bebas")
        XCTAssertFalse(viewModel.butuhRadius)
        XCTAssertTrue(viewModel.butuhLokasi)
    }

    func testLepasDinasCukupSelfieTanpaLokasi() async {
        let viewModel = buatViewModel(konteks: konteks())
        await viewModel.muatKonteks()
        viewModel.pilihStatus("piket")
        viewModel.pilihPiket("lepas_dinas")

        XCTAssertEqual(viewModel.status, "lepas_dinas")
        XCTAssertNil(viewModel.piketJenis)
        XCTAssertEqual(viewModel.halaman, .selfie)
        XCTAssertFalse(viewModel.butuhLokasi)
        XCTAssertTrue(viewModel.wajibSelfie)
    }

    func testPendidikanHanyaUntukPersonelDitandai() async {
        let viewModelBiasa = buatViewModel(konteks: konteks())
        await viewModelBiasa.muatKonteks()
        XCTAssertFalse(viewModelBiasa.opsiAktif("pendidikan"))

        let viewModelPendidikan = buatViewModel(konteks: konteks(bolehPendidikan: true))
        await viewModelPendidikan.muatKonteks()
        XCTAssertTrue(viewModelPendidikan.opsiAktif("pendidikan"))
        viewModelPendidikan.pilihStatus("pendidikan")
        XCTAssertEqual(viewModelPendidikan.status, "pendidikan")
        XCTAssertEqual(viewModelPendidikan.halaman, .selfie)
        XCTAssertFalse(viewModelPendidikan.butuhLokasi)
        XCTAssertTrue(viewModelPendidikan.wajibSelfie)
    }

    func testCheckoutPiketTerkunciMenyimpanJenisPiket() async {
        let viewModel = buatViewModel(
            konteks: konteks(
                aksi: "checkout",
                statusTerkunci: "piket",
                piketTerkunci: "dua_belas_jam"
            )
        )
        await viewModel.muatKonteks()
        await viewModel.mulai()

        XCTAssertEqual(viewModel.halaman, .lokasi)
        XCTAssertTrue(viewModel.checkout)
        XCTAssertEqual(viewModel.status, "piket")
        XCTAssertEqual(viewModel.piketJenis, "dua_belas_jam")
        XCTAssertTrue(viewModel.butuhRadius)
    }

    func testCheckoutDiLuarKantorDariCheckoutDinasKantor() async {
        let viewModel = buatViewModel(
            konteks: konteks(
                aksi: "checkout",
                statusTerkunci: "dinas_kantor",
                bisaCheckoutLuar: true
            )
        )
        await viewModel.muatKonteks()
        await viewModel.mulai()

        XCTAssertEqual(viewModel.halaman, .scan)
        XCTAssertTrue(viewModel.bisaCheckoutLuar)

        viewModel.checkoutDiLuarKantor()
        XCTAssertTrue(viewModel.checkout)
        XCTAssertEqual(viewModel.jenis, "pulang")
        XCTAssertEqual(viewModel.status, "dinas_kantor")
        XCTAssertTrue(viewModel.checkoutLuar)
        XCTAssertEqual(viewModel.halaman, .lokasi)
        XCTAssertFalse(viewModel.butuhRadius)
        XCTAssertFalse(viewModel.perluScan)
        XCTAssertTrue(viewModel.butuhLokasi)
    }

    // MARK: - Helper

    private func buatViewModel(konteks: KonteksAbsensi) -> AbsensiViewModel {
        let provider = FakeAbsensiProvider(konteks: konteks)
        let keychain = FakeKeychain()
        let session = SessionStore(keychain: keychain)
        let konfigurasi = URLSessionConfiguration.ephemeral
        konfigurasi.protocolClasses = [StubURLProtocol.self]
        let urlSession = URLSession(configuration: konfigurasi)
        let api = ApiClient(
            baseURL: URL(string: "https://example.test/api/v1/")!,
            session: session,
            urlSession: urlSession
        )
        let store = AbsensiQueueStore(
            fileURL: FileManager.default.temporaryDirectory
                .appendingPathComponent("antrean-\(UUID().uuidString).json")
        )
        let queue = AbsensiQueueService(
            api: api,
            session: session,
            store: store
        )
        return AbsensiViewModel(
            absensi: provider,
            queue: queue,
            session: session,
            onSelesai: {},
            onBukaStrong: {}
        )
    }

    private func konteks(
        aksi: String = "checkin",
        statusTerkunci: String? = nil,
        piketTerkunci: String? = nil,
        bolehPendidikan: Bool = false,
        bisaCheckoutLuar: Bool = false,
        jam: String = "10:00",
        strongTerbuka: Bool = false,
        strongPagi: Bool = false
    ) -> KonteksAbsensi {
        let status = statusTerkunci.map { "\"\($0)\"" } ?? "null"
        let piket = piketTerkunci.map { "\"\($0)\"" } ?? "null"
        let json = """
        {
          "tanggal": "2026-12-13",
          "jam": "\(jam)",
          "aksi": "\(aksi)",
          "jenis": "masuk",
          "status_terkunci": \(status),
          "piket_jenis_terkunci": \(piket),
          "boleh_pendidikan": \(bolehPendidikan),
          "bisa_checkout_luar": \(bisaCheckoutLuar),
          "bisa_alih_dinas_luar": \(bisaCheckoutLuar),
          "catatan": null,
          "buka_kantor": "07:00",
          "tutup_kantor": "15:30",
          "ada_jadwal_strong": false,
          "ada_jadwal_strong_pagi": \(strongPagi),
          "strong_terbuka": \(strongTerbuka),
          "jadwal_strong": []
        }
        """
        // Fixture test yang sudah tervalidasi bentuknya.
        return try! JSONDecoder().decode(
            KonteksAbsensi.self,
            from: Data(json.utf8)
        )
    }
}

private actor FakeAbsensiProvider: AbsensiProviding {
    private let hasilKonteks: Result<KonteksAbsensi, Error>

    init(konteks: KonteksAbsensi) {
        self.hasilKonteks = .success(konteks)
    }

    func hariIni() async throws -> AbsensiHariIni {
        throw ApiError.http(status: 500, code: nil, message: "tidak dipakai")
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
