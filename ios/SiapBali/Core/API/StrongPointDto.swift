import Foundation

// ---------------------------------------------------------------- jadwal PH

struct TitikPenempatan: Decodable, Identifiable, Sendable, Equatable {
    let id: String
    let nama: String
    let latitude: Double
    let longitude: Double
    let radiusM: Int

    enum CodingKeys: String, CodingKey {
        case id
        case nama
        case latitude
        case longitude
        case radiusM = "radius_m"
    }

    init(
        id: String,
        nama: String,
        latitude: Double,
        longitude: Double,
        radiusM: Int = 20
    ) {
        self.id = id
        self.nama = nama
        self.latitude = latitude
        self.longitude = longitude
        self.radiusM = radiusM
    }
}

struct JadwalPhSaya: Decodable, Identifiable, Sendable, Equatable {
    let id: String
    let satkerId: String
    let strongPointId: String
    let strongPointNama: String
    let latitude: Double
    let longitude: Double
    let radiusM: Int
    let tanggal: String
    let jamMulai: String
    let jamSelesai: String
    let sesi: String?
    let regu: String?
    let catatan: String?
    let peran: String?
    let sesuaiPenempatan: Bool
    let titikPenempatan: [TitikPenempatan]

    enum CodingKeys: String, CodingKey {
        case id
        case satkerId = "satker_id"
        case strongPointId = "strong_point_id"
        case strongPointNama = "strong_point_nama"
        case latitude
        case longitude
        case radiusM = "radius_m"
        case tanggal
        case jamMulai = "jam_mulai"
        case jamSelesai = "jam_selesai"
        case sesi
        case regu
        case catatan
        case peran
        case sesuaiPenempatan = "sesuai_penempatan"
        case titikPenempatan = "titik_penempatan"
    }

    init(
        id: String,
        satkerId: String = "",
        strongPointId: String = "",
        strongPointNama: String,
        latitude: Double,
        longitude: Double,
        radiusM: Int = 20,
        tanggal: String,
        jamMulai: String,
        jamSelesai: String,
        sesi: String? = nil,
        regu: String? = nil,
        catatan: String? = nil,
        peran: String? = nil,
        sesuaiPenempatan: Bool = false,
        titikPenempatan: [TitikPenempatan] = []
    ) {
        self.id = id
        self.satkerId = satkerId
        self.strongPointId = strongPointId
        self.strongPointNama = strongPointNama
        self.latitude = latitude
        self.longitude = longitude
        self.radiusM = radiusM
        self.tanggal = tanggal
        self.jamMulai = jamMulai
        self.jamSelesai = jamSelesai
        self.sesi = sesi
        self.regu = regu
        self.catatan = catatan
        self.peran = peran
        self.sesuaiPenempatan = sesuaiPenempatan
        self.titikPenempatan = titikPenempatan
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        id = try wadah.decode(String.self, forKey: .id)
        satkerId = try wadah.decodeIfPresent(String.self, forKey: .satkerId) ?? ""
        strongPointId = try wadah.decodeIfPresent(String.self, forKey: .strongPointId) ?? ""
        strongPointNama = try wadah.decodeIfPresent(String.self, forKey: .strongPointNama) ?? ""
        latitude = try wadah.decodeIfPresent(Double.self, forKey: .latitude) ?? 0
        longitude = try wadah.decodeIfPresent(Double.self, forKey: .longitude) ?? 0
        radiusM = try wadah.decodeIfPresent(Int.self, forKey: .radiusM) ?? 20
        tanggal = try wadah.decodeIfPresent(String.self, forKey: .tanggal) ?? ""
        jamMulai = try wadah.decodeIfPresent(String.self, forKey: .jamMulai) ?? ""
        jamSelesai = try wadah.decodeIfPresent(String.self, forKey: .jamSelesai) ?? ""
        sesi = try wadah.decodeIfPresent(String.self, forKey: .sesi)
        regu = try wadah.decodeIfPresent(String.self, forKey: .regu)
        catatan = try wadah.decodeIfPresent(String.self, forKey: .catatan)
        peran = try wadah.decodeIfPresent(String.self, forKey: .peran)
        sesuaiPenempatan = try wadah.decodeIfPresent(Bool.self, forKey: .sesuaiPenempatan) ?? false
        titikPenempatan = try wadah.decodeIfPresent(
            [TitikPenempatan].self,
            forKey: .titikPenempatan
        ) ?? []
    }
}

// --------------------------------------------------------------- absensi PH

struct AbsensiPh: Decodable, Identifiable, Sendable, Equatable {
    let id: String
    let jadwalPhId: String
    let personelId: String
    let personelNama: String
    let personelNrp: String
    let strongPointId: String
    let strongPointNama: String
    let satkerId: String
    let jenis: String
    let capturedAt: String
    let jam: String
    let latitude: Double?
    let longitude: Double?
    let akurasiM: Double?
    let jarakM: Double?
    let dalamRadius: Bool
    let fotoUrl: String?
    let isOffline: Bool
    let isMockSuspect: Bool
    let perluVerifikasi: Bool
    let verifiedAt: String?
    let catatanVerifikator: String?
    let menitTelat: Int
    let menitPulangCepat: Int
    let lanjutStatus: String?

