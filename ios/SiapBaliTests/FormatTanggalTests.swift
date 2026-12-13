import XCTest
@testable import SiapBali

final class FormatTanggalTests: XCTestCase {
    func testFormatPanjangIndonesia() {
        XCTAssertEqual(
            FormatTanggal.panjang("2026-12-13"),
            "Minggu, 13 Desember 2026"
        )
    }

    func testFormatPendek() {
        XCTAssertEqual(FormatTanggal.pendek("2026-12-13"), "13 Des 2026")
    }

    func testRentangBulanSama() {
        XCTAssertEqual(
            FormatTanggal.rentang(dari: "2026-12-01", sampai: "2026-12-13"),
            "1–13 Desember 2026"
        )
    }

    func testRentangBedaBulan() {
        XCTAssertEqual(
            FormatTanggal.rentang(dari: "2026-12-28", sampai: "2027-01-03"),
            "28 Des 2026 – 3 Jan 2027"
        )
    }

    func testQueryStringMemakaiZonaWITA() {
        let waktu = WaktuWITA.dateDariISO("2026-12-13T23:30:00Z")!
        XCTAssertEqual(FormatTanggal.queryString(waktu), "2026-12-14")
    }

    func testAwalBulan() {
        let waktu = WaktuWITA.dateDariISO("2026-12-13T02:00:00Z")!
        XCTAssertEqual(
            FormatTanggal.queryString(FormatTanggal.awalBulan(waktu)),
            "2026-12-01"
        )
    }
}
