import Foundation
import UIKit

enum FotoProfilError: LocalizedError {
    case bukanGambar
    case gagalMemproses
    case terlaluBesar

    var errorDescription: String? {
        switch self {
        case .bukanGambar:
            return "Berkas yang dipilih bukan gambar yang valid."
        case .gagalMemproses:
            return "Foto profil tidak dapat diproses. Coba pilih foto lain."
        case .terlaluBesar:
            return "Foto profil melebihi 5 MB setelah dikompres."
        }
    }
}

/// Menyiapkan foto profil: orientasi benar, maksimal 1024 px, JPEG ≤ 5 MB.
enum FotoProfil {
    static func proses(_ data: Data) throws -> Data {
        guard let gambar = UIImage(data: data) else {
            throw FotoProfilError.bukanGambar
        }
        let kecil = diperkecil(gambar, maksSisi: 1_024)

        for kualitas in stride(from: 0.9, through: 0.5, by: -0.1) {
            guard let jpeg = kecil.jpegData(compressionQuality: kualitas) else {
                throw FotoProfilError.gagalMemproses
            }
            if jpeg.count <= 5 * 1_024 * 1_024 {
                return jpeg
            }
        }
        throw FotoProfilError.terlaluBesar
    }

    private static func diperkecil(_ gambar: UIImage, maksSisi: CGFloat) -> UIImage {
        let sisiTerpanjang = max(gambar.size.width, gambar.size.height)
        guard sisiTerpanjang > maksSisi, sisiTerpanjang > 0 else {
            return gambar
        }
        let skala = maksSisi / sisiTerpanjang
        let ukuran = CGSize(
            width: max(1, gambar.size.width * skala),
            height: max(1, gambar.size.height * skala)
        )
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        let renderer = UIGraphicsImageRenderer(size: ukuran, format: format)
        return renderer.image { _ in
            gambar.draw(in: CGRect(origin: .zero, size: ukuran))
        }
    }
}
