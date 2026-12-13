import CoreLocation
import Foundation

enum LocationError: LocalizedError {
    case layananNonaktif
    case izinDitolak
    case timeout
    case gagal(String)

    var errorDescription: String? {
        switch self {
        case .layananNonaktif:
            return "Layanan lokasi tidak aktif. Aktifkan lokasi di Pengaturan."
        case .izinDitolak:
            return "Izin lokasi diperlukan untuk absensi berbasis radius."
        case .timeout:
            return "Lokasi tidak ditemukan dalam 25 detik. Coba di area terbuka."
        case .gagal(let pesan):
            return "Gagal mengambil lokasi: \(pesan)"
        }
    }
}

/// Pengambilan satu lokasi dengan akurasi terbaik.
@MainActor
final class LocationService: NSObject, CLLocationManagerDelegate {
    private let manager = CLLocationManager()
    private var continuation: CheckedContinuation<CLLocation, Error>?
    private var timeoutTask: Task<Void, Never>?
    private var lokasiTerbaik: CLLocation?

    override init() {
        super.init()
        manager.delegate = self
        manager.desiredAccuracy = kCLLocationAccuracyBest
        manager.distanceFilter = kCLDistanceFilterNone
    }

    var status: CLAuthorizationStatus {
        manager.authorizationStatus
    }

    func ambilLokasi(waktuTunggu: TimeInterval = 25) async throws -> CLLocation {
        guard CLLocationManager.locationServicesEnabled() else {
            throw LocationError.layananNonaktif
        }
        let izin = manager.authorizationStatus
        guard izin == .authorizedWhenInUse || izin == .authorizedAlways else {
            throw LocationError.izinDitolak
        }

        return try await withCheckedThrowingContinuation { continuation in
            self.continuation = continuation
            self.lokasiTerbaik = nil
            self.manager.startUpdatingLocation()

            self.timeoutTask?.cancel()
            self.timeoutTask = Task { @MainActor [weak self] in
                let nanos = UInt64(max(1, waktuTunggu) * 1_000_000_000)
                try? await Task.sleep(nanoseconds: nanos)
                guard !Task.isCancelled else { return }
                self?.selesaikanTimeout()
            }
        }
    }

    private func selesaikan(_ hasil: Result<CLLocation, Error>) {
        guard let continuation else { return }
        self.continuation = nil
        timeoutTask?.cancel()
        timeoutTask = nil
        manager.stopUpdatingLocation()
        continuation.resume(with: hasil)
    }

    private func selesaikanTimeout() {
        if let lokasiTerbaik {
            selesaikan(.success(lokasiTerbaik))
        } else {
            selesaikan(.failure(LocationError.timeout))
        }
    }

    nonisolated func locationManager(
        _ manager: CLLocationManager,
        didUpdateLocations locations: [CLLocation]
    ) {
        Task { @MainActor [weak self] in
            self?.prosesLokasi(locations)
        }
    }

    nonisolated func locationManager(
        _ manager: CLLocationManager,
        didFailWithError error: Error
    ) {
        Task { @MainActor [weak self] in
            self?.selesaikan(
                .failure(LocationError.gagal(error.localizedDescription))
            )
        }
    }

    private func prosesLokasi(_ locations: [CLLocation]) {
        guard continuation != nil else { return }
        for lokasi in locations where lokasi.horizontalAccuracy >= 0 {
            if let terbaik = lokasiTerbaik {
                if lokasi.horizontalAccuracy < terbaik.horizontalAccuracy {
                    lokasiTerbaik = lokasi
                }
            } else {
                lokasiTerbaik = lokasi
            }
            if lokasi.horizontalAccuracy <= 20 {
                selesaikan(.success(lokasi))
                return
            }
        }
    }
}
