import XCTest
@testable import SiapBali

@MainActor
final class StrongPointViewModelTests: XCTestCase {
    func testMuatMenggabungkanServerDanAntrean() async {
        let jadwal = jadwalUji()
        let provider = FakeStrongPointProvider(
            jadwal: [jadwal],
            absensi: [absensiUji(jenis: "masuk", jam: "10:05", capturedAt: "2026-12-13T02:05:00Z", telat: 5)]
        )
        let antrean = AbsensiPhAntrean(
            clientUuid: "q-1",
            jadwalPhId: jadwal.id,
            jenis: "pulang",
            capturedAt: "2026-12-13T04:00:00Z",
            latitude: -8.65,
            longitude: 115.22,
            akurasiM: 5,
            isMockSuspect: false,
            fotoBase64: nil,
            dibuatPada: 2
        )
        let queue = FakeStrongPointQueue(items: [antrean])
        let viewModel = buatViewModel(
            provider: provider,
            queue: queue,
            sekarang: { self.waktuWITA(12, 5) }
        )

        await viewModel.muat()
        let status = viewModel.status(untuk: jadwal)

        XCTAssertTrue(status.adaMasuk)
        XCTAssertTrue(status.adaPulang)
        XCTAssertTrue(status.selesai)
        XCTAssertTrue(status.menungguKirim)
        XCTAssertEqual(status.jamMasuk, "10:05")
        XCTAssertEqual(status.jamPulang, "12:00")
        XCTAssertEqual(status.menitTelat, 5)
        XCTAssertEqual(status.labelStatus, "Menunggu kirim")
    }

    func testCheckInHanyaDibukaTigaPuluhMenitSebelumSesi() async {
        let jadwal = jadwalUji()
        let provider = FakeStrongPointProvider(jadwal: [jadwal], absensi: [])
        let jam = JamUji(waktuWITA(9, 29))
        let viewModel = buatViewModel(
            provider: provider,
            queue: FakeStrongPointQueue(),
            sekarang: { jam.sekarang }
        )

        await viewModel.muat()
        XCTAssertFalse(viewModel.status(untuk: jadwal).bisaMasuk)
        XCTAssertEqual(
            viewModel.status(untuk: jadwal).alasan,
            "Check-in dibuka pukul 09:30"
        )

        jam.sekarang = waktuWITA(9, 30)
        XCTAssertTrue(viewModel.status(untuk: jadwal).bisaMasuk)

        jam.sekarang = waktuWITA(12, 0)
        XCTAssertTrue(viewModel.status(untuk: jadwal).bisaMasuk)

        jam.sekarang = waktuWITA(12, 1)
        XCTAssertFalse(viewModel.status(untuk: jadwal).bisaMasuk)
        XCTAssertEqual(
            viewModel.status(untuk: jadwal).alasan,
            "Sesi sudah berakhir pukul 12:00"
        )
    }

    func testCheckoutTersediaSetelahCheckIn() async {
        let jadwal = jadwalUji()
        let provider = FakeStrongPointProvider(
            jadwal: [jadwal],
            absensi: [absensiUji(jenis: "masuk", jam: "10:05", capturedAt: "2026-12-13T02:05:00Z")]
        )
        let viewModel = buatViewModel(
            provider: provider,
            queue: FakeStrongPointQueue(),
            sekarang: { self.waktuWITA(10, 30) }
        )

        await viewModel.muat()
        let status = viewModel.status(untuk: jadwal)

        XCTAssertTrue(status.adaMasuk)
        XCTAssertTrue(status.terbuka)
        XCTAssertTrue(status.bisaPulang)
        XCTAssertFalse(status.bisaMasuk)
    }

    func testCheckoutTetapTersediaSetelahJamSesiBerakhir() async {
        let jadwal = jadwalUji(jamMulai: "07:00", jamSelesai: "09:00")
        let provider = FakeStrongPointProvider(
            jadwal: [jadwal],
            absensi: [
                absensiUji(
                    jenis: "masuk",
                    jam: "06:45",
                    capturedAt: "2026-12-12T22:45:00Z"
                )
            ]
        )
        let viewModel = buatViewModel(
            provider: provider,
            queue: FakeStrongPointQueue(),
            sekarang: { self.waktuWITA(9, 1) }
        )

        await viewModel.muat()
        let status = viewModel.status(untuk: jadwal)

        XCTAssertTrue(status.adaMasuk)
        XCTAssertFalse(status.adaPulang)
        XCTAssertFalse(status.bisaMasuk)
        XCTAssertTrue(status.bisaPulang)
        XCTAssertEqual(status.labelStatus, "Sedang bertugas")
        XCTAssertNil(status.alasan)
    }

