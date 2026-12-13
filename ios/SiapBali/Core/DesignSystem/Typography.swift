import SwiftUI

/// Skala tipografi dasar.
enum Tipografi {
    static let judul = Font.system(size: 24, weight: .bold, design: .rounded)
    static let judulKecil = Font.system(size: 18, weight: .semibold)
    static let badan = Font.system(size: 15)
    static let label = Font.system(size: 14, weight: .medium)
    static let kecil = Font.system(size: 12)
}
