import Combine
import Foundation

struct InfoPembaruan: Equatable, Sendable {
    let versiTerbaru: String
    let url: URL
}

/// Pemeriksa versi terbaru di App Store. iOS tidak mengizinkan aplikasi
/// memasang pembaruan sendiri; aplikasi hanya memeriksa versi lalu
/// mengarahkan pengguna ke halaman App Store.
@MainActor
final class PembaruanAplikasi: ObservableObject {
    @Published private(set) var info: InfoPembaruan?

    private let urlSession: URLSession
    private let idApp: String
    private let versiSekarang: String
    private let produksi: Bool
    private var sudahDiperiksa = false

    init(
        urlSession: URLSession = .shared,
        idApp: String = "6846654876",
        versiSekarang: String? = nil,
        produksi: Bool? = nil
    ) {
        self.urlSession = urlSession
        self.idApp = idApp
        self.versiSekarang = versiSekarang
            ?? (Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String)
            ?? "0"
        if let produksi {
            self.produksi = produksi
        } else {
            #if DEBUG
            self.produksi = false
            #else
            self.produksi = Bundle.main.bundleIdentifier == "id.jagradewata.siapbali"
            #endif
        }
    }

    /// Dipanggil sekali saat aplikasi dibuka (production).
    func periksaSekali() async {
        guard produksi, !sudahDiperiksa else { return }
        sudahDiperiksa = true
        guard let url = URL(
            string: "https://itunes.apple.com/lookup?id=\(idApp)&country=id"
        ) else {
            return
        }

        var request = URLRequest(url: url)
        request.timeoutInterval = 15
        request.cachePolicy = .reloadIgnoringLocalCacheData

        guard let (data, response) = try? await urlSession.data(for: request),
              let http = response as? HTTPURLResponse,
              (200..<300).contains(http.statusCode),
              let hasil = Self.parse(data: data),
              Self.versiLebihBaru(hasil.versiTerbaru, daripada: versiSekarang) else {
            return
        }
        info = hasil
    }

    func tutup() {
        info = nil
    }

    static func parse(data: Data) -> InfoPembaruan? {
        struct Respons: Decodable {
            let results: [Item]
        }
        struct Item: Decodable {
            let version: String?
            let trackViewUrl: String?
        }

        guard let respons = try? JSONDecoder().decode(Respons.self, from: data),
              let item = respons.results.first,
              let versi = item.version?.trimmingCharacters(in: .whitespacesAndNewlines),
              !versi.isEmpty,
              let alamat = item.trackViewUrl,
              let url = URL(string: alamat) else {
            return nil
        }
        return InfoPembaruan(versiTerbaru: versi, url: url)
    }

    static func versiLebihBaru(_ baru: String, daripada lama: String) -> Bool {
        func komponen(_ versi: String) -> [Int] {
            versi.trimmingCharacters(in: .whitespacesAndNewlines)
                .split(separator: ".")
                .map { Int($0) ?? 0 }
        }

        let a = komponen(baru)
        let b = komponen(lama)
        let jumlah = max(a.count, b.count)
        for indeks in 0..<jumlah {
            let kiri = indeks < a.count ? a[indeks] : 0
            let kanan = indeks < b.count ? b[indeks] : 0
            if kiri != kanan {
                return kiri > kanan
            }
        }
        return false
    }
}
