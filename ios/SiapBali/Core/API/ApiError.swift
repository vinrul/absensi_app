import Foundation

/// Kesalahan yang dapat ditampilkan ke pengguna.
enum ApiError: Error, LocalizedError, Equatable {
    case network(String)
    case http(status: Int, code: String?, message: String)
    case decoding(String)
    case invalidResponse
    case unauthorized

    var errorDescription: String? {
        switch self {
        case .network(let pesan):
            return pesan
        case .http(_, _, let pesan):
            return pesan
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
        case .unauthorized:
            return 401
        default:
            return nil
        }
    }
}
