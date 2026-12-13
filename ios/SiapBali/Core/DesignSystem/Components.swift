import SwiftUI
import UIKit

/// Kartu putih dengan sudut membulat.
struct Kartu<Content: View>: View {
    private let content: Content

    init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    var body: some View {
        content
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(16)
            .background(Warna.kartu)
            .clipShape(RoundedRectangle(cornerRadius: 18, style: .continuous))
            .overlay {
                RoundedRectangle(cornerRadius: 18, style: .continuous)
                    .stroke(Warna.garis, lineWidth: 1)
            }
    }
}

/// Tombol utama berwarna brand.
struct TombolUtama: View {
    let teks: String
    var memuat: Bool = false
    var aktif: Bool = true
    let aksi: () -> Void

    var body: some View {
        Button(action: aksi) {
            HStack(spacing: 8) {
                if memuat {
                    ProgressView()
                        .tint(.white)
                }
                Text(teks)
                    .font(Tipografi.label)
                    .fontWeight(.semibold)
            }
            .frame(maxWidth: .infinity)
            .padding(.vertical, 14)
            .background(aktif ? Warna.brand : Warna.brand.opacity(0.4))
            .foregroundStyle(.white)
            .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
        }
        .buttonStyle(.plain)
        .disabled(!aktif || memuat)
    }
}

/// Tombol sekunder dengan garis tepi.
struct TombolKedua: View {
    let teks: String
    var aktif: Bool = true
    let aksi: () -> Void

    var body: some View {
        Button(action: aksi) {
            Text(teks)
                .font(Tipografi.label)
                .fontWeight(.medium)
                .frame(maxWidth: .infinity)
                .padding(.vertical, 12)
                .foregroundStyle(aktif ? Warna.brandTua : Warna.tintaLembut)
                .background(Warna.kartu)
                .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
                .overlay {
                    RoundedRectangle(cornerRadius: 14, style: .continuous)
                        .stroke(Warna.garis, lineWidth: 1)
                }
        }
        .buttonStyle(.plain)
        .disabled(!aktif)
    }
}

/// Kotak pesan untuk info, sukses, dan galat.
struct KotakPesan: View {
    enum Jenis {
        case info
        case sukses
        case galat

        var warna: Color {
            switch self {
            case .info:
                return Warna.info
            case .sukses:
                return Warna.sukses
            case .galat:
                return Warna.galat
            }
        }

        var ikon: String {
            switch self {
            case .info:
                return "info.circle.fill"
            case .sukses:
                return "checkmark.circle.fill"
            case .galat:
                return "exclamationmark.triangle.fill"
            }
        }
    }

    let teks: String
    let jenis: Jenis

    init(_ teks: String, jenis: Jenis = .info) {
        self.teks = teks
        self.jenis = jenis
    }

    var body: some View {
        HStack(alignment: .top, spacing: 10) {
            Image(systemName: jenis.ikon)
                .foregroundStyle(jenis.warna)
            Text(teks)
                .font(Tipografi.kecil)
                .foregroundStyle(Warna.tinta)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(12)
        .background(jenis.warna.opacity(0.10))
        .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
    }
}

/// Baris label dan nilai.
struct BarisInfo: View {
    let label: String
    let nilai: String

    var body: some View {
        HStack(alignment: .top, spacing: 12) {
            Text(label)
                .font(Tipografi.kecil)
                .foregroundStyle(Warna.tintaLembut)
                .frame(width: 104, alignment: .leading)
            Text(nilai)
                .font(Tipografi.kecil)
                .foregroundStyle(Warna.tinta)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}

/// Input teks dasar dengan label dan tombol mata untuk field rahasia.
struct InputTeks: View {
    let label: String
    @Binding var teks: String
    var aman: Bool = false
    var keyboard: UIKeyboardType = .default
    var identifier: String? = nil

    @State private var terlihat = false

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            Text(label)
                .font(Tipografi.kecil)
                .foregroundStyle(Warna.tintaLembut)

            HStack(spacing: 8) {
                Group {
                    if aman && !terlihat {
                        SecureField("", text: $teks)
                            .accessibilityIdentifier(identifier ?? "")
                    } else {
                        TextField("", text: $teks)
                            .keyboardType(keyboard)
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                            .accessibilityIdentifier(identifier ?? "")
                    }
                }
                .font(Tipografi.badan)
                .foregroundStyle(Warna.tinta)
                .tint(Warna.brand)

                if aman {
                    Button {
                        terlihat.toggle()
                    } label: {
                        Image(systemName: terlihat ? "eye.slash" : "eye")
                            .foregroundStyle(Warna.tintaLembut)
                            .frame(width: 28, height: 28)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(
                        terlihat ? "Sembunyikan password" : "Tampilkan password"
                    )
                }
            }
            .padding(12)
            .background(Warna.latar)
            .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
            .overlay {
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .stroke(Warna.garis, lineWidth: 1)
            }
        }
    }
}

/// Placeholder untuk layar yang belum diimplementasikan.
struct LayarPlaceholder: View {
    let judul: String
    let keterangan: String
    let ikon: String

    var body: some View {
        VStack(spacing: 12) {
            Image(systemName: ikon)
                .font(.system(size: 42))
                .foregroundStyle(Warna.brand)
            Text(judul)
                .font(Tipografi.judulKecil)
                .foregroundStyle(Warna.tinta)
            Text(keterangan)
                .font(Tipografi.badan)
                .foregroundStyle(Warna.tintaLembut)
                .multilineTextAlignment(.center)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .padding(24)
        .background(Warna.latar)
    }
}