    func testRadiusLokalMemakaiToleransiAkurasi() {
        let jadwal = jadwalUji()
        let provider = FakeStrongPointProvider(jadwal: [jadwal], absensi: [])
        let viewModel = buatViewModel(
            provider: provider,
            queue: FakeStrongPointQueue(),
            sekarang: { self.waktuWITA(10, 0) }
        )

        viewModel.pilihSesi(jadwal, jenis: "masuk")
        XCTAssertEqual(viewModel.halaman, .lokasi)

        viewModel.perbaruiLokasi(
            latitude: -8.650250,
            longitude: 115.22,
            akurasi: 10
        )
        XCTAssertTrue(viewModel.dalamRadius)
        XCTAssertTrue(viewModel.bolehLanjutLokasi)

        viewModel.perbaruiLokasi(
            latitude: -8.650400,
            longitude: 115.22,
            akurasi: 2
        )
        XCTAssertFalse(viewModel.dalamRadius)
        XCTAssertFalse(viewModel.bolehLanjutLokasi)
    }

    func testSelfieWajibSebelumKirim() {
        let jadwal = jadwalUji()
        let provider = FakeStrongPointProvider(jadwal: [jadwal], absensi: [])
        let viewModel = buatViewModel(
            provider: provider,
            queue: FakeStrongPointQueue(),
            sekarang: { self.waktuWITA(10, 0) }
        )

        viewModel.pilihSesi(jadwal, jenis: "masuk")
        viewModel.perbaruiLokasi(latitude: -8.65, longitude: 115.22, akurasi: 5)
        viewModel.lanjutKeSelfie()

        XCTAssertEqual(viewModel.halaman, .selfie)
        XCTAssertFalse(viewModel.bolehKirim)

        viewModel.terimaSelfie(
            HasilSelfie(base64: "abc", ukuranKb: 1),
            liveness: .lulusKedipTengok
        )
        XCTAssertTrue(viewModel.bolehKirim)
    }

    func testKirimSuksesMemakaiDataStrongPoint() async {
        let jadwal = jadwalUji()
        let provider = FakeStrongPointProvider(jadwal: [jadwal], absensi: [])
        let viewModel = buatViewModel(
            provider: provider,
            queue: FakeStrongPointQueue(),
            sekarang: { self.waktuWITA(10, 0) }
        )

        viewModel.pilihSesi(jadwal, jenis: "masuk")
        viewModel.perbaruiLokasi(latitude: -8.65, longitude: 115.22, akurasi: 5)
        viewModel.terimaSelfie(
            HasilSelfie(base64: "abc", ukuranKb: 1),
            liveness: .lulusKedipTengok
        )
        await viewModel.kirim()

        XCTAssertEqual(viewModel.halaman, .selesai)
        XCTAssertTrue(viewModel.pesanSukses?.contains("Check-in") == true)

        let permintaan = await provider.permintaan
        XCTAssertEqual(permintaan.count, 1)
        XCTAssertEqual(permintaan.first?.jadwalPhId, jadwal.id)
        XCTAssertEqual(permintaan.first?.jenis, "masuk")
        XCTAssertEqual(permintaan.first?.isOffline, false)
        XCTAssertEqual(permintaan.first?.fotoBase64, "abc")
        XCTAssertEqual(permintaan.first?.livenessPassed, true)
        XCTAssertEqual(permintaan.first?.livenessChallenge, "kedip_tengok")
        XCTAssertEqual(permintaan.first?.livenessSkor, 1.0)
    }

    func testGagalJaringanDisimpanKeAntrean() async {
        let jadwal = jadwalUji()
        let provider = FakeStrongPointProvider(
            jadwal: [jadwal],
            absensi: [],
            errorKirim: ApiError.network("tidak ada jaringan")
        )
        let queue = FakeStrongPointQueue()
        let viewModel = buatViewModel(
            provider: provider,
            queue: queue,
            sekarang: { self.waktuWITA(10, 0) }
        )

        viewModel.pilihSesi(jadwal, jenis: "masuk")
        viewModel.perbaruiLokasi(latitude: -8.65, longitude: 115.22, akurasi: 5)
        viewModel.terimaSelfie(
            HasilSelfie(base64: "abc", ukuranKb: 1),
            liveness: .lulusKedipTengok
        )
        await viewModel.kirim()

        XCTAssertEqual(viewModel.halaman, .selesai)
        XCTAssertTrue(viewModel.pesanSukses?.contains("disimpan") == true)

        let item = await queue.daftar()
        XCTAssertEqual(item.count, 1)
        XCTAssertEqual(item.first?.jenis, "masuk")
        XCTAssertEqual(item.first?.jadwalPhId, jadwal.id)
        XCTAssertEqual(item.first?.fotoBase64, "abc")
        XCTAssertEqual(item.first?.livenessPassed, true)
        XCTAssertEqual(item.first?.livenessChallenge, "kedip_tengok")
        XCTAssertEqual(item.first?.livenessSkor, 1.0)
    }

