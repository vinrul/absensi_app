import Foundation

// ------------------------------------------------------------------- absensi

struct Absensi: Decodable, Identifiable, Sendable, Equatable {
    let id: String
    let tanggal: String
    let jenis: String
    let statusKehadiran: String
    let piketJenis: String?
    let livenessPassed: Bool?
    let jam: String
    let jarakM: Double?
    let dalamRadius: Bool
    let isOffline: Bool
    let isMockSuspect: Bool
    let perluVerifikasi: Bool
    let catatanVerifikator: String?
    let fotoUrl: String?
    let viaApel: Bool
    let titikApelId: String?

    enum CodingKeys: String, CodingKey {
        case id
        case tanggal
        case jenis
        case statusKehadiran = "status_kehadiran"
        case piketJenis = "piket_jenis"
        case livenessPassed = "liveness_passed"
        case jam
        case jarakM = "jarak_m"
        case dalamRadius = "dalam_radius"
        case isOffline = "is_offline"
        case isMockSuspect = "is_mock_suspect"
        case perluVerifikasi = "perlu_verifikasi"
        case catatanVerifikator = "catatan_verifikator"
        case fotoUrl = "foto_url"
        case viaApel = "via_apel"
        case titikApelId = "titik_apel_id"
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        id = try wadah.decode(String.self, forKey: .id)
        tanggal = try wadah.decodeIfPresent(String.self, forKey: .tanggal) ?? ""
        jenis = try wadah.decodeIfPresent(String.self, forKey: .jenis) ?? ""
        statusKehadiran = try wadah.decodeIfPresent(String.self, forKey: .statusKehadiran) ?? ""
        piketJenis = try wadah.decodeIfPresent(String.self, forKey: .piketJenis)
        livenessPassed = try wadah.decodeIfPresent(Bool.self, forKey: .livenessPassed)
        jam = try wadah.decodeIfPresent(String.self, forKey: .jam) ?? ""
        jarakM = try wadah.decodeIfPresent(Double.self, forKey: .jarakM)
        dalamRadius = try wadah.decodeIfPresent(Bool.self, forKey: .dalamRadius) ?? false
        isOffline = try wadah.decodeIfPresent(Bool.self, forKey: .isOffline) ?? false
        isMockSuspect = try wadah.decodeIfPresent(Bool.self, forKey: .isMockSuspect) ?? false
        perluVerifikasi = try wadah.decodeIfPresent(Bool.self, forKey: .perluVerifikasi) ?? false
        catatanVerifikator = try wadah.decodeIfPresent(String.self, forKey: .catatanVerifikator)
        fotoUrl = try wadah.decodeIfPresent(String.self, forKey: .fotoUrl)
        viaApel = try wadah.decodeIfPresent(Bool.self, forKey: .viaApel) ?? false
        titikApelId = try wadah.decodeIfPresent(String.self, forKey: .titikApelId)
    }
}

struct AbsensiHariIni: Decodable, Sendable, Equatable {
    let tanggal: String
    let masuk: Absensi?
    let pulang: Absensi?

    enum CodingKeys: String, CodingKey {
        case tanggal
        case masuk
        case pulang
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        tanggal = try wadah.decodeIfPresent(String.self, forKey: .tanggal) ?? ""
        masuk = try wadah.decodeIfPresent(Absensi.self, forKey: .masuk)
        pulang = try wadah.decodeIfPresent(Absensi.self, forKey: .pulang)
    }
}

// --------------------------------------------------------------- strong point

struct KonteksStrong: Decodable, Identifiable, Sendable, Equatable {
    let jadwalPhId: String
    let strongPointNama: String
    let latitude: Double
    let longitude: Double
    let radiusM: Int
    let jamMulai: String
    let jamSelesai: String
    let sesi: String?
    let sudahMasuk: Bool
    let sudahPulang: Bool
    let bisaMasuk: Bool
    let bisaPulang: Bool
    let sesuaiPenempatan: Bool
    let titikPenempatan: [TitikPenempatan]

    var id: String { jadwalPhId }

