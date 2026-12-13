import Foundation
@testable import SiapBali

/// Sesi palsu untuk test ApiClient tanpa Keychain.
actor FakeSession: SessionProviding {
    private var akses: String?
    private var segar: String?
    private(set) var tokenDiperbarui: [(String, String)] = []

    init(accessToken: String?, refreshToken: String?) {
        self.akses = accessToken
        self.segar = refreshToken
    }

    func accessToken() async -> String? {
        akses
    }

    func refreshToken() async -> String? {
        segar
    }

    func updateTokens(accessToken: String, refreshToken: String) async {
        akses = accessToken
        segar = refreshToken
        tokenDiperbarui.append((accessToken, refreshToken))
    }

    func clearSession() async {
        akses = nil
        segar = nil
    }

    func aksesSekarang() -> String? {
        akses
    }
}
