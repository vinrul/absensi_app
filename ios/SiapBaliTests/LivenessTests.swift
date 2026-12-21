import XCTest
@testable import SiapBali

final class LivenessTests: XCTestCase {
    private func sampel(
        ada: Bool = true,
        cukup: Bool = true,
        tutup: Bool = false,
        buka: Bool = false,
        arah: Int = 0
    ) -> SampelLiveness {
        SampelLiveness(
            adaWajah: ada,
            cukup: cukup,
            mataTertutup: tutup,
            mataTerbuka: buka,
            arahTengok: arah
        )
    }

    func testKedipLaluTengokDanSebaliknyaLulus() {
        let pelacak = PelacakLiveness()

        XCTAssertFalse(pelacak.proses(sampel(buka: true)))
        XCTAssertEqual(pelacak.langkah, 0)

        // Tutup lalu buka mata (kedip).
        XCTAssertFalse(pelacak.proses(sampel(tutup: true)))
        XCTAssertTrue(pelacak.proses(sampel(buka: true)))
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

    func testTengokTanpaKedipTidakMaju() {
        let pelacak = PelacakLiveness()
        XCTAssertFalse(pelacak.proses(sampel(arah: 1)))
        XCTAssertEqual(pelacak.langkah, 0)
    }

    func testSampelTanpaWajahAtauTidakCukupDiabaikan() {
        let pelacak = PelacakLiveness()
        XCTAssertFalse(pelacak.proses(sampel(ada: false, tutup: true)))
        XCTAssertFalse(pelacak.proses(sampel(cukup: false, tutup: true)))
        XCTAssertEqual(pelacak.langkah, 0)
    }

    func testResetMengembalikanLangkah() {
        let pelacak = PelacakLiveness()
        pelacak.proses(sampel(tutup: true))
        pelacak.proses(sampel(buka: true))
        XCTAssertEqual(pelacak.langkah, 1)
        pelacak.reset()
        XCTAssertEqual(pelacak.langkah, 0)
        XCTAssertFalse(pelacak.selesai)
    }
}
