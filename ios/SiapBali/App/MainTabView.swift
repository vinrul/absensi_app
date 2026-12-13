import SwiftUI

/// Navigasi bawah utama: Beranda, Absensi, Strong.
struct MainTabView: View {
    @State private var pilihanTab = 0
    @State private var refreshHome = 0
    @State private var refreshStrong = 0

    var body: some View {
        TabView(selection: $pilihanTab) {
            NavigationStack {
                HomeView(
                    refreshToken: refreshHome,
                    onBukaAbsensi: {
                        pilihanTab = 1
                    }
                )
            }
            .tabItem {
                Label("Beranda", systemImage: "house.fill")
            }
            .tag(0)

            NavigationStack {
                AbsensiFlowView(
                    onSelesai: {
                        refreshHome += 1
                        pilihanTab = 0
                    },
                    onBukaStrong: {
                        pilihanTab = 2
                    }
                )
            }
            .tabItem {
                Label("Absensi", systemImage: "mappin.and.ellipse")
            }
            .tag(1)

            NavigationStack {
                StrongPointView(
                    refreshToken: refreshStrong,
                    onSelesai: {
                        refreshHome += 1
                    }
                )
            }
            .tabItem {
                Label("Strong", systemImage: "shield.fill")
            }
            .tag(2)
        }
        .tint(Warna.brand)
        .onChange(of: pilihanTab) { _, tab in
            if tab == 2 {
                refreshStrong += 1
            }
        }
    }
}
