import Combine
import Foundation

/// Respons kebijakan versi dari `GET /api/v1/aplikasi/versi`.
struct VersiAplikasiResponse: Decodable, Sendable {
    let platform: String
    let channel: String
    let minVersionCode: Int
    let minVersionName: String
    let latestVersionCode: Int
    let latestVersionName: String
    let penegakanAktif: Bool
    let wajibUpdate: Bool
    let storeUrl: String?
    let apkUrl: String?
    let apkSha256: String?
    let apkSizeBytes: Int64?
    let catatanRilis: String?

    enum CodingKeys: String, CodingKey {
        case platform
        case channel
        case minVersionCode = "min_version_code"
        case minVersionName = "min_version_name"
        case latestVersionCode = "latest_version_code"
        case latestVersionName = "latest_version_name"
        case penegakanAktif = "penegakan_aktif"
        case wajibUpdate = "wajib_update"
        case storeUrl = "store_url"
        case apkUrl = "apk_url"
        case apkSha256 = "apk_sha256"
        case apkSizeBytes = "apk_size_bytes"
        case catatanRilis = "catatan_rilis"
    }
}

/// Status pembaruan wajib global. Diisi dari 426 atau pemeriksaan `/aplikasi/versi`.
@MainActor
final class StatusPembaruan: ObservableObject {
    @Published private(set) var wajib: InfoPembaruanWajib?

    func catat(_ info: InfoPembaruanWajib) {
        if wajib != info {
            wajib = info
        }
    }

    func bersihkan() {
        wajib = nil
    }

    /// Periksa kebijakan versi ke server saat aplikasi dibuka.
    func periksa(api: ApiClient) async {
        guard let data: VersiAplikasiResponse = try? await api.request(
            .versiAplikasi,
            authenticated: false
        ) else {
            return
        }
        guard data.penegakanAktif else { return }
        let kode = Int(ApiHeader.versionCode) ?? 0
        if data.wajibUpdate || kode < data.minVersionCode {
            catat(
                InfoPembaruanWajib(
                    message: InfoPembaruanWajib.pesan(minVersionName: data.minVersionName),
                    platform: data.platform,
                    channel: data.channel,
                    minVersionCode: data.minVersionCode,
                    minVersionName: data.minVersionName,
                    storeUrl: data.storeUrl,
                    apkUrl: data.apkUrl,
                    apkSha256: data.apkSha256
                )
            )
        }
    }
}
