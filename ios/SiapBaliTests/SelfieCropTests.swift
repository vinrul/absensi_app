import XCTest
@testable import SiapBali

final class SelfieCropTests: XCTestCase {
    func testCropMenambahkanMarginSekitarWajah() {
        let area = SelfieCrop.areaPotong(
            kotakWajahTernormalisasi: CGRect(x: 0.4, y: 0.4, width: 0.2, height: 0.2),
            ukuranGambar: CGSize(width: 1_000, height: 1_000)
        )

        XCTAssertEqual(area, CGRect(x: 310, y: 290, width: 380, height: 420))
    }

    func testCropMengikutiUkuranGambarNonPersegi() {
        let area = SelfieCrop.areaPotong(
            kotakWajahTernormalisasi: CGRect(x: 0.4, y: 0.4, width: 0.2, height: 0.2),
            ukuranGambar: CGSize(width: 800, height: 1_200)
        )

        XCTAssertEqual(area, CGRect(x: 248, y: 348, width: 304, height: 504))
    }

    func testCropDipotongKeTepiGambar() {
        let area = SelfieCrop.areaPotong(
            kotakWajahTernormalisasi: CGRect(x: 0.02, y: 0.02, width: 0.1, height: 0.1),
            ukuranGambar: CGSize(width: 1_000, height: 1_000)
        )

        XCTAssertEqual(area, CGRect(x: 0, y: 825, width: 165, height: 175))
    }

    func testCropInvalidMenghasilkanNol() {
        XCTAssertEqual(
            SelfieCrop.areaPotong(
                kotakWajahTernormalisasi: .zero,
                ukuranGambar: CGSize(width: 1_000, height: 1_000)
            ),
            .zero
        )
    }

    func testPerkecilMenghasilkanPikselSesuaiMaksSisi() {
        let gambar = gambarUji(lebar: 1_920, tinggi: 1_440)
        let kecil = gambar.diperkecil(maksSisi: 640)

        XCTAssertEqual(kecil.cgImage?.width, 640)
        XCTAssertEqual(kecil.cgImage?.height, 480)
    }

    func testNormalisasiTidakMemperbesarDimensiPiksel() {
        let gambar = gambarUji(lebar: 300, tinggi: 200)
        let normal = gambar.dinormalisasiDanDicerminkan()

        XCTAssertEqual(normal.cgImage?.width, 300)
        XCTAssertEqual(normal.cgImage?.height, 200)
    }

    private func gambarUji(lebar: Int, tinggi: Int) -> UIImage {
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        let renderer = UIGraphicsImageRenderer(
            size: CGSize(width: lebar, height: tinggi),
            format: format
        )
        return renderer.image { konteks in
            UIColor.systemBlue.setFill()
            konteks.fill(CGRect(x: 0, y: 0, width: lebar, height: tinggi))
        }
    }
}
