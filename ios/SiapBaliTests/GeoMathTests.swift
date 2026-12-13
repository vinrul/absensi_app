import XCTest
@testable import SiapBali

final class GeoMathTests: XCTestCase {
    func testTitikSamaMenghasilkanNol() {
        XCTAssertEqual(
            GeoMath.jarakMeter(
                latitude1: -8.65,
                longitude1: 115.22,
                latitude2: -8.65,
                longitude2: 115.22
            ),
            0,
            accuracy: 0.001
        )
    }

    func testSatuDerajatLintangSekitarSeratusSebelasKilometer() {
        let jarak = GeoMath.jarakMeter(
            latitude1: 0,
            longitude1: 0,
            latitude2: 1,
            longitude2: 0
        )
        XCTAssertEqual(jarak, 111_195, accuracy: 500)
    }

    func testBatasRadiusDuaPuluhMeter() {
        let jarak = GeoMath.jarakMeter(
            latitude1: -8.650000,
            longitude1: 115.220000,
            latitude2: -8.650180,
            longitude2: 115.220000
        )
        XCTAssertGreaterThan(jarak, 19)
        XCTAssertLessThan(jarak, 21)
    }

    func testArahTimurBaratSimetris() {
        let timur = GeoMath.jarakMeter(
            latitude1: -8.65,
            longitude1: 115.22,
            latitude2: -8.65,
            longitude2: 115.23
        )
        let barat = GeoMath.jarakMeter(
            latitude1: -8.65,
            longitude1: 115.22,
            latitude2: -8.65,
            longitude2: 115.21
        )
        XCTAssertEqual(timur, barat, accuracy: 0.001)
    }

    func testRadiusMemakaiToleransiAkurasi() {
        XCTAssertTrue(
            GeoMath.dalamRadius(
                jarakMeter: 27,
                akurasiMeter: 10,
                radiusMeter: 20
            )
        )
        XCTAssertFalse(
            GeoMath.dalamRadius(
                jarakMeter: 45,
                akurasiMeter: 2,
                radiusMeter: 20
            )
        )
    }

    func testAkurasiTidakValidTidakMenambahToleransi() {
        XCTAssertFalse(
            GeoMath.dalamRadius(
                jarakMeter: 25,
                akurasiMeter: -5,
                radiusMeter: 20
            )
        )
    }

    func testJarakLintangDanBujurBervariasi() {
        let jarak = GeoMath.jarakMeter(
            latitude1: -8.65,
            longitude1: 115.22,
            latitude2: -8.66,
            longitude2: 115.23
        )
        XCTAssertGreaterThan(jarak, 1_000)
        XCTAssertLessThan(jarak, 2_000)
    }
}
