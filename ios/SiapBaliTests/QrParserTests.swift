import XCTest
@testable import SiapBali

final class QrParserTests: XCTestCase {
    func testParseTitikDenganSpasiDanHurufKecil() {
        let hasil = QrParser.parse("  siapbali:titik:4b4fbb1e4567  ")
        XCTAssertEqual(hasil, QrAbsensi(kode: "4B4FBB1E4567", apel: false))
    }

    func testParseApel() {
        let hasil = QrParser.parse("SIAPBALI:APEL:ABCDEF123456")
        XCTAssertEqual(hasil, QrAbsensi(kode: "ABCDEF123456", apel: true))
    }

    func testPrefixTidakDikenalDitolak() {
        XCTAssertNil(QrParser.parse("SIAPBALI:LAIN:ABCDEF123456"))
        XCTAssertNil(QrParser.parse("https://example.com"))
        XCTAssertNil(QrParser.parse(nil))
        XCTAssertNil(QrParser.parse(""))
    }

    func testPanjangKodeHarusDuaBelas() {
        XCTAssertNil(QrParser.parse("SIAPBALI:TITIK:ABCDEF12345"))
        XCTAssertNil(QrParser.parse("SIAPBALI:TITIK:ABCDEF1234567"))
    }

    func testHanyaHeksadesimal() {
        XCTAssertNil(QrParser.parse("SIAPBALI:TITIK:ABCDEF12345G"))
        XCTAssertNil(QrParser.parse("SIAPBALI:TITIK:ABCDEF-23456"))
    }

    func testValidasiKodeManual() {
        XCTAssertEqual(QrParser.validasiKode(" 4b4fbb1e4567 "), "4B4FBB1E4567")
        XCTAssertNil(QrParser.validasiKode("4B4FBB1E456"))
        XCTAssertNil(QrParser.validasiKode("ZZZZZZZZZZZZ"))
    }

    func testManualMembangunQr() {
        XCTAssertEqual(
            QrParser.manual(kode: "abcdef123456", apel: true),
            QrAbsensi(kode: "ABCDEF123456", apel: true)
        )
        XCTAssertNil(QrParser.manual(kode: "pendek", apel: false))
    }

    func testKodeDenganSpasiDiTengahDitolak() {
        XCTAssertNil(QrParser.parse("SIAPBALI:TITIK:ABCDEF 23456"))
        XCTAssertNil(QrParser.validasiKode("ABCDEF 23456"))
    }

    func testPrefixGandaTanpaKodeValidDitolak() {
        XCTAssertNil(QrParser.parse("SIAPBALI:TITIK:SIAPBALI:TITIK:ABCDEF123456"))
    }
}
