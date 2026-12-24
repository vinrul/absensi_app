import SwiftUI
import UIKit

/// Root yang memilih layar sesuai status sesi.
struct RootView: View {
    @EnvironmentObject private var environment: AppEnvironment
    @EnvironmentObject private var appSession: AppSession
    @EnvironmentObject private var statusPembaruan: StatusPembaruan
    @Environment(\.scenePhase) private var scenePhase
    @StateObject private var pembaruan = PembaruanAplikasi()

    var body: some View {
        Group {
            if let info = statusPembaruan.wajib {
                LayarPembaruanView(info: info)
            } else {
                switch appSession.status {
                case .memuat:
                    SplashView()
                case .belumLogin:
                    LoginView(session: appSession)
                case .harusGantiPassword:
                    ChangePasswordView(session: appSession)
                case .wizardIzin:
                    PermissionWizardView(session: appSession)
                case .siap:
                    MainTabView()
                }
            }
        }
        .task {
            environment.serverClock.mulai()
            await appSession.restore()
        }
        .task {
            await statusPembaruan.periksa(api: environment.apiClient)
        }
        .task(id: appSession.status) {
            guard appSession.status == .siap else { return }
            await PushNotificationManager.shared.sinkronkan()
        }
        .task {
            await pembaruan.periksaSekali()
        }
        .alert(
            "Pembaruan Tersedia",
            isPresented: Binding(
                get: { pembaruan.info != nil && statusPembaruan.wajib == nil },
                set: { tampil in
                    if !tampil { pembaruan.tutup() }
                }
            ),
            presenting: pembaruan.info
        ) { info in
            Button("Buka App Store") {
                UIApplication.shared.open(info.url)
                pembaruan.tutup()
            }
            Button("Nanti", role: .cancel) {
                pembaruan.tutup()
            }
        } message: { info in
            Text("Versi \(info.versiTerbaru) tersedia di App Store. Perbarui aplikasi untuk mendapatkan perbaikan terbaru.")
        }
        .onChange(of: scenePhase) { fase in
            guard fase == .active else { return }
            Task {
                await environment.serverClock.sinkron()
                if appSession.status == .siap {
                    _ = await environment.absensiQueue.sinkronkan()
                    _ = await environment.strongPointQueue.sinkronkan()
                    await PushNotificationManager.shared.sinkronkan()
                }
            }
        }
    }
}
