import FirebaseCore
import SwiftUI

@main
struct SiapBaliApp: App {
    @UIApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate
    @StateObject private var environment = AppEnvironment()

    init() {
        Self.konfigurasiFirebase()
    }

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(environment)
                .environmentObject(environment.appSession)
                .environmentObject(environment.serverClock)
                .environmentObject(environment.statusPembaruan)
        }
    }

    /// Firebase memakai plist berbeda per lingkungan (produksi vs staging).
    private static func konfigurasiFirebase() {
        let namaMentah = Bundle.main.object(forInfoDictionaryKey: "FirebaseConfigName") as? String
        let nama = (namaMentah ?? "GoogleService-Info")
            .trimmingCharacters(in: .whitespacesAndNewlines)
        let namaBerkas = nama.isEmpty ? "GoogleService-Info" : nama
        if let path = Bundle.main.path(forResource: namaBerkas, ofType: "plist"),
           let opsi = FirebaseOptions(contentsOfFile: path) {
            FirebaseApp.configure(options: opsi)
        } else {
            FirebaseApp.configure()
        }
    }
}