    enum CodingKeys: String, CodingKey {
        case jadwalPhId = "jadwal_ph_id"
        case strongPointNama = "strong_point_nama"
        case latitude
        case longitude
        case radiusM = "radius_m"
        case jamMulai = "jam_mulai"
        case jamSelesai = "jam_selesai"
        case sesi
        case sudahMasuk = "sudah_masuk"
        case sudahPulang = "sudah_pulang"
        case bisaMasuk = "bisa_masuk"
        case bisaPulang = "bisa_pulang"
        case sesuaiPenempatan = "sesuai_penempatan"
        case titikPenempatan = "titik_penempatan"
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        jadwalPhId = try wadah.decode(String.self, forKey: .jadwalPhId)
        strongPointNama = try wadah.decodeIfPresent(String.self, forKey: .strongPointNama) ?? ""
        latitude = try wadah.decodeIfPresent(Double.self, forKey: .latitude) ?? 0
        longitude = try wadah.decodeIfPresent(Double.self, forKey: .longitude) ?? 0
        radiusM = try wadah.decodeIfPresent(Int.self, forKey: .radiusM) ?? 20
        jamMulai = try wadah.decodeIfPresent(String.self, forKey: .jamMulai) ?? ""
        jamSelesai = try wadah.decodeIfPresent(String.self, forKey: .jamSelesai) ?? ""
        sesi = try wadah.decodeIfPresent(String.self, forKey: .sesi)
        sudahMasuk = try wadah.decodeIfPresent(Bool.self, forKey: .sudahMasuk) ?? false
        sudahPulang = try wadah.decodeIfPresent(Bool.self, forKey: .sudahPulang) ?? false
        bisaMasuk = try wadah.decodeIfPresent(Bool.self, forKey: .bisaMasuk) ?? false
        bisaPulang = try wadah.decodeIfPresent(Bool.self, forKey: .bisaPulang) ?? false
        sesuaiPenempatan = try wadah.decodeIfPresent(Bool.self, forKey: .sesuaiPenempatan) ?? false
        titikPenempatan = try wadah.decodeIfPresent(
            [TitikPenempatan].self,
            forKey: .titikPenempatan
        ) ?? []
    }
}

struct KonteksAbsensi: Decodable, Sendable, Equatable {
    let tanggal: String
    let jam: String
    let aksi: String
    let jenis: String?
    let statusTerkunci: String?
    let piketJenisTerkunci: String?
    let bolehPendidikan: Bool
    let bisaCheckoutLuar: Bool
    let bisaAlihDinasLuar: Bool
    let catatan: String?
    let bukaKantor: String
    let tutupKantor: String
    let adaJadwalStrong: Bool
    let adaJadwalStrongPagi: Bool
    let strongTerbuka: Bool
    let jadwalStrong: [KonteksStrong]

    enum CodingKeys: String, CodingKey {
        case tanggal
        case jam
        case aksi
        case jenis
        case statusTerkunci = "status_terkunci"
        case piketJenisTerkunci = "piket_jenis_terkunci"
        case bolehPendidikan = "boleh_pendidikan"
        case bisaCheckoutLuar = "bisa_checkout_luar"
        case bisaAlihDinasLuar = "bisa_alih_dinas_luar"
        case catatan
        case bukaKantor = "buka_kantor"
        case tutupKantor = "tutup_kantor"
        case adaJadwalStrong = "ada_jadwal_strong"
        case adaJadwalStrongPagi = "ada_jadwal_strong_pagi"
        case strongTerbuka = "strong_terbuka"
        case jadwalStrong = "jadwal_strong"
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        tanggal = try wadah.decodeIfPresent(String.self, forKey: .tanggal) ?? ""
        jam = try wadah.decodeIfPresent(String.self, forKey: .jam) ?? ""
        aksi = try wadah.decodeIfPresent(String.self, forKey: .aksi) ?? "checkin"
        jenis = try wadah.decodeIfPresent(String.self, forKey: .jenis)
        statusTerkunci = try wadah.decodeIfPresent(String.self, forKey: .statusTerkunci)
        piketJenisTerkunci = try wadah.decodeIfPresent(String.self, forKey: .piketJenisTerkunci)
        bolehPendidikan = try wadah.decodeIfPresent(Bool.self, forKey: .bolehPendidikan) ?? false
        let alihLama = try wadah.decodeIfPresent(Bool.self, forKey: .bisaAlihDinasLuar) ?? false
        bisaAlihDinasLuar = alihLama
        bisaCheckoutLuar = try wadah.decodeIfPresent(Bool.self, forKey: .bisaCheckoutLuar) ?? alihLama
        catatan = try wadah.decodeIfPresent(String.self, forKey: .catatan)
        bukaKantor = try wadah.decodeIfPresent(String.self, forKey: .bukaKantor) ?? "07:00"
        tutupKantor = try wadah.decodeIfPresent(String.self, forKey: .tutupKantor) ?? "15:00"
        adaJadwalStrong = try wadah.decodeIfPresent(Bool.self, forKey: .adaJadwalStrong) ?? false
        adaJadwalStrongPagi = try wadah.decodeIfPresent(Bool.self, forKey: .adaJadwalStrongPagi) ?? false
        strongTerbuka = try wadah.decodeIfPresent(Bool.self, forKey: .strongTerbuka) ?? false
        jadwalStrong = try wadah.decodeIfPresent([KonteksStrong].self, forKey: .jadwalStrong) ?? []
    }
}