    enum CodingKeys: String, CodingKey {
        case id
        case jadwalPhId = "jadwal_ph_id"
        case personelId = "personel_id"
        case personelNama = "personel_nama"
        case personelNrp = "personel_nrp"
        case strongPointId = "strong_point_id"
        case strongPointNama = "strong_point_nama"
        case satkerId = "satker_id"
        case jenis
        case capturedAt = "captured_at"
        case jam
        case latitude
        case longitude
        case akurasiM = "akurasi_m"
        case jarakM = "jarak_m"
        case dalamRadius = "dalam_radius"
        case fotoUrl = "foto_url"
        case isOffline = "is_offline"
        case isMockSuspect = "is_mock_suspect"
        case perluVerifikasi = "perlu_verifikasi"
        case verifiedAt = "verified_at"
        case catatanVerifikator = "catatan_verifikator"
        case menitTelat = "menit_telat"
        case menitPulangCepat = "menit_pulang_cepat"
        case lanjutStatus = "lanjut_status"
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        id = try wadah.decode(String.self, forKey: .id)
        jadwalPhId = try wadah.decode(String.self, forKey: .jadwalPhId)
        personelId = try wadah.decodeIfPresent(String.self, forKey: .personelId) ?? ""
        personelNama = try wadah.decodeIfPresent(String.self, forKey: .personelNama) ?? ""
        personelNrp = try wadah.decodeIfPresent(String.self, forKey: .personelNrp) ?? ""
        strongPointId = try wadah.decodeIfPresent(String.self, forKey: .strongPointId) ?? ""
        strongPointNama = try wadah.decodeIfPresent(String.self, forKey: .strongPointNama) ?? ""
        satkerId = try wadah.decodeIfPresent(String.self, forKey: .satkerId) ?? ""
        jenis = try wadah.decodeIfPresent(String.self, forKey: .jenis) ?? ""
        capturedAt = try wadah.decodeIfPresent(String.self, forKey: .capturedAt) ?? ""
        jam = try wadah.decodeIfPresent(String.self, forKey: .jam) ?? ""
        latitude = try wadah.decodeIfPresent(Double.self, forKey: .latitude)
        longitude = try wadah.decodeIfPresent(Double.self, forKey: .longitude)
        akurasiM = try wadah.decodeIfPresent(Double.self, forKey: .akurasiM)
        jarakM = try wadah.decodeIfPresent(Double.self, forKey: .jarakM)
        dalamRadius = try wadah.decodeIfPresent(Bool.self, forKey: .dalamRadius) ?? false
        fotoUrl = try wadah.decodeIfPresent(String.self, forKey: .fotoUrl)
        isOffline = try wadah.decodeIfPresent(Bool.self, forKey: .isOffline) ?? false
        isMockSuspect = try wadah.decodeIfPresent(Bool.self, forKey: .isMockSuspect) ?? false
        perluVerifikasi = try wadah.decodeIfPresent(Bool.self, forKey: .perluVerifikasi) ?? false
        verifiedAt = try wadah.decodeIfPresent(String.self, forKey: .verifiedAt)
        catatanVerifikator = try wadah.decodeIfPresent(String.self, forKey: .catatanVerifikator)
        menitTelat = try wadah.decodeIfPresent(Int.self, forKey: .menitTelat) ?? 0
        menitPulangCepat = try wadah.decodeIfPresent(Int.self, forKey: .menitPulangCepat) ?? 0
        lanjutStatus = try wadah.decodeIfPresent(String.self, forKey: .lanjutStatus)
    }
}

// ------------------------------------------------------------------ request

struct AbsensiPhRequest: Encodable, Sendable, Equatable {
    let clientUuid: String
    let jadwalPhId: String
    let jenis: String
    let capturedAt: String
    let latitude: Double?
    let longitude: Double?
    let akurasiM: Double?
    let isMockSuspect: Bool
    let isOffline: Bool
    let fotoBase64: String?
    let lanjutStatus: String?
    let livenessPassed: Bool?
    let livenessChallenge: String?
    let livenessSkor: Double?

    enum CodingKeys: String, CodingKey {
        case clientUuid = "client_uuid"
        case jadwalPhId = "jadwal_ph_id"
        case jenis
        case capturedAt = "captured_at"
        case latitude
        case longitude
        case akurasiM = "akurasi_m"
        case isMockSuspect = "is_mock_suspect"
        case isOffline = "is_offline"
        case fotoBase64 = "foto_base64"
        case lanjutStatus = "lanjut_status"
        case livenessPassed = "liveness_passed"
        case livenessChallenge = "liveness_challenge"
        case livenessSkor = "liveness_skor"
    }
}
