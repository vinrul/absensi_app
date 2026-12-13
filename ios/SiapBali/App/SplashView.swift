import SwiftUI

struct SplashView: View {
    var body: some View {
        VStack(spacing: 16) {
            Image("Logo")
                .resizable()
                .scaledToFit()
                .frame(width: 96, height: 110)

            Text("SIAP Bali")
                .font(Tipografi.judul)
                .foregroundStyle(Warna.tinta)

            Text("Sistem Informasi Absensi Parame Bali")
                .font(Tipografi.kecil)
                .foregroundStyle(Warna.tintaLembut)

            ProgressView()
                .tint(Warna.brand)
                .padding(.top, 8)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Warna.latar)
    }
}
