import CoreLocation
import Foundation

/// Meminta izin lokasi `When In Use` satu kali untuk wizard.
@MainActor
final class LocationPermissionRequester: NSObject {
    private let manager = CLLocationManager()
    private var continuation: CheckedContinuation<CLAuthorizationStatus, Never>?

    override init() {
        super.init()
        manager.delegate = self
    }

    var status: CLAuthorizationStatus {
        manager.authorizationStatus
    }

    func mintaWhenInUse() async -> CLAuthorizationStatus {
        if !CLLocationManager.locationServicesEnabled() {
            return .denied
        }
        let statusSekarang = manager.authorizationStatus
        if statusSekarang != .notDetermined {
            return statusSekarang
        }

        return await withCheckedContinuation { continuation in
            self.continuation = continuation
            manager.requestWhenInUseAuthorization()
        }
    }

    private func selesaikan(status: CLAuthorizationStatus) {
        guard status != .notDetermined, let continuation else { return }
        self.continuation = nil
        continuation.resume(returning: status)
    }
}

extension LocationPermissionRequester: CLLocationManagerDelegate {
    nonisolated func locationManagerDidChangeAuthorization(_ manager: CLLocationManager) {
        let status = manager.authorizationStatus
        Task { @MainActor [weak self] in
            self?.selesaikan(status: status)
        }
    }
}
