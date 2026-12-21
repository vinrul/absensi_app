import CoreGraphics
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
    /// Rasio tinggi/lebar area mata. `nil` bila landmark mata tidak tersedia.
    let rasioMata: CGFloat?
    /// -1 / +1 bila kepala menoleh ke salah satu sisi, 0 bila di tengah.
    let arahTengok: Int

    static let tanpaWajah = SampelLiveness(
        adaWajah: false,
        cukup: false,
        rasioMata: nil,
        arahTengok: 0
    )
}

/// Mesin status tantangan liveness:
///   langkah 0 = kedip (tutup lalu buka mata)
///   langkah 1 = tengok ke salah satu sisi
///   langkah 2 = tengok ke sisi sebaliknya
///   langkah 3 = selesai
///
/// Deteksi kedip memakai ambang adaptif terhadap median rasio mata terakhir,
/// bukan angka absolut, agar tetap bekerja untuk bentuk mata dan kacamata berbeda.
final class PelacakLiveness {
    private static let kapasitasRiwayat = 9
    private static let minimalSampelKalibrasi = 3
    private static let faktorTutup: CGFloat = 0.60
    private static let faktorBuka: CGFloat = 0.80

    private var riwayatRasio: [CGFloat] = []
    private(set) var langkah = 0
    private var sudahTutup = false
    private var arahPertama = 0

    var selesai: Bool { langkah >= 3 }

    func reset() {
        langkah = 0
        sudahTutup = false
        arahPertama = 0
        riwayatRasio.removeAll(keepingCapacity: true)
    }

    /// @return `true` bila langkah tantangan berubah.
    @discardableResult
    func proses(_ sampel: SampelLiveness) -> Bool {
        guard sampel.adaWajah, sampel.cukup else { return false }
        switch langkah {
        case 0:
            return prosesKedip(sampel.rasioMata)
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

    private func prosesKedip(_ rasioMata: CGFloat?) -> Bool {
        guard let rasio = rasioMata, rasio.isFinite, rasio >= 0 else { return false }

        riwayatRasio.append(rasio)
        if riwayatRasio.count > Self.kapasitasRiwayat {
            riwayatRasio.removeFirst(riwayatRasio.count - Self.kapasitasRiwayat)
        }
        guard riwayatRasio.count >= Self.minimalSampelKalibrasi else { return false }

        let acuan = median(riwayatRasio)
        if rasio < acuan * Self.faktorTutup {
            sudahTutup = true
        } else if sudahTutup && rasio > acuan * Self.faktorBuka {
            langkah = 1
            sudahTutup = false
            riwayatRasio.removeAll(keepingCapacity: true)
            return true
        }
        return false
    }

    private func median(_ nilai: [CGFloat]) -> CGFloat {
        let urut = nilai.sorted()
        let tengah = urut.count / 2
        if urut.count % 2 == 1 {
            return urut[tengah]
        }
        return (urut[tengah - 1] + urut[tengah]) / 2
    }
}
