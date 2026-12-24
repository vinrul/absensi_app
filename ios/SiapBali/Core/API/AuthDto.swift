import Foundation

// ---------------------------------------------------------------- autentikasi

struct LoginRequest: Encodable, Sendable {
    let nrp: String
    let password: String
    let deviceId: String?
    let client: String

    enum CodingKeys: String, CodingKey {
        case nrp
        case password
        case deviceId = "device_id"
        case client
    }
}

struct LoginResponse: Decodable, Sendable {
    let accessToken: String
    let refreshToken: String
    let tokenType: String?
    let expiresIn: Int?
    let user: User

    enum CodingKeys: String, CodingKey {
        case accessToken = "access_token"
        case refreshToken = "refresh_token"
        case tokenType = "token_type"
        case expiresIn = "expires_in"
        case user
    }
}

struct RefreshRequest: Encodable, Sendable {
    let refreshToken: String

    enum CodingKeys: String, CodingKey {
        case refreshToken = "refresh_token"
    }
}

struct TokenResponse: Decodable, Sendable {
    let accessToken: String
    let refreshToken: String
    let tokenType: String?
    let expiresIn: Int?

    enum CodingKeys: String, CodingKey {
        case accessToken = "access_token"
        case refreshToken = "refresh_token"
        case tokenType = "token_type"
        case expiresIn = "expires_in"
    }
}

struct UbahPasswordRequest: Encodable, Sendable {
    let oldPassword: String
    let newPassword: String

    enum CodingKeys: String, CodingKey {
        case oldPassword = "old_password"
        case newPassword = "new_password"
    }
}

struct UbahProfilRequest: Encodable, Sendable {
    let nama: String?
    let pangkat: String?
    let jabatan: String?
    let phone: String?
    let email: String?
}

struct FotoWajah: Decodable, Identifiable, Sendable, Equatable {
    let id: String
    let fotoUrl: String
    let createdAt: String

    enum CodingKeys: String, CodingKey {
        case id
        case fotoUrl = "foto_url"
        case createdAt = "created_at"
    }
}

/// Berkas foto wajah yang siap diunggah lewat multipart.
struct BerkasFotoWajah: Sendable {
    let data: Data
    let nama: String
    let mime: String
}

struct ApiErrorBody: Decodable, Sendable {
    let error: ApiErrorDetail
}

struct ApiErrorDetail: Decodable, Sendable {
    let code: String?
    let message: String?
    let platform: String?
    let channel: String?
    let minVersionCode: Int?
    let minVersionName: String?
    let storeUrl: String?
    let apkUrl: String?
    let apkSha256: String?

    enum CodingKeys: String, CodingKey {
        case code
        case message
        case platform
        case channel
        case minVersionCode = "min_version_code"
        case minVersionName = "min_version_name"
        case storeUrl = "store_url"
        case apkUrl = "apk_url"
        case apkSha256 = "apk_sha256"
    }
}

// -------------------------------------------------------------------- pengguna

struct User: Codable, Identifiable, Sendable, Equatable {
    let id: String
    let nrp: String?
    let username: String?
    let jenisAkun: String
    let nama: String
    let pangkat: String
    let jabatan: String
    let satkerId: String
    let satkerNama: String
    let satkerLevel: String
    let roles: [String]
    let mustChangePassword: Bool
    let atasanId: String?
    let email: String?
    let phone: String?
    let fotoUrl: String?

    enum CodingKeys: String, CodingKey {
        case id
        case nrp
        case username
        case jenisAkun = "jenis_akun"
        case nama
        case pangkat
        case jabatan
        case satkerId = "satker_id"
        case satkerNama = "satker_nama"
        case satkerLevel = "satker_level"
        case roles
        case mustChangePassword = "must_change_password"
        case atasanId = "atasan_id"
        case email
        case phone
        case fotoUrl = "foto_url"
    }

