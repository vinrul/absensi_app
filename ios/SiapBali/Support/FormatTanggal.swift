import Foundation

/// Format tanggal Indonesia dengan zona WITA.
enum FormatTanggal {
    static let locale = Locale(identifier: "id_ID")
    static let zona = WaktuWITA.zona

    static func date(from iso: String) -> Date? {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.timeZone = zona
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter.date(from: iso)
    }

    static func queryString(_ tanggal: Date) -> String {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.timeZone = zona
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter.string(from: tanggal)
    }

    static func panjang(_ iso: String) -> String {
        guard let tanggal = date(from: iso) else { return iso }
        let formatter = DateFormatter()
        formatter.locale = locale
        formatter.timeZone = zona
        formatter.dateFormat = "EEEE, d MMMM yyyy"
        return formatter.string(from: tanggal)
    }

    static func pendek(_ iso: String) -> String {
        guard let tanggal = date(from: iso) else { return iso }
        let formatter = DateFormatter()
        formatter.locale = locale
        formatter.timeZone = zona
        formatter.dateFormat = "d MMM yyyy"
        return formatter.string(from: tanggal)
    }

    static func rentang(dari: String, sampai: String) -> String {
        guard let awal = date(from: dari),
              let akhir = date(from: sampai) else {
            return "\(dari) – \(sampai)"
        }

        let kalender = kalenderWITA
        let komponenAwal = kalender.dateComponents([.year, .month, .day], from: awal)
        let komponenAkhir = kalender.dateComponents([.year, .month, .day], from: akhir)

        if komponenAwal.year == komponenAkhir.year,
           komponenAwal.month == komponenAkhir.month {
            let formatter = DateFormatter()
            formatter.locale = locale
            formatter.timeZone = zona
            formatter.dateFormat = "d"
            let hariAwal = formatter.string(from: awal)
            formatter.dateFormat = "d MMMM yyyy"
            let hariAkhir = formatter.string(from: akhir)
            return "\(hariAwal)–\(hariAkhir)"
        }

        return "\(pendek(dari)) – \(pendek(sampai))"
    }

    static func awalBulan(_ tanggal: Date) -> Date {
        let kalender = kalenderWITA
        let komponen = kalender.dateComponents([.year, .month], from: tanggal)
        return kalender.date(from: komponen) ?? tanggal
    }

    private static var kalenderWITA: Calendar {
        var kalender = Calendar(identifier: .gregorian)
        kalender.locale = locale
        kalender.timeZone = zona
        return kalender
    }
}
