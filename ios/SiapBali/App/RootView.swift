import SwiftUI

/// Root yang memilih layar sesuai status sesi.
struct RootView: View {
    @EnvironmentObject private var environment: AppEnvironment
    @EnvironmentObject private var appSession: AppSession
    @Environment(\.scenePhase) private var scenePhase

    var body: some View {
        Group {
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
        .task {
            environment.serverClock.mulai()
            await appSession.restore()
        }
        .onChange(of: scenePhase) { fase in
            guard fase == .active else { return }
            Task {
                await environment.serverClock.sinkron()
                if appSession.status == .siap {
                    _ = await environment.absensiQueue.sinkronkan()
                    _ = await environment.strongPointQueue.sinkronkan()
                }
            }
        }
    }
}
