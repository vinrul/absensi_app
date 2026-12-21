import Foundation

/// Metadata active liveness yang dikirim bersama selfie absensi.
struct HasilLiveness: Equatable, Sendable {
    let lulus: Bool
    let tantangan: String?
    let skor: Double?

    static let lulusKedipTengok = HasilLiveness(
        lulus: true,
        tantangan: "kedip_tengok",
        skor: 1.0
    )
    static let belum = HasilLiveness(lulus: false, tantangan: "kedip_tengok", skor: 0)
}

/// Sinyal liveness dari satu frame kamera.
struct SampelLiveness: Equatable, Sendable {
    let adaWajah: Bool
    let cukup: Bool
    let mataTertutup: Bool
    let mataTerbuka: Bool
    /// -1 / +1 bila kepala menoleh ke salah satu sisi, 0 bila di tengah.
    let arahTengok: Int

    static let tanpaWajah = SampelLiveness(
        adaWajah: false,
        cukup: false,
        mataTertutup: false,
        mataTerbuka: false,
        arahTengok: 0
    )
}

/// Mesin status tantangan liveness:
///   langkah 0 = kedip (tutup lalu buka mata)
///   langkah 1 = tengok ke salah satu sisi
///   langkah 2 = tengok ke sisi sebaliknya
///   langkah 3 = selesai
final class PelacakLiveness {
    private(set) var langkah = 0
    private var sudahTutup = false
    private var arahPertama = 0

    var selesai: Bool { langkah >= 3 }

    func reset() {
        langkah = 0
        sudahTutup = false
        arahPertama = 0
    }

    /// @return `true` bila langkah tantangan berubah.
    @discardableResult
    func proses(_ sampel: SampelLiveness) -> Bool {
        guard sampel.adaWajah, sampel.cukup else { return false }
        switch langkah {
        case 0:
            if sampel.mataTertutup {
                sudahTutup = true
            } else if sudahTutup && sampel.mataTerbuka {
                langkah = 1
                sudahTutup = false
                return true
            }
        case 1:
            if sampel.arahTengok != 0 {
                arahPertama = sampel.arahTengok
                langkah = 2
                return true
            }
        case 2:
            if sampel.arahTengok == -arahPertama {
                langkah = 3
                return true
            }
        default:
            break
        }
        return false
    }
}
