import Foundation

/// Header yang dipakai semua permintaan API.
enum ApiHeader {
    static let platform = "ios"
    static let channel = "appstore"

    static var versionName: String {
        let nilai = (
            Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
        ).trimmingCharacters(in: .whitespacesAndNewlines)
        return nilai.isEmpty ? "0" : nilai
    }

    static var versionCode: String {
        let nilai = (
            Bundle.main.object(forInfoDictionaryKey: "CFBundleVersion") as? String ?? ""
        ).trimmingCharacters(in: .whitespacesAndNewlines)
        return nilai.isEmpty ? "0" : nilai
    }

    /// Cloudflare di VPS memblokir User-Agent generik; gunakan identitas aplikasi.
    static var userAgent: String {
        "SIAPBali/\(versionName) (iOS)"
    }

    static var headers: [String: String] {
        [
            "User-Agent": userAgent,
            "X-App-Platform": platform,
            "X-App-Channel": channel,
            "X-App-Version-Code": versionCode,
            "X-App-Version-Name": versionName
        ]
    }
}

/// Endpoint autentikasi yang dipakai pada Tahap 1.
enum Endpoint: Sendable {
    case login
    case refresh
    case me
    case logout
    case changePassword
    case ubahProfil
    case fotoProfil(id: String)
    case fotoWajah
    case unggahFotoWajah
    case hapusFotoWajah(id: String)
    case berkas(path: String)
    case waktu
    case absensiHariIni
    case absensiKonteks
    case absensi
    case absensiSaya(dari: String, sampai: String)
    case absensiTitikTerdekat(latitude: Double, longitude: Double, akurasi: Double)
    case titikApelKode(kode: String)
    case phJadwalSaya(dari: String, sampai: String)
    case phAbsensiSaya(dari: String, sampai: String)
    case phAbsensi
    case pushToken
    case hapusPushToken
    case versiAplikasi

    var method: String {
        switch self {
        case .login, .refresh, .logout, .changePassword, .absensi, .phAbsensi,
             .unggahFotoWajah, .pushToken:
            return "POST"
        case .ubahProfil:
            return "PATCH"
        case .hapusFotoWajah, .hapusPushToken:
            return "DELETE"
        case .me, .waktu, .absensiHariIni, .absensiKonteks, .absensiSaya,
             .absensiTitikTerdekat, .titikApelKode, .fotoProfil,
             .phJadwalSaya, .phAbsensiSaya, .fotoWajah, .berkas, .versiAplikasi:
            return "GET"
        }
    }

    var path: String {
        switch self {
        case .login:
            return "auth/login"
        case .refresh:
            return "auth/refresh"
        case .me:
            return "auth/me"
        case .logout:
            return "auth/logout"
        case .changePassword:
            return "auth/change-password"
        case .ubahProfil:
            return "auth/profile"
        case .fotoProfil(let id):
            return "auth/foto/\(id)"
        case .fotoWajah, .unggahFotoWajah:
            return "foto-wajah"
        case .hapusFotoWajah(let id):
            return "foto-wajah/\(id)"
        case .berkas(let path):
            return path
        case .waktu:
            return "waktu"
        case .absensiHariIni:
            return "absensi/hari-ini"
        case .absensiKonteks:
            return "absensi/konteks"
        case .absensi:
            return "absensi"
        case .absensiSaya:
            return "absensi/saya"
        case .absensiTitikTerdekat:
            return "absensi/titik-terdekat"
        case .titikApelKode(let kode):
            return "titik-apel/kode/\(kode)"
        case .phJadwalSaya:
            return "ph/jadwal/saya"
        case .phAbsensiSaya:
            return "ph/absensi/saya"
        case .phAbsensi:
            return "ph/absensi"
        case .pushToken, .hapusPushToken:
            return "push/token"
        case .versiAplikasi:
            return "aplikasi/versi"
        }
    }

    var queryItems: [URLQueryItem] {
        switch self {
        case .absensiTitikTerdekat(let latitude, let longitude, let akurasi):
            return [
                URLQueryItem(name: "latitude", value: Self.angka(latitude)),
                URLQueryItem(name: "longitude", value: Self.angka(longitude)),
                URLQueryItem(name: "akurasi_m", value: Self.angka(akurasi))
            ]
        case .absensiSaya(let dari, let sampai),
             .phJadwalSaya(let dari, let sampai),
             .phAbsensiSaya(let dari, let sampai):
            return [
                URLQueryItem(name: "dari", value: dari),
                URLQueryItem(name: "sampai", value: sampai)
            ]
        case .versiAplikasi:
            return [
                URLQueryItem(name: "platform", value: ApiHeader.platform),
                URLQueryItem(name: "channel", value: ApiHeader.channel)
            ]
        default:
            return []
        }
    }

    private static func angka(_ nilai: Double) -> String {
        String(
            format: "%.7f",
            locale: Locale(identifier: "en_US_POSIX"),
            nilai
        )
    }
}
