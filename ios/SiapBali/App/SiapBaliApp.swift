import SwiftUI

@main
struct SiapBaliApp: App {
    @StateObject private var environment = AppEnvironment()

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(environment)
                .environmentObject(environment.appSession)
                .environmentObject(environment.serverClock)
        }
    }
}
