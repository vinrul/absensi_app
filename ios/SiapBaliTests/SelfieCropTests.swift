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
}
