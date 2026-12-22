import FirebaseCore
import FirebaseMessaging
import UIKit
import UserNotifications

/// Manajemen izin notifikasi, token APNs, dan registrasi token FCM ke backend.
///
/// Token FCM dikirim ke `POST /push/token` setelah pengguna login dan berstatus
/// siap (wizard izin selesai). Saat logout atau ganti password, token
/// dinonaktifkan lewat `DELETE /push/token` sebelum sesi dihapus.
@MainActor
final class PushNotificationManager: NSObject, ObservableObject, MessagingDelegate {
    static let shared = PushNotificationManager()

    private static let kunciToken = "push_fcm_token"

    private var api: ApiClient?
    private var sessionStore: SessionStore?

    private override init() {
        super.init()
    }

    func konfigurasi(api: ApiClient, sessionStore: SessionStore) {
        self.api = api
        self.sessionStore = sessionStore
        if FirebaseApp.app() != nil {
            Messaging.messaging().delegate = self
        }
    }

    /// Minta izin notifikasi; bila diizinkan, daftarkan APNs.
    func mintaIzinNotifikasi() {
        UNUserNotificationCenter.current().requestAuthorization(
            options: [.alert, .badge, .sound]
        ) { diberikan, _ in
            guard diberikan else { return }
            DispatchQueue.main.async {
                UIApplication.shared.registerForRemoteNotifications()
            }
        }
    }

    func apnsTerdaftar(_ deviceToken: Data) {
        guard FirebaseApp.app() != nil else { return }
        Messaging.messaging().apnsToken = deviceToken
    }

    nonisolated func messaging(_ messaging: Messaging, didReceiveRegistrationToken fcmToken: String?) {
        guard let fcmToken else { return }
        Task { @MainActor in
            await self.kirimToken(fcmToken)
        }
    }

    /// Sinkronkan token saat aplikasi siap atau kembali aktif.
    func sinkronkan() async {
        guard FirebaseApp.app() != nil else { return }
        guard api != nil, let sessionStore else { return }
        guard await sessionStore.accessToken() != nil else { return }
        let pengaturan = await UNUserNotificationCenter.current().notificationSettings()
        guard pengaturan.authorizationStatus == .authorized
            || pengaturan.authorizationStatus == .provisional
        else { return }
        UIApplication.shared.registerForRemoteNotifications()
        guard let token = await ambilToken() else { return }
        await kirimToken(token)
    }

    /// Nonaktifkan token di server (dipanggil sebelum logout/ganti password).
    func hapusToken() async {
        guard let api, let sessionStore else { return }
        guard await sessionStore.accessToken() != nil else { return }
        var token = await ambilToken()
        if token == nil {
            token = UserDefaults.standard.string(forKey: Self.kunciToken)
        }
        guard let token else { return }
        let body = try? await api.encode(HapusPushTokenRequest(token: token))
        if let body {
            try? await api.requestVoid(.hapusPushToken, body: body)
        }
        UserDefaults.standard.removeObject(forKey: Self.kunciToken)
    }

    private func ambilToken() async -> String? {
        guard FirebaseApp.app() != nil else { return nil }
        return await withCheckedContinuation { lanjut in
            Messaging.messaging().token { token, galat in
                if let galat {
                    print("Gagal mengambil token FCM: \(galat.localizedDescription)")
                    lanjut.resume(returning: nil)
                } else {
                    lanjut.resume(returning: token)
                }
            }
        }
    }

    private func kirimToken(_ token: String) async {
        guard let api, let sessionStore else { return }
        guard await sessionStore.accessToken() != nil else { return }
        let deviceId = await sessionStore.deviceID()
        guard let body = try? await api.encode(
            PushTokenRequest(token: token, platform: "ios", deviceId: deviceId)
        ) else {
            return
        }
        do {
            try await api.requestVoid(.pushToken, body: body)
            UserDefaults.standard.set(token, forKey: Self.kunciToken)
        } catch {
            print("Gagal mendaftarkan token push: \(error.localizedDescription)")
        }
    }

    private struct PushTokenRequest: Encodable, Sendable {
        let token: String
        let platform: String
        let deviceId: String

        enum CodingKeys: String, CodingKey {
            case token
            case platform
            case deviceId = "device_id"
        }
    }

    private struct HapusPushTokenRequest: Encodable, Sendable {
        let token: String
    }
}
