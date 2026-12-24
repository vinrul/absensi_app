import XCTest
@testable import SiapBali

final class ApiClientTests: XCTestCase {
    private static let userJSON = Data(
        """
        {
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
        """.utf8
    )

    private static let waktuJSON = Data(
        """
        {
          "epoch_ms": 1797129090635,
          "utc": "2026-12-13T02:31:30.635Z",
          "wita": "2026-12-13T10:31:30.635+08:00",
          "tanggal": "2026-12-13",
          "jam": "10:31:30",
          "zona": "Asia/Makassar",
          "palsu": false
        }
        """.utf8
    )

    private static let hariIniJSON = Data(
        """
        {
          "tanggal": "2026-12-13",
          "masuk": null,
          "pulang": null
        }
        """.utf8
    )

    private static let konteksJSON = Data(
        """
        {
          "tanggal": "2026-12-13",
          "jam": "10:31",
          "aksi": "checkin",
          "jenis": "masuk",
          "status_terkunci": null,
          "catatan": null,
          "buka_kantor": "07:00",
          "tutup_kantor": "15:30",
          "ada_jadwal_strong": true,
          "ada_jadwal_strong_pagi": false,
          "strong_terbuka": false,
          "jadwal_strong": [
            {
              "jadwal_ph_id": "jadwal-1",
              "strong_point_nama": "Pos Pantau Kuta",
              "latitude": -8.72,
              "longitude": 115.17,
              "radius_m": 20,
              "jam_mulai": "16:00",
              "jam_selesai": "18:00",
              "sesi": "sore",
              "sudah_masuk": false,
              "sudah_pulang": false,
              "bisa_masuk": true,
              "bisa_pulang": false
            }
          ]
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

    func testPermintaanMeMengirimBearerDanMendekodeSnakeCase() async throws {
        let sesi = FakeSession(accessToken: "akses-1", refreshToken: "segar-1")
        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/auth/me")
            XCTAssertEqual(request.httpMethod, "GET")
            XCTAssertEqual(
                request.value(forHTTPHeaderField: "Authorization"),
                "Bearer akses-1"
            )
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: Self.userJSON
            )
        }

        let klien = buatKlien(sesi)
        let pengguna: User = try await klien.request(.me)

        XCTAssertEqual(pengguna.id, "u1")
        XCTAssertEqual(pengguna.nama, "Budi")
        XCTAssertEqual(pengguna.satkerNama, "Polda Bali")
        XCTAssertEqual(pengguna.roles, ["personel"])
        XCTAssertFalse(pengguna.mustChangePassword)
        XCTAssertNil(pengguna.email)
        XCTAssertEqual(pengguna.peranUtama, "Personel")
    }

    func testErrorEnvelopeMemakaiPesanServer() async {
        let sesi = FakeSession(accessToken: "akses-1", refreshToken: nil)
        StubURLProtocol.setHandler { _ in
            .init(
                statusCode: 422,
                headers: ["Content-Type": "application/json"],
                body: Data(
                    #"{"error":{"code":"validasi","message":"Lokasi di luar radius"}}"#.utf8
                )
            )
        }

        let klien = buatKlien(sesi)
        do {
            let _: User = try await klien.request(.me)
            XCTFail("Permintaan seharusnya gagal")
        } catch let error as ApiError {
            XCTAssertEqual(
                error,
                .http(
                    status: 422,
                    code: "validasi",
                    message: "Lokasi di luar radius"
                )
            )
        } catch {
            XCTFail("Kesalahan tidak terduga: \(error)")
        }
    }

    func testRefreshSekaliSetelah401LaluMengulangPermintaan() async throws {
        let sesi = FakeSession(accessToken: "lama", refreshToken: "segar-1")
        let kunci = NSLock()
        var jumlahMe = 0

        StubURLProtocol.setHandler { request in
            let path = request.url?.path ?? ""
            if path.hasSuffix("/auth/refresh") {
                XCTAssertEqual(request.httpMethod, "POST")
                return .init(
                    statusCode: 200,
                    headers: ["Content-Type": "application/json"],
                    body: Data(
                        #"{"access_token":"baru","refresh_token":"segar-2","token_type":"Bearer","expires_in":900}"#.utf8
                    )
                )
            }

            kunci.lock()
            jumlahMe += 1
            let urutan = jumlahMe
            kunci.unlock()

            if urutan == 1 {
                XCTAssertEqual(
                    request.value(forHTTPHeaderField: "Authorization"),
                    "Bearer lama"
                )
                return .init(
                    statusCode: 401,
                    headers: ["Content-Type": "application/json"],
                    body: Data(
                        #"{"error":{"code":"unauthorized","message":"Token kedaluwarsa"}}"#.utf8
                    )
                )
            }

            XCTAssertEqual(
                request.value(forHTTPHeaderField: "Authorization"),
                "Bearer baru"
            )
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: Self.userJSON
            )
        }

        let klien = buatKlien(sesi)
        let pengguna: User = try await klien.request(.me)

        XCTAssertEqual(pengguna.id, "u1")
        XCTAssertEqual(jumlahMe, 2)

        let permintaan = StubURLProtocol.requests
        XCTAssertEqual(
            permintaan.filter { $0.url?.path.hasSuffix("/auth/me") == true }.count,
            2
        )
        XCTAssertEqual(
            permintaan.filter { $0.url?.path.hasSuffix("/auth/refresh") == true }.count,
            1
        )

        let diperbarui = await sesi.tokenDiperbarui
        XCTAssertEqual(diperbarui.count, 1)
        XCTAssertEqual(diperbarui.first?.0, "baru")
        XCTAssertEqual(diperbarui.first?.1, "segar-2")
    }

    func testRefreshGagalTidakMengulangTanpaBatas() async {
        let sesi = FakeSession(accessToken: "lama", refreshToken: "segar-1")
        StubURLProtocol.setHandler { request in
            let path = request.url?.path ?? ""
            let body = path.hasSuffix("/auth/refresh")
                ? Data(#"{"error":{"code":"unauthorized","message":"Refresh ditolak"}}"#.utf8)
                : Data(#"{"error":{"code":"unauthorized","message":"Token kedaluwarsa"}}"#.utf8)
            return .init(
                statusCode: 401,
                headers: ["Content-Type": "application/json"],
                body: body
            )
        }

        let klien = buatKlien(sesi)
        do {
            let _: User = try await klien.request(.me)
            XCTFail("Permintaan seharusnya gagal")
        } catch let error as ApiError {
            XCTAssertEqual(error.statusCode, 401)
        } catch {
            XCTFail("Kesalahan tidak terduga: \(error)")
        }

        let permintaanMe = StubURLProtocol.requests.filter {
            $0.url?.path.hasSuffix("/auth/me") == true
        }
        XCTAssertEqual(permintaanMe.count, 1)
    }

    func testKesalahanJaringanMemakaiPesanIndonesia() async {
        let sesi = FakeSession(accessToken: "akses-1", refreshToken: nil)
        StubURLProtocol.setHandler { _ in
            throw URLError(.notConnectedToInternet)
        }

        let klien = buatKlien(sesi)
        do {
            let _: User = try await klien.request(.me)
            XCTFail("Permintaan seharusnya gagal")
        } catch let error as ApiError {
            XCTAssertEqual(
                error,
                .network(
                    "Tidak dapat terhubung ke server. Periksa jaringan atau alamat server."
                )
            )
        } catch {
            XCTFail("Kesalahan tidak terduga: \(error)")
        }
    }

    func testLoginRequestMemakaiSnakeCaseDanKanalIOS() async throws {
        let sesi = FakeSession(accessToken: nil, refreshToken: nil)
        let klien = buatKlien(sesi)

        let data = try await klien.encode(
            LoginRequest(
                nrp: "99999991",
                password: "rahasia",
                deviceId: "ios-abc",
                client: "ios"
            )
        )
        let objek = try XCTUnwrap(
            JSONSerialization.jsonObject(with: data) as? [String: Any]
        )

        XCTAssertEqual(objek["nrp"] as? String, "99999991")
        XCTAssertEqual(objek["device_id"] as? String, "ios-abc")
        XCTAssertEqual(objek["client"] as? String, "ios")
        XCTAssertNil(objek["deviceId"])
    }

    func testWaktuTanpaTokenDanUserAgentAplikasi() async throws {
        let sesi = FakeSession(accessToken: "akses-1", refreshToken: nil)
        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/waktu")
            XCTAssertEqual(request.httpMethod, "GET")
            XCTAssertNil(request.value(forHTTPHeaderField: "Authorization"))
            XCTAssertEqual(
                request.value(forHTTPHeaderField: "User-Agent"),
                ApiHeader.userAgent
            )
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: Self.waktuJSON
            )
        }

        let klien = buatKlien(sesi)
        let waktu: WaktuServer = try await klien.request(
            .waktu,
            authenticated: false
        )

        XCTAssertEqual(waktu.epochMs, 1_797_129_090_635)
        XCTAssertEqual(waktu.tanggal, "2026-12-13")
        XCTAssertEqual(waktu.jam, "10:31:30")
        XCTAssertEqual(waktu.zona, "Asia/Makassar")
        XCTAssertFalse(waktu.palsu)
    }

    func testHariIniDanKonteksMendekodeStrongPoint() async throws {
        let sesi = FakeSession(accessToken: "akses-1", refreshToken: nil)
        StubURLProtocol.setHandler { request in
            let path = request.url?.path ?? ""
            if path.hasSuffix("/absensi/hari-ini") {
                return .init(
                    statusCode: 200,
                    headers: ["Content-Type": "application/json"],
                    body: Self.hariIniJSON
                )
            }
            if path.hasSuffix("/absensi/konteks") {
                return .init(
                    statusCode: 200,
                    headers: ["Content-Type": "application/json"],
                    body: Self.konteksJSON
                )
            }
            throw URLError(.badURL)
        }

        let klien = buatKlien(sesi)
        let hariIni: AbsensiHariIni = try await klien.request(.absensiHariIni)
        let konteks: KonteksAbsensi = try await klien.request(.absensiKonteks)

        XCTAssertEqual(hariIni.tanggal, "2026-12-13")
        XCTAssertNil(hariIni.masuk)
        XCTAssertNil(hariIni.pulang)

        XCTAssertEqual(konteks.aksi, "checkin")
        XCTAssertEqual(konteks.bukaKantor, "07:00")
        XCTAssertEqual(konteks.tutupKantor, "15:30")
        XCTAssertTrue(konteks.adaJadwalStrong)
        XCTAssertEqual(konteks.jadwalStrong.count, 1)
        XCTAssertEqual(konteks.jadwalStrong.first?.strongPointNama, "Pos Pantau Kuta")
        XCTAssertEqual(konteks.jadwalStrong.first?.sesi, "sore")
        XCTAssertTrue(konteks.jadwalStrong.first?.bisaMasuk == true)
    }

    func testTitikTerdekatMengirimQueryDanMendekodeRadius() async throws {
        let sesi = FakeSession(accessToken: "akses-1", refreshToken: nil)
        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.url?.path, "/api/v1/absensi/titik-terdekat")
            let komponen = URLComponents(
                url: request.url!,
                resolvingAgainstBaseURL: false
            )
            let query = Dictionary(
                uniqueKeysWithValues: (komponen?.queryItems ?? []).map {
                    ($0.name, $0.value ?? "")
                }
            )
            XCTAssertEqual(query["latitude"], "-8.6500000")
            XCTAssertEqual(query["longitude"], "115.2200000")
            XCTAssertEqual(query["akurasi_m"], "5.0000000")

            let body = Data(
                """
                {
                  "titik": [
                    {
                      "id": "t1",
                      "nama": "Polda Bali",
                      "jenis": "kantor",
                      "latitude": -8.65,
                      "longitude": 115.22,
                      "radius_m": 20,
                      "jarak_m": 10,
                      "is_active": true,
                      "kode": "ABCDEF123456"
                    }
                  ],
                  "terdekat": {
                    "titik_id": "t1",
                    "titik_nama": "Polda Bali",
                    "jarak_m": 10,
                    "radius_m": 20,
                    "dalam_radius": true
                  }
                }
                """.utf8
            )
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: body
            )
        }

        let klien = buatKlien(sesi)
        let hasil: TitikTerdekatResponse = try await klien.request(
            .absensiTitikTerdekat(
                latitude: -8.65,
                longitude: 115.22,
                akurasi: 5
            )
        )

        XCTAssertEqual(hasil.titik.count, 1)
        XCTAssertEqual(hasil.titik.first?.kode, "ABCDEF123456")
        XCTAssertTrue(hasil.terdekat.dalamRadius)
        XCTAssertEqual(hasil.terdekat.radiusM, 20)
    }

    func testAbsensiRequestMemakaiSnakeCaseDanKodeTitik() async throws {
        let sesi = FakeSession(accessToken: nil, refreshToken: nil)
        let klien = buatKlien(sesi)
        let data = try await klien.encode(
            AbsensiRequest(
                clientUuid: "uuid-1",
                jenis: "masuk",
                statusKehadiran: "dinas_kantor",
                capturedAt: "2026-12-13T00:00:00Z",
                latitude: -8.65,
                longitude: 115.22,
                akurasiM: 5,
                isMockSuspect: false,
                isOffline: false,
                deviceId: "ios-1",
                fotoBase64: "abc",
                kodeTitik: "ABCDEF123456",
                kodeApel: nil
            )
        )
        let objek = try XCTUnwrap(
            JSONSerialization.jsonObject(with: data) as? [String: Any]
        )
        XCTAssertEqual(objek["client_uuid"] as? String, "uuid-1")
        XCTAssertEqual(objek["status_kehadiran"] as? String, "dinas_kantor")
        XCTAssertEqual(objek["captured_at"] as? String, "2026-12-13T00:00:00Z")
        XCTAssertEqual(objek["kode_titik"] as? String, "ABCDEF123456")
        XCTAssertEqual(objek["foto_base64"] as? String, "abc")
        XCTAssertEqual(objek["is_offline"] as? Bool, false)
        XCTAssertEqual(objek["device_id"] as? String, "ios-1")
        XCTAssertNil(objek["kodeApel"])
    }

    func testHeaderVersiAplikasiDikirimPadaSetiapPermintaan() async throws {
        let sesi = FakeSession(accessToken: "akses-1", refreshToken: nil)
        StubURLProtocol.setHandler { request in
            XCTAssertEqual(request.value(forHTTPHeaderField: "X-App-Platform"), "ios")
            XCTAssertEqual(request.value(forHTTPHeaderField: "X-App-Channel"), "appstore")
            XCTAssertEqual(
                request.value(forHTTPHeaderField: "X-App-Version-Code"),
                ApiHeader.versionCode
            )
            XCTAssertEqual(
                request.value(forHTTPHeaderField: "X-App-Version-Name"),
                ApiHeader.versionName
            )
            return .init(
                statusCode: 200,
                headers: ["Content-Type": "application/json"],
                body: Self.waktuJSON
            )
        }

        let klien = buatKlien(sesi)
        let waktu: WaktuServer = try await klien.request(.waktu, authenticated: false)
        XCTAssertEqual(waktu.tanggal, "2026-12-13")
    }

    func testRespons426MenghasilkanPerluPembaruan() async {
        let sesi = FakeSession(accessToken: "akses-1", refreshToken: nil)
        StubURLProtocol.setHandler { _ in
            .init(
                statusCode: 426,
                headers: ["Content-Type": "application/json"],
                body: Data(
                    """
                    {"error":{"code":"app_update_required","message":"Versi aplikasi Anda sudah tidak didukung.","platform":"ios","channel":"appstore","min_version_code":4,"min_version_name":"1.0.3","store_url":"https://apps.apple.com/id/app/id6846654876","apk_url":null,"apk_sha256":null}}
                    """.utf8
                )
            )
        }

        let klien = buatKlien(sesi)
        do {
            let _: User = try await klien.request(.me)
            XCTFail("Permintaan seharusnya gagal")
        } catch let error as ApiError {
            guard case .perluPembaruan(let info) = error else {
                XCTFail("Kesalahan tidak sesuai: \(error)")
                return
            }
            XCTAssertEqual(error.statusCode, 426)
            XCTAssertEqual(info.platform, "ios")
            XCTAssertEqual(info.channel, "appstore")
            XCTAssertEqual(info.minVersionCode, 4)
            XCTAssertEqual(info.minVersionName, "1.0.3")
            XCTAssertEqual(
                info.storeUrl,
                "https://apps.apple.com/id/app/id6846654876"
            )
        } catch {
            XCTFail("Kesalahan tidak terduga: \(error)")
        }
    }

    func testRefresh426MenghasilkanPerluPembaruanTanpaMengulang() async {
        let sesi = FakeSession(accessToken: "lama", refreshToken: "segar-1")
        StubURLProtocol.setHandler { request in
            if request.url?.path.hasSuffix("/auth/refresh") == true {
                return .init(
                    statusCode: 426,
                    headers: ["Content-Type": "application/json"],
                    body: Data(
                        """
                        {"error":{"code":"app_update_required","message":"Perbarui aplikasi.","platform":"ios","channel":"appstore","min_version_code":4,"min_version_name":"1.0.3"}}
                        """.utf8
                    )
                )
            }
            return .init(
                statusCode: 401,
                headers: ["Content-Type": "application/json"],
                body: Data(
                    #"{"error":{"code":"unauthorized","message":"Token kedaluwarsa"}}"#.utf8
                )
            )
        }

        let klien = buatKlien(sesi)
        do {
            let _: User = try await klien.request(.me)
            XCTFail("Permintaan seharusnya gagal")
        } catch let error as ApiError {
            guard case .perluPembaruan(let info) = error else {
                XCTFail("Kesalahan tidak sesuai: \(error)")
                return
            }
            XCTAssertEqual(info.minVersionName, "1.0.3")
        } catch {
            XCTFail("Kesalahan tidak terduga: \(error)")
        }

        let permintaanMe = StubURLProtocol.requests.filter {
            $0.url?.path.hasSuffix("/auth/me") == true
        }
        XCTAssertEqual(permintaanMe.count, 1)
        let permintaanRefresh = StubURLProtocol.requests.filter {
            $0.url?.path.hasSuffix("/auth/refresh") == true
        }
        XCTAssertEqual(permintaanRefresh.count, 1)
        XCTAssertEqual(
            permintaanRefresh.first?.value(forHTTPHeaderField: "X-App-Platform"),
            "ios"
        )
        XCTAssertEqual(
            permintaanRefresh.first?.value(forHTTPHeaderField: "X-App-Channel"),
            "appstore"
        )
    }

    private func buatKlien(_ sesi: FakeSession) -> ApiClient {
        let konfigurasi = URLSessionConfiguration.ephemeral
        konfigurasi.protocolClasses = [StubURLProtocol.self]
        let urlSession = URLSession(configuration: konfigurasi)
        return ApiClient(
            baseURL: URL(string: "https://example.test/api/v1/")!,
            session: sesi,
            urlSession: urlSession
        )
    }
}