    init(
        id: String,
        nrp: String? = nil,
        username: String? = nil,
        jenisAkun: String = "personel",
        nama: String,
        pangkat: String = "",
        jabatan: String = "",
        satkerId: String = "",
        satkerNama: String = "",
        satkerLevel: String = "",
        roles: [String] = [],
        mustChangePassword: Bool = false,
        atasanId: String? = nil,
        email: String? = nil,
        phone: String? = nil,
        fotoUrl: String? = nil
    ) {
        self.id = id
        self.nrp = nrp
        self.username = username
        self.jenisAkun = jenisAkun
        self.nama = nama
        self.pangkat = pangkat
        self.jabatan = jabatan
        self.satkerId = satkerId
        self.satkerNama = satkerNama
        self.satkerLevel = satkerLevel
        self.roles = roles
        self.mustChangePassword = mustChangePassword
        self.atasanId = atasanId
        self.email = email
        self.phone = phone
        self.fotoUrl = fotoUrl
    }

    init(from decoder: Decoder) throws {
        let wadah = try decoder.container(keyedBy: CodingKeys.self)
        id = try wadah.decode(String.self, forKey: .id)
        nrp = try wadah.decodeIfPresent(String.self, forKey: .nrp)
        username = try wadah.decodeIfPresent(String.self, forKey: .username)
        jenisAkun = try wadah.decodeIfPresent(String.self, forKey: .jenisAkun) ?? "personel"
        nama = try wadah.decodeIfPresent(String.self, forKey: .nama) ?? ""
        pangkat = try wadah.decodeIfPresent(String.self, forKey: .pangkat) ?? ""
        jabatan = try wadah.decodeIfPresent(String.self, forKey: .jabatan) ?? ""
        satkerId = try wadah.decodeIfPresent(String.self, forKey: .satkerId) ?? ""
        satkerNama = try wadah.decodeIfPresent(String.self, forKey: .satkerNama) ?? ""
        satkerLevel = try wadah.decodeIfPresent(String.self, forKey: .satkerLevel) ?? ""
        roles = try wadah.decodeIfPresent([String].self, forKey: .roles) ?? []
        mustChangePassword = try wadah.decodeIfPresent(Bool.self, forKey: .mustChangePassword) ?? false
        atasanId = try wadah.decodeIfPresent(String.self, forKey: .atasanId)
        email = try wadah.decodeIfPresent(String.self, forKey: .email)
        phone = try wadah.decodeIfPresent(String.self, forKey: .phone)
        fotoUrl = try wadah.decodeIfPresent(String.self, forKey: .fotoUrl)
    }

    func encode(to encoder: Encoder) throws {
        var wadah = encoder.container(keyedBy: CodingKeys.self)
        try wadah.encode(id, forKey: .id)
        try wadah.encodeIfPresent(nrp, forKey: .nrp)
        try wadah.encodeIfPresent(username, forKey: .username)
        try wadah.encode(jenisAkun, forKey: .jenisAkun)
        try wadah.encode(nama, forKey: .nama)
        try wadah.encode(pangkat, forKey: .pangkat)
        try wadah.encode(jabatan, forKey: .jabatan)
        try wadah.encode(satkerId, forKey: .satkerId)
        try wadah.encode(satkerNama, forKey: .satkerNama)
        try wadah.encode(satkerLevel, forKey: .satkerLevel)
        try wadah.encode(roles, forKey: .roles)
        try wadah.encode(mustChangePassword, forKey: .mustChangePassword)
        try wadah.encodeIfPresent(atasanId, forKey: .atasanId)
        try wadah.encodeIfPresent(email, forKey: .email)
        try wadah.encodeIfPresent(phone, forKey: .phone)
        try wadah.encodeIfPresent(fotoUrl, forKey: .fotoUrl)
    }

    var peranUtama: String {
        if roles.contains(where: { $0.hasPrefix("pimpinan") }) {
            return "Pimpinan"
        }
        if roles.contains(where: { $0.hasPrefix("admin") }) {
            return "Admin"
        }
        if roles.contains("atasan") {
            return "Atasan Langsung"
        }
        return "Personel"
    }
}
