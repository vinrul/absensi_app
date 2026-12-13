import Foundation
import Security

/// Kontrak sesi yang dibutuhkan ApiClient dan TokenRefresher.
///
/// Dibuat sebagai protokol agar test bisa memakai sesi palsu tanpa Keychain.
protocol SessionProviding: Sendable {
    func accessToken() async -> String?
    func refreshToken() async -> String?
    func updateTokens(accessToken: String, refreshToken: String) async
    func clearSession() async
}

/// Abstraksi Keychain agar SessionStore dapat diuji tanpa menyentuh Keychain asli.
protocol KeychainStoring: Sendable {
    func read(account: String) -> String?
    func write(_ value: String, account: String) -> Bool
    func delete(account: String)
}

/// Penyimpanan Keychain untuk token dan device ID.
final class KeychainStore: KeychainStoring, @unchecked Sendable {
    private let service: String

    init(service: String = "id.jagradewata.siapbali.session") {
        self.service = service
    }

    func read(account: String) -> String? {
        var query = baseQuery(account: account)
        query[kSecReturnData as String] = true
        query[kSecMatchLimit as String] = kSecMatchLimitOne

        var item: CFTypeRef?
        let status = SecItemCopyMatching(query as CFDictionary, &item)
        guard status == errSecSuccess, let data = item as? Data else {
            return nil
        }
        return String(data: data, encoding: .utf8)
    }

    func write(_ value: String, account: String) -> Bool {
        let data = Data(value.utf8)
        let query = baseQuery(account: account)
        let atribut: [String: Any] = [
            kSecValueData as String: data,
            kSecAttrAccessible as String: kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        ]

        let status = SecItemUpdate(query as CFDictionary, atribut as CFDictionary)
        if status == errSecSuccess {
            return true
        }
        guard status == errSecItemNotFound else {
            return false
        }

        var tambah = query
        tambah.merge(atribut) { _, baru in baru }
        return SecItemAdd(tambah as CFDictionary, nil) == errSecSuccess
    }

    func delete(account: String) {
        SecItemDelete(baseQuery(account: account) as CFDictionary)
    }

    private func baseQuery(account: String) -> [String: Any] {
        [
            kSecClass as String: kSecClassGenericPassword,
            kSecAttrService as String: service,
            kSecAttrAccount as String: account,
            kSecUseDataProtectionKeychain as String: true
        ]
    }
}

/// Sesi pengguna: token, pengguna tersimpan, dan device ID stabil.
actor SessionStore: SessionProviding {
    private enum Akun {
        static let accessToken = "access_token"
        static let refreshToken = "refresh_token"
        static let pengguna = "pengguna"
        static let deviceId = "device_id"
    }

    private let keychain: any KeychainStoring
    private let encoder = JSONEncoder()
    private let decoder = JSONDecoder()
    private var deviceIdTersimpan: String?

    init(keychain: any KeychainStoring = KeychainStore()) {
        self.keychain = keychain
    }

    /// UUID per instalasi, disimpan di Keychain dan tidak dihapus saat logout.
    func deviceID() -> String {
        if let deviceIdTersimpan {
            return deviceIdTersimpan
        }
        if let tersimpan = keychain.read(account: Akun.deviceId) {
            deviceIdTersimpan = tersimpan
            return tersimpan
        }
        let baru = "ios-\(UUID().uuidString)"
        _ = keychain.write(baru, account: Akun.deviceId)
        deviceIdTersimpan = baru
        return baru
    }

    func accessToken() async -> String? {
        keychain.read(account: Akun.accessToken)
    }

    func refreshToken() async -> String? {
        keychain.read(account: Akun.refreshToken)
    }

    func simpanLogin(accessToken: String, refreshToken: String, user: User) async {
        _ = keychain.write(accessToken, account: Akun.accessToken)
        _ = keychain.write(refreshToken, account: Akun.refreshToken)
        simpanPengguna(user)
    }

    func simpanPengguna(_ user: User) {
        guard let data = try? encoder.encode(user),
              let teks = String(data: data, encoding: .utf8) else {
            return
        }
        _ = keychain.write(teks, account: Akun.pengguna)
    }

    func pengguna() -> User? {
        guard let teks = keychain.read(account: Akun.pengguna),
              let data = teks.data(using: .utf8) else {
            return nil
        }
        return try? decoder.decode(User.self, from: data)
    }

    func updateTokens(accessToken: String, refreshToken: String) async {
        _ = keychain.write(accessToken, account: Akun.accessToken)
        _ = keychain.write(refreshToken, account: Akun.refreshToken)
    }

    func clearSession() async {
        keychain.delete(account: Akun.accessToken)
        keychain.delete(account: Akun.refreshToken)
        keychain.delete(account: Akun.pengguna)
    }
}