// ---------------------------------------------------------------- geofence

struct Geofence: Decodable, Sendable, Equatable {
    let titikId: String?
    let titikNama: String?
    let jarakM: Double?
    let radiusM: Int?
    let dalamRadius: Bool

    enum CodingKeys: String, CodingKey {
        case titikId = "titik_id"
        case titikNama = "titik_nama"
        case jarakM = "jarak_m"
        case radiusM = "radius_m"
        case dalamRadius = "dalam_radius"
    }

    init(
        titikId: String? = nil,
        titikNama: String? = nil,
        jarakM: Double? = nil,
        radiusM: Int? = nil,
        dalamRadius: Bool = false
    ) {
        self.titikId = titikId
        self.titikNama = titikNama
        self.jarakM = jarakM
        self.radiusM = radiusM
        self.dalamRadius = dalamRadius
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        titikId = try wadah.decodeIfPresent(String.self, forKey: .titikId)
        titikNama = try wadah.decodeIfPresent(String.self, forKey: .titikNama)
        jarakM = try wadah.decodeIfPresent(Double.self, forKey: .jarakM)
        radiusM = try wadah.decodeIfPresent(Int.self, forKey: .radiusM)
        dalamRadius = try wadah.decodeIfPresent(Bool.self, forKey: .dalamRadius) ?? false
    }
}

struct TitikDinas: Decodable, Identifiable, Sendable, Equatable {
    let id: String
    let nama: String
    let jenis: String
    let latitude: Double
    let longitude: Double
    let radiusM: Int
    let jarakM: Double?
    let isActive: Bool
    let kode: String?

    enum CodingKeys: String, CodingKey {
        case id
        case nama
        case jenis
        case latitude
        case longitude
        case radiusM = "radius_m"
        case jarakM = "jarak_m"
        case isActive = "is_active"
        case kode
    }

    init(
        id: String,
        nama: String,
        jenis: String = "kantor",
        latitude: Double,
        longitude: Double,
        radiusM: Int = 20,
        jarakM: Double? = nil,
        isActive: Bool = true,
        kode: String? = nil
    ) {
        self.id = id
        self.nama = nama
        self.jenis = jenis
        self.latitude = latitude
        self.longitude = longitude
        self.radiusM = radiusM
        self.jarakM = jarakM
        self.isActive = isActive
        self.kode = kode
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        id = try wadah.decode(String.self, forKey: .id)
        nama = try wadah.decodeIfPresent(String.self, forKey: .nama) ?? ""
        jenis = try wadah.decodeIfPresent(String.self, forKey: .jenis) ?? "kantor"
        latitude = try wadah.decodeIfPresent(Double.self, forKey: .latitude) ?? 0
        longitude = try wadah.decodeIfPresent(Double.self, forKey: .longitude) ?? 0
        radiusM = try wadah.decodeIfPresent(Int.self, forKey: .radiusM) ?? 20
        jarakM = try wadah.decodeIfPresent(Double.self, forKey: .jarakM)
        isActive = try wadah.decodeIfPresent(Bool.self, forKey: .isActive) ?? true
        kode = try wadah.decodeIfPresent(String.self, forKey: .kode)
    }
}

struct TitikApel: Decodable, Identifiable, Sendable, Equatable {
    let id: String
    let nama: String
    let latitude: Double
    let longitude: Double
    let radiusM: Int
    let isActive: Bool
    let kode: String?

    enum CodingKeys: String, CodingKey {
        case id
        case nama
        case latitude
        case longitude
        case radiusM = "radius_m"
        case isActive = "is_active"
        case kode
    }

