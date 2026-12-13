import Foundation

struct QrAbsensi: Sendable, Equatable {
    let kode: String
    let apel: Bool
}

/// Parser QR resmi SIAP Bali.
enum QrParser {
    static let prefixTitik = "SIAPBALI:TITIK:"
    static let prefixApel = "SIAPBALI:APEL:"

    static func parse(_ isi: String?) -> QrAbsensi? {
        guard let teks = isi?.trimmingCharacters(in: .whitespacesAndNewlines),
              !teks.isEmpty else {
            return nil
        }
        let hurufBesar = teks.uppercased(with: Locale(identifier: "en_US_POSIX"))

        let prefix: String
        let apel: Bool
        if hurufBesar.hasPrefix(prefixTitik) {
            prefix = prefixTitik
            apel = false
        } else if hurufBesar.hasPrefix(prefixApel) {
            prefix = prefixApel
            apel = true
        } else {
            return nil
        }

        let kode = String(hurufBesar.dropFirst(prefix.count))
        guard validasiKode(kode) != nil else {
            return nil
        }
        return QrAbsensi(kode: kode, apel: apel)
    }

    /// Memvalidasi kode 12 karakter hex dari input manual.
    static func validasiKode(_ teks: String) -> String? {
        let kode = teks
            .trimmingCharacters(in: .whitespacesAndNewlines)
            .uppercased(with: Locale(identifier: "en_US_POSIX"))
        guard kode.count == 12 else {
            return nil
        }
        let heksadesimal = CharacterSet(charactersIn: "0123456789ABCDEF")
        guard kode.unicodeScalars.allSatisfy({ heksadesimal.contains($0) }) else {
            return nil
        }
        return kode
    }

    static func manual(kode: String, apel: Bool) -> QrAbsensi? {
        guard let kodeValid = validasiKode(kode) else {
            return nil
        }
        return QrAbsensi(kode: kodeValid, apel: apel)
    }
}
