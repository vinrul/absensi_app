import SwiftUI
import UIKit

/// Foto profil yang membutuhkan bearer token.
struct AuthenticatedImage: View {
    @EnvironmentObject private var environment: AppEnvironment

    let personelId: String
    let versi: String
    var ukuran: CGFloat = 96

    @State private var gambar: UIImage?
    @State private var memuat = false

    var body: some View {
        ZStack {
            Circle()
                .fill(Warna.brand.opacity(0.12))

            if let gambar {
                Image(uiImage: gambar)
                    .resizable()
                    .scaledToFill()
            } else if memuat {
                ProgressView()
                    .tint(Warna.brand)
            } else {
                Image(systemName: "person.fill")
                    .font(.system(size: ukuran * 0.4))
                    .foregroundStyle(Warna.brand)
            }
        }
        .frame(width: ukuran, height: ukuran)
        .clipShape(Circle())
        .overlay {
            Circle().stroke(Warna.garis, lineWidth: 1)
        }
        .task(id: "\(personelId)-\(versi)") {
            await muat()
        }
    }

    private func muat() async {
        memuat = true
        defer { memuat = false }
        do {
            let data = try await environment.authRepository.fotoData(personelId: personelId)
            gambar = UIImage(data: data)
        } catch {
            gambar = nil
        }
    }
}