    init(
        id: String,
        nama: String,
        latitude: Double,
        longitude: Double,
        radiusM: Int = 20,
        isActive: Bool = true,
        kode: String? = nil
    ) {
        self.id = id
        self.nama = nama
        self.latitude = latitude
        self.longitude = longitude
        self.radiusM = radiusM
        self.isActive = isActive
        self.kode = kode
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        id = try wadah.decode(String.self, forKey: .id)
        nama = try wadah.decodeIfPresent(String.self, forKey: .nama) ?? ""
        latitude = try wadah.decodeIfPresent(Double.self, forKey: .latitude) ?? 0
        longitude = try wadah.decodeIfPresent(Double.self, forKey: .longitude) ?? 0
        radiusM = try wadah.decodeIfPresent(Int.self, forKey: .radiusM) ?? 20
        isActive = try wadah.decodeIfPresent(Bool.self, forKey: .isActive) ?? true
        kode = try wadah.decodeIfPresent(String.self, forKey: .kode)
    }

    var sebagaiTitikDinas: TitikDinas {
        TitikDinas(
            id: id,
            nama: nama,
            jenis: "apel",
            latitude: latitude,
            longitude: longitude,
            radiusM: radiusM,
            isActive: isActive,
            kode: kode
        )
    }
}

struct TitikTerdekatResponse: Decodable, Sendable, Equatable {
    let titik: [TitikDinas]
    let terdekat: Geofence

    enum CodingKeys: String, CodingKey {
        case titik
        case terdekat
    }

    init(titik: [TitikDinas] = [], terdekat: Geofence = Geofence()) {
        self.titik = titik
        self.terdekat = terdekat
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        titik = try wadah.decodeIfPresent([TitikDinas].self, forKey: .titik) ?? []
        terdekat = try wadah.decodeIfPresent(Geofence.self, forKey: .terdekat) ?? Geofence()
    }
}

// -------------------------------------------------------------------- request

struct AbsensiRequest: Encodable, Sendable {
    let clientUuid: String
    let jenis: String
    let statusKehadiran: String
    let capturedAt: String
    let latitude: Double?
    let longitude: Double?
    let akurasiM: Double?
    let isMockSuspect: Bool
    let isOffline: Bool
    let deviceId: String?
    let fotoBase64: String?
    let kodeTitik: String?
    let kodeApel: String?
    var checkoutLuar: Bool? = nil
    var piketJenis: String? = nil
    var livenessPassed: Bool? = nil
    var livenessChallenge: String? = nil
    var livenessSkor: Double? = nil

    enum CodingKeys: String, CodingKey {
        case clientUuid = "client_uuid"
        case jenis
        case statusKehadiran = "status_kehadiran"
        case capturedAt = "captured_at"
        case latitude
        case longitude
        case akurasiM = "akurasi_m"
        case isMockSuspect = "is_mock_suspect"
        case isOffline = "is_offline"
        case deviceId = "device_id"
        case fotoBase64 = "foto_base64"
        case kodeTitik = "kode_titik"
        case kodeApel = "kode_apel"
        case checkoutLuar = "checkout_luar"
        case piketJenis = "piket_jenis"
        case livenessPassed = "liveness_passed"
        case livenessChallenge = "liveness_challenge"
        case livenessSkor = "liveness_skor"
    }
}

struct AbsensiResponse: Decodable, Sendable, Equatable {
    let data: Absensi
    let geofence: Geofence
    let serverTime: String
    let aksi: String

    enum CodingKeys: String, CodingKey {
        case data
        case geofence
        case serverTime = "server_time"
        case aksi
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        data = try wadah.decode(Absensi.self, forKey: .data)
        geofence = try wadah.decodeIfPresent(Geofence.self, forKey: .geofence) ?? Geofence()
        serverTime = try wadah.decodeIfPresent(String.self, forKey: .serverTime) ?? ""
        aksi = try wadah.decodeIfPresent(String.self, forKey: .aksi) ?? "checkin"
    }
}

// ---------------------------------------------------------------- waktu server

struct WaktuServer: Decodable, Sendable, Equatable {
    let epochMs: Int64
    let tanggal: String
    let jam: String
    let zona: String
    let palsu: Bool

    enum CodingKeys: String, CodingKey {
        case epochMs = "epoch_ms"
        case tanggal
        case jam
        case zona
        case palsu
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        epochMs = try wadah.decodeIfPresent(Int64.self, forKey: .epochMs) ?? 0
        tanggal = try wadah.decodeIfPresent(String.self, forKey: .tanggal) ?? ""
        jam = try wadah.decodeIfPresent(String.self, forKey: .jam) ?? ""
        zona = try wadah.decodeIfPresent(String.self, forKey: .zona) ?? "Asia/Makassar"
        palsu = try wadah.decodeIfPresent(Bool.self, forKey: .palsu) ?? false
    }
}
