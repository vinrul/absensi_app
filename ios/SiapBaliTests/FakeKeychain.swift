import Foundation
@testable import SiapBali

/// Keychain palsu untuk test SessionStore/AuthRepository.
final class FakeKeychain: KeychainStoring, @unchecked Sendable {
    private let kunci = NSLock()
    private var nilai: [String: String] = [:]

    func read(account: String) -> String? {
        kunci.lock()
        defer { kunci.unlock() }
        return nilai[account]
    }

    func write(_ value: String, account: String) -> Bool {
        kunci.lock()
        defer { kunci.unlock() }
        nilai[account] = value
        return true
    }

    func delete(account: String) {
        kunci.lock()
        defer { kunci.unlock() }
        nilai.removeValue(forKey: account)
    }
}
