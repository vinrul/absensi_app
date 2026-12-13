import SwiftUI

/// Root yang memilih layar sesuai status sesi.
struct RootView: View {
    @Environment(AppEnvironment.self) private var environment
    @Environment(\.scenePhase) private var scenePhase

    var body: some View {
        Group {
            switch environment.appSession.status {
            case .memuat:
                SplashView()
            case .belumLogin:
                LoginView(session: environment.appSession)
            case .harusGantiPassword:
                ChangePasswordView(session: environment.appSession)
            case .wizardIzin:
                PermissionWizardView(session: environment.appSession)
            case .siap:
                MainTabView()
            }
        }
        .task {
            environment.serverClock.mulai()
            await environment.appSession.restore()
        }
        .onChange(of: scenePhase) { _, fase in
            guard fase == .active else { return }
            Task {
                await environment.serverClock.sinkron()
                if environment.appSession.status == .siap {
                    _ = await environment.absensiQueue.sinkronkan()
                    _ = await environment.strongPointQueue.sinkronkan()
                }
            }
        }
    }
}
