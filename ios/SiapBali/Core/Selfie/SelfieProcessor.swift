import Foundation
import UIKit

struct HasilSelfie: Sendable, Equatable {
    let base64: String
    let ukuranKb: Int
}

enum SelfieError: LocalizedError {
    case wajahTidakTerdeteksi
    case wajahTerlaluKecil
    case gagalMemproses
    case fotoTerlaluBesar

    var errorDescription: String? {
        switch self {
        case .wajahTidakTerdeteksi:
            return "Wajah tidak terdeteksi. Ambil selfie ulang dengan wajah terlihat jelas."
        case .wajahTerlaluKecil:
            return "Wajah terlalu kecil. Dekatkan kamera lalu ambil ulang."
        case .gagalMemproses:
            return "Foto tidak dapat diproses. Coba ambil ulang."
        case .fotoTerlaluBesar:
            return "Ukuran foto melebihi 5 MB. Coba ambil ulang."
        }
    }
}

enum SelfieProcessor {
    static func proses(_ gambar: UIImage) throws -> HasilSelfie {
        let diproses = gambar.dinormalisasiDanDicerminkan()
        guard let cgImage = diproses.cgImage else {
            throw SelfieError.gagalMemproses
        }

        guard let kotak = try? FaceDetector.deteksiTerbesar(pada: cgImage) else {
            throw SelfieError.wajahTidakTerdeteksi
        }
        guard max(kotak.width, kotak.height) >= 0.12 else {
            throw SelfieError.wajahTerlaluKecil
        }

        let area = SelfieCrop.areaPotong(
            kotakWajahTernormalisasi: kotak,
            ukuranGambar: CGSize(width: cgImage.width, height: cgImage.height)
        )
        guard area.width > 0,
              area.height > 0,
              let wajahCG = cgImage.cropping(to: area) else {
            throw SelfieError.gagalMemproses
        }

        let potongan = UIImage(cgImage: wajahCG)
        let kecil = potongan.diperkecil(maksSisi: 640)
        guard let data = kecil.jpegData(compressionQuality: 0.8) else {
            throw SelfieError.gagalMemproses
        }
        guard data.count <= 5 * 1024 * 1024 else {
            throw SelfieError.fotoTerlaluBesar
        }

        return HasilSelfie(
            base64: data.base64EncodedString(),
            ukuranKb: max(1, data.count / 1024)
        )
    }
}

enum FotoWajahError: LocalizedError {
    case wajahTidakTerdeteksi
    case wajahTerlaluKecil
    case bukanGambar
    case gagalMemproses
    case fotoTerlaluBesar

    var errorDescription: String? {
        switch self {
        case .wajahTidakTerdeteksi:
            return "Wajah tidak terdeteksi. Pilih foto yang menampilkan wajah dengan jelas dan menghadap kamera."
        case .wajahTerlaluKecil:
            return "Wajah terlalu kecil. Pilih foto dengan wajah yang lebih besar dan jelas."
        case .bukanGambar:
            return "Berkas yang dipilih bukan gambar yang valid."
        case .gagalMemproses:
            return "Foto wajah tidak dapat diproses. Coba lagi."
        case .fotoTerlaluBesar:
            return "Ukuran foto wajah melebihi 5 MB setelah dipotong."
        }
    }
}

/// Deteksi wajah lalu potong persegi di sekitar wajah untuk foto referensi face match.
enum FotoWajahProcessor {
    private static let ukuranMinimal: CGFloat = 0.08
    private static let maksSisi: CGFloat = 640
    private static let kualitasJpeg: CGFloat = 0.85
    private static let batasByte = 5 * 1_024 * 1_024

    static func proses(_ gambar: UIImage) throws -> Data {
        let diproses = gambar.dinormalisasiTanpaCermin()
        guard let cgImage = diproses.cgImage else {
            throw FotoWajahError.gagalMemproses
        }
        guard let kotak = try? FaceDetector.deteksiTerbesar(pada: cgImage) else {
            throw FotoWajahError.wajahTidakTerdeteksi
        }
        guard max(kotak.width, kotak.height) >= ukuranMinimal else {
            throw FotoWajahError.wajahTerlaluKecil
        }

        let area = SelfieCrop.areaPotongReferensi(
            kotakWajahTernormalisasi: kotak,
            ukuranGambar: CGSize(width: cgImage.width, height: cgImage.height)
        )
        guard area.width > 0,
              area.height > 0,
              let wajahCG = cgImage.cropping(to: area) else {
            throw FotoWajahError.gagalMemproses
        }

        let potongan = UIImage(cgImage: wajahCG)
        let kecil = potongan.diperkecil(maksSisi: maksSisi)
        guard let data = kecil.jpegData(compressionQuality: kualitasJpeg) else {
            throw FotoWajahError.gagalMemproses
        }
        guard data.count <= batasByte else {
            throw FotoWajahError.fotoTerlaluBesar
        }
        return data
    }
}

