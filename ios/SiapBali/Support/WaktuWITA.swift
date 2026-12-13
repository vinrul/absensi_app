import Foundation

/// Utilitas tanggal dan jam WITA untuk jadwal strong point.
enum WaktuWITA {
    static let zona = TimeZone(identifier: "Asia/Makassar")
        ?? TimeZone(secondsFromGMT: 8 * 60 * 60)
        ?? .current

    static func tanggal(_ waktu: Date) -> String {
        let komponen = kalender.dateComponents([.year, .month, .day], from: waktu)
        return String(
            format: "%04d-%02d-%02d",
            komponen.year ?? 0,
            komponen.month ?? 0,
            komponen.day ?? 0
        )
    }

    static func menitSekarang(_ waktu: Date) -> Int {
        let komponen = kalender.dateComponents([.hour, .minute], from: waktu)
        return (komponen.hour ?? 0) * 60 + (komponen.minute ?? 0)
    }

    static func menit(_ teks: String) -> Int? {
        let bagian = teks.split(separator: ":", omittingEmptySubsequences: false)
        guard bagian.count == 2,
              let jam = Int(bagian[0]),
              let menit = Int(bagian[1]),
              (0...23).contains(jam),
              (0...59).contains(menit) else {
            return nil
        }
        return jam * 60 + menit
    }

    static func formatMenit(_ menit: Int) -> String {
        let ternormalisasi = ((menit % 1_440) + 1_440) % 1_440
        return String(format: "%02d:%02d", ternormalisasi / 60, ternormalisasi % 60)
    }

    static func dateDariISO(_ teks: String) -> Date? {
        let denganPecahan = ISO8601DateFormatter()
        denganPecahan.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        if let waktu = denganPecahan.date(from: teks) {
            return waktu
        }

        let tanpaPecahan = ISO8601DateFormatter()
        tanpaPecahan.formatOptions = [.withInternetDateTime]
        return tanpaPecahan.date(from: teks)
    }

    static func jamDariISO(_ teks: String) -> String? {
        guard let waktu = dateDariISO(teks) else { return nil }
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "id_ID")
        formatter.timeZone = zona
        formatter.dateFormat = "HH:mm"
        return formatter.string(from: waktu)
    }

    private static var kalender: Calendar {
        var nilai = Calendar(identifier: .gregorian)
        nilai.timeZone = zona
        return nilai
    }
}
