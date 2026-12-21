import XCTest
@testable import SiapBali

final class LivenessTests: XCTestCase {
    private func sampel(
        ada: Bool = true,
        cukup: Bool = true,
        rasio: CGFloat? = nil,
        arah: Int = 0
    ) -> SampelLiveness {
        SampelLiveness(
            adaWajah: ada,
            cukup: cukup,
            rasioMata: rasio,
            arahTengok: arah
        )
    }

    private func kalibrasiTerbuka(
        _ pelacak: PelacakLiveness,
        rasio: CGFloat = 0.30,
        jumlah: Int = 4
    ) {
        for _ in 0..<jumlah {
            XCTAssertFalse(pelacak.proses(sampel(rasio: rasio)))
        }
        XCTAssertEqual(pelacak.langkah, 0)
    }

    func testKedipLaluTengokDanSebaliknyaLulus() {
        let pelacak = PelacakLiveness()
        kalibrasiTerbuka(pelacak)

        // Tutup lalu buka mata (kedip).
        XCTAssertFalse(pelacak.proses(sampel(rasio: 0.12)))
        XCTAssertEqual(pelacak.langkah, 0)
        XCTAssertTrue(pelacak.proses(sampel(rasio: 0.30)))
        XCTAssertEqual(pelacak.langkah, 1)

        // Tengok ke satu sisi.
        XCTAssertTrue(pelacak.proses(sampel(arah: 1)))
        XCTAssertEqual(pelacak.langkah, 2)

        // Arah yang sama tidak dihitung; harus arah sebaliknya.
        XCTAssertFalse(pelacak.proses(sampel(arah: 1)))
        XCTAssertFalse(pelacak.selesai)

        XCTAssertTrue(pelacak.proses(sampel(arah: -1)))
        XCTAssertTrue(pelacak.selesai)
        XCTAssertEqual(pelacak.langkah, 3)
    }

    func testKedipAdaptifUntukRasioMataRendah() {
        let pelacak = PelacakLiveness()
        // Rasio mata terbuka rendah (mis. memakai kacamata) tetap terkalibrasi.
        kalibrasiTerbuka(pelacak, rasio: 0.18)

        XCTAssertFalse(pelacak.proses(sampel(rasio: 0.07)))
        XCTAssertEqual(pelacak.langkah, 0)
        XCTAssertTrue(pelacak.proses(sampel(rasio: 0.18)))
        XCTAssertEqual(pelacak.langkah, 1)
    }

    func testBaselineMenyesuaikanSaatRasioBerubah() {
        let pelacak = PelacakLiveness()
        kalibrasiTerbuka(pelacak, rasio: 0.32)

        // Rasio terbuka turun (mis. kacamata dilepas) dan baseline mengikuti.
        for _ in 0..<5 {
            XCTAssertFalse(pelacak.proses(sampel(rasio: 0.20)))
        }
        XCTAssertEqual(pelacak.langkah, 0)

        XCTAssertFalse(pelacak.proses(sampel(rasio: 0.06)))
        XCTAssertTrue(pelacak.proses(sampel(rasio: 0.20)))
        XCTAssertEqual(pelacak.langkah, 1)
    }

    func testRasioMataNilDiabaikan() {
        let pelacak = PelacakLiveness()
        kalibrasiTerbuka(pelacak)

        XCTAssertFalse(pelacak.proses(sampel(rasio: nil)))
        XCTAssertFalse(pelacak.proses(sampel(rasio: 0.30)))
        XCTAssertEqual(pelacak.langkah, 0)

        XCTAssertFalse(pelacak.proses(sampel(rasio: 0.10)))
        XCTAssertTrue(pelacak.proses(sampel(rasio: 0.30)))
        XCTAssertEqual(pelacak.langkah, 1)
    }

    func testTengokTanpaKedipTidakMaju() {
        let pelacak = PelacakLiveness()
        kalibrasiTerbuka(pelacak)
        XCTAssertFalse(pelacak.proses(sampel(arah: 1)))
        XCTAssertEqual(pelacak.langkah, 0)
    }

    func testSampelTanpaWajahAtauTidakCukupDiabaikan() {
        let pelacak = PelacakLiveness()
        XCTAssertFalse(pelacak.proses(sampel(ada: false, rasio: 0.05)))
        XCTAssertFalse(pelacak.proses(sampel(cukup: false, rasio: 0.05)))
        XCTAssertFalse(pelacak.proses(sampel(ada: false, arah: 1)))
        XCTAssertEqual(pelacak.langkah, 0)

        kalibrasiTerbuka(pelacak)
        XCTAssertFalse(pelacak.proses(sampel(rasio: 0.10)))
        XCTAssertTrue(pelacak.proses(sampel(rasio: 0.30)))
        XCTAssertEqual(pelacak.langkah, 1)
    }

    func testResetMengembalikanLangkah() {
        let pelacak = PelacakLiveness()
        kalibrasiTerbuka(pelacak)
        XCTAssertFalse(pelacak.proses(sampel(rasio: 0.10)))
        XCTAssertTrue(pelacak.proses(sampel(rasio: 0.30)))
        XCTAssertEqual(pelacak.langkah, 1)

        pelacak.reset()
        XCTAssertEqual(pelacak.langkah, 0)
        XCTAssertFalse(pelacak.selesai)
        XCTAssertFalse(pelacak.proses(sampel(rasio: 0.30)))
        XCTAssertEqual(pelacak.langkah, 0)
    }
}