    // MARK: - Helper

    private func buatViewModel(
        provider: FakeStrongPointProvider,
        queue: FakeStrongPointQueue,
        sekarang: @escaping () -> Date
    ) -> StrongPointViewModel {
        StrongPointViewModel(
            strongPoint: provider,
            queue: queue,
            sekarang: sekarang,
            tanggalHariIni: { "2026-12-13" }
        )
    }

    private func jadwalUji(
        jamMulai: String = "10:00",
        jamSelesai: String = "12:00"
    ) -> JadwalPhSaya {
        JadwalPhSaya(
            id: "jadwal-1",
            satkerId: "satker-1",
            strongPointId: "titik-1",
            strongPointNama: "Pos Pantau Kuta",
            latitude: -8.65,
            longitude: 115.22,
            radiusM: 20,
            tanggal: "2026-12-13",
            jamMulai: jamMulai,
            jamSelesai: jamSelesai,
            sesi: "pagi",
            regu: "A",
            peran: "Anggota"
        )
    }

    private func absensiUji(
        jenis: String,
        jam: String,
        capturedAt: String,
        telat: Int = 0,
        pulangCepat: Int = 0
    ) -> AbsensiPh {
        let json = """
        {
          "id": "\(UUID().uuidString)",
          "jadwal_ph_id": "jadwal-1",
          "jenis": "\(jenis)",
          "jam": "\(jam)",
          "captured_at": "\(capturedAt)",
          "menit_telat": \(telat),
          "menit_pulang_cepat": \(pulangCepat)
        }
        """
        return try! JSONDecoder().decode(AbsensiPh.self, from: Data(json.utf8))
    }

    private func waktuWITA(_ jam: Int, _ menit: Int) -> Date {
        var komponen = DateComponents()
        komponen.year = 2026
        komponen.month = 12
        komponen.day = 13
        komponen.hour = jam
        komponen.minute = menit
        var kalender = Calendar(identifier: .gregorian)
        kalender.timeZone = WaktuWITA.zona
        return kalender.date(from: komponen)!
    }
}

private final class JamUji {
    var sekarang: Date

    init(_ sekarang: Date) {
        self.sekarang = sekarang
    }
}

private actor FakeStrongPointProvider: StrongPointProviding {
    private let jadwalList: [JadwalPhSaya]
    private let absensiList: [AbsensiPh]
    private let errorKirim: Error?
    private(set) var permintaan: [AbsensiPhRequest] = []

    init(
        jadwal: [JadwalPhSaya],
        absensi: [AbsensiPh],
        errorKirim: Error? = nil
    ) {
        self.jadwalList = jadwal
        self.absensiList = absensi
        self.errorKirim = errorKirim
    }

    func jadwalSaya(dari: String, sampai: String) async throws -> [JadwalPhSaya] {
        jadwalList
    }

    func absensiSaya(dari: String, sampai: String) async throws -> [AbsensiPh] {
        absensiList
    }

    func kirim(_ request: AbsensiPhRequest) async throws -> AbsensiPh {
        permintaan.append(request)
        if let errorKirim {
            throw errorKirim
        }
        let json = """
        {
          "id": "ph-1",
          "jadwal_ph_id": "\(request.jadwalPhId)",
          "jenis": "\(request.jenis)",
          "jam": "10:00",
          "captured_at": "\(request.capturedAt)",
          "dalam_radius": true
        }
        """
        return try JSONDecoder().decode(AbsensiPh.self, from: Data(json.utf8))
    }
}

private actor FakeStrongPointQueue: StrongPointQueueProviding {
    private var item: [AbsensiPhAntrean]

    init(items: [AbsensiPhAntrean] = []) {
        self.item = items
    }

    func tambah(_ request: AbsensiPhRequest) async {
        item.removeAll { $0.clientUuid == request.clientUuid }
        item.append(AbsensiPhAntrean(request: request))
    }

    func hapus(_ clientUuid: String) async {
        item.removeAll { $0.clientUuid == clientUuid }
    }

    func daftar() async -> [AbsensiPhAntrean] {
        item
    }

    func jumlah() async -> Int {
        item.count
    }

    func kosongkan() async {
        item = []
    }

    func sinkronkan() async -> HasilSinkron {
        HasilSinkron(berhasil: 0, ditolak: 0)
    }
}
