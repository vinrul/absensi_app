import Foundation

enum WaktuISO {
    static func string(from tanggal: Date) -> String {
        let formatter = ISO8601DateFormatter()
        formatter.formatOptions = [.withInternetDateTime]
        return formatter.string(from: tanggal)
    }
}
