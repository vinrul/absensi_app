import Foundation

/// Payload penolakan HTTP 426 saat versi aplikasi di bawah minimum.
struct InfoPembaruanWajib: Equatable, Sendable {
    let message: String
    let platform: String
    let channel: String
    let minVersionCode: Int
    let minVersionName: String
    let storeUrl: String?
    let apkUrl: String?
    let apkSha256: String?

    static func pesan(minVersionName: String) -> String {
        "Versi aplikasi Anda sudah tidak didukung. Silakan perbarui SIAP Bali ke versi \(minVersionName)."
    }
}

/// Kesalahan yang dapat ditampilkan ke pengguna.
enum ApiError: Error, LocalizedError, Equatable {
    case network(String)
    case http(status: Int, code: String?, message: String)
    case perluPembaruan(InfoPembaruanWajib)
    case decoding(String)
    case invalidResponse
    case unauthorized

    var errorDescription: String? {
        switch self {
        case .network(let pesan):
            return pesan
        case .http(_, _, let pesan):
            return pesan
        case .perluPembaruan(let info):
            return info.message
        case .decoding(let pesan):
            return "Respons server tidak dapat dibaca: \(pesan)"
        case .invalidResponse:
            return "Respons server tidak valid"
        case .unauthorized:
            return "Sesi berakhir, silakan login kembali"
        }
    }

    var statusCode: Int? {
        switch self {
        case .http(let status, _, _):
            return status
        case .perluPembaruan:
            return 426
        case .unauthorized:
            return 401
        default:
            return nil
        }
    }

    /// Baca payload 426 `app_update_required` dari body respons.
    static func infoPembaruan(dari data: Data) -> InfoPembaruanWajib? {
        guard let body = try? JSONDecoder().decode(ApiErrorBody.self, from: data) else {
            return nil
        }
        let detail = body.error
        let pesan = detail.message?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        return InfoPembaruanWajib(
            message: pesan.isEmpty
                ? "Versi aplikasi Anda sudah tidak didukung. Silakan perbarui SIAP Bali."
                : pesan,
            platform: detail.platform ?? ApiHeader.platform,
            channel: detail.channel ?? ApiHeader.channel,
            minVersionCode: detail.minVersionCode ?? 0,
            minVersionName: detail.minVersionName ?? "",
            storeUrl: detail.storeUrl,
            apkUrl: detail.apkUrl,
            apkSha256: detail.apkSha256
        )
    }
}