/// Geometri crop wajah. Vision memakai koordinat ternormalisasi dengan origin
/// kiri-bawah, sedangkan CGImage memakai origin kiri-atas.
enum SelfieCrop {
    static func areaPotong(
        kotakWajahTernormalisasi kotak: CGRect,
        ukuranGambar: CGSize
    ) -> CGRect {
        let lebar = ukuranGambar.width
        let tinggi = ukuranGambar.height
        guard lebar > 0, tinggi > 0,
              kotak.width > 0, kotak.height > 0 else {
            return .zero
        }

        let wajah = CGRect(
            x: kotak.minX * lebar,
            y: (1 - kotak.maxY) * tinggi,
            width: kotak.width * lebar,
            height: kotak.height * tinggi
        )

        let marginX = wajah.width * 0.45
        let marginY = wajah.height * 0.55
        let area = CGRect(
            x: wajah.minX - marginX,
            y: wajah.minY - marginY,
            width: wajah.width + (marginX * 2),
            height: wajah.height + (marginY * 2)
        ).intersection(CGRect(origin: .zero, size: ukuranGambar))

        guard !area.isNull, !area.isEmpty else {
            return .zero
        }

        let toleransiPiksel: CGFloat = 0.000_001
        let kiri = floor(area.minX + toleransiPiksel)
        let atas = floor(area.minY + toleransiPiksel)
        let kanan = ceil(area.maxX - toleransiPiksel)
        let bawah = ceil(area.maxY - toleransiPiksel)
        let lebarAkhir = max(1, kanan - kiri)
        let tinggiAkhir = max(1, bawah - atas)

        return CGRect(
            x: kiri,
            y: atas,
            width: min(lebarAkhir, lebar - kiri),
            height: min(tinggiAkhir, tinggi - atas)
        )
    }

    /// Potong persegi di sekitar wajah (1,6x sisi wajah terbesar), tetap di dalam gambar.
    static func areaPotongReferensi(
        kotakWajahTernormalisasi kotak: CGRect,
        ukuranGambar: CGSize
    ) -> CGRect {
        let lebar = ukuranGambar.width
        let tinggi = ukuranGambar.height
        guard lebar > 0, tinggi > 0,
              kotak.width > 0, kotak.height > 0 else {
            return .zero
        }

        let wajah = CGRect(
            x: kotak.minX * lebar,
            y: (1 - kotak.maxY) * tinggi,
            width: kotak.width * lebar,
            height: kotak.height * tinggi
        )
        let sisiMaks = min(max(wajah.width, wajah.height) * 1.6, min(lebar, tinggi))
        guard sisiMaks > 0 else { return .zero }

        let kiri = min(max(wajah.midX - sisiMaks / 2, 0), lebar - sisiMaks)
        let atas = min(max(wajah.midY - sisiMaks / 2, 0), tinggi - sisiMaks)
        let toleransi: CGFloat = 0.000_001
        let x = floor(kiri + toleransi)
        let y = floor(atas + toleransi)
        let kanan = ceil(kiri + sisiMaks - toleransi)
        let bawah = ceil(atas + sisiMaks - toleransi)
        let lebarAkhir = max(1, min(kanan - x, lebar - x))
        let tinggiAkhir = max(1, min(bawah - y, tinggi - y))
        return CGRect(x: x, y: y, width: lebarAkhir, height: tinggiAkhir)
    }
}

extension UIImage {
    private func perenderGambar(ukuran: CGSize, skala: CGFloat) -> UIGraphicsImageRenderer {
        let format = UIGraphicsImageRendererFormat()
        format.scale = skala
        return UIGraphicsImageRenderer(size: ukuran, format: format)
    }

    func dinormalisasiTanpaCermin() -> UIImage {
        if imageOrientation == .up { return self }
        let ukuran = size
        let renderer = perenderGambar(ukuran: ukuran, skala: scale)
        return renderer.image { _ in
            draw(in: CGRect(origin: .zero, size: ukuran))
        }
    }

    func dinormalisasiDanDicerminkan() -> UIImage {
        let ukuran = size
        let renderer = perenderGambar(ukuran: ukuran, skala: scale)
        return renderer.image { konteks in
            konteks.cgContext.translateBy(x: ukuran.width, y: 0)
            konteks.cgContext.scaleBy(x: -1, y: 1)
            draw(in: CGRect(origin: .zero, size: ukuran))
        }
    }

    func diperkecil(maksSisi: CGFloat) -> UIImage {
        let sisiTerpanjang = max(size.width, size.height)
        guard sisiTerpanjang > maksSisi, sisiTerpanjang > 0 else {
            return self
        }
        let skala = maksSisi / sisiTerpanjang
        let ukuranBaru = CGSize(
            width: max(1, size.width * skala),
            height: max(1, size.height * skala)
        )
        let renderer = perenderGambar(ukuran: ukuranBaru, skala: 1)
        return renderer.image { _ in
            draw(in: CGRect(origin: .zero, size: ukuranBaru))
        }
    }
}
