import Foundation

/// Konfigurasi alamat API.
///
/// Nilai diambil dari Info.plist yang diisi lewat xcconfig. Scheme, host, dan
/// path dipisah agar URL penuh tidak ditulis di xcconfig.
struct APIConfiguration: Sendable, Equatable {
    let baseURL: URL

    static let productionBaseURL = URL(string: "https://absensi.jagradewata.id/api/v1/")!

    init(baseURL: URL) {
        var teks = baseURL.absoluteString
        if !teks.hasSuffix("/") {
            teks += "/"
        }
        self.baseURL = URL(string: teks) ?? baseURL
    }

    static func fromBundle(_ bundle: Bundle = .main) -> APIConfiguration {
        let scheme = teksDari(bundle, kunci: "API_SCHEME")
        let host = teksDari(bundle, kunci: "API_HOST")
        let path = teksDari(bundle, kunci: "API_PATH")

        guard let scheme, !scheme.isEmpty, let host, !host.isEmpty else {
            return APIConfiguration(baseURL: productionBaseURL)
        }

        let pathMentah = path?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        let pathNormal = pathMentah.isEmpty ? "/api/v1" : pathMentah
        let pathDenganSlash = pathNormal.hasPrefix("/") ? pathNormal : "/\(pathNormal)"

        var komponen = URLComponents()
        komponen.scheme = scheme
        komponen.host = host
        komponen.path = pathDenganSlash

        guard let url = komponen.url else {
            return APIConfiguration(baseURL: productionBaseURL)
        }
        return APIConfiguration(baseURL: url)
    }

    private static func teksDari(_ bundle: Bundle, kunci: String) -> String? {
        (bundle.object(forInfoDictionaryKey: kunci) as? String)?
            .trimmingCharacters(in: .whitespacesAndNewlines)
    }
}
