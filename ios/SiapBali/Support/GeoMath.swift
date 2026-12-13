import Foundation

/// Perhitungan jarak permukaan bumi untuk validasi radius lokal.
enum GeoMath {
    private static let radiusBumi = 6_371_000.0

    static func jarakMeter(
        latitude1: Double,
        longitude1: Double,
        latitude2: Double,
        longitude2: Double
    ) -> Double {
        if latitude1 == latitude2 && longitude1 == longitude2 {
            return 0
        }

        let lat1 = latitude1 * .pi / 180
        let lat2 = latitude2 * .pi / 180
        let deltaLat = (latitude2 - latitude1) * .pi / 180
        let deltaLng = (longitude2 - longitude1) * .pi / 180

        let a = sin(deltaLat / 2) * sin(deltaLat / 2)
            + cos(lat1) * cos(lat2)
            * sin(deltaLng / 2) * sin(deltaLng / 2)
        let c = 2 * atan2(sqrt(a), sqrt(1 - a))
        return radiusBumi * c
    }

    /// Server memakai akurasi GPS sebagai toleransi: `jarak - akurasi <= radius`.
    static func dalamRadius(
        jarakMeter: Double,
        akurasiMeter: Double,
        radiusMeter: Int
    ) -> Bool {
        let toleransi = akurasiMeter.isFinite && akurasiMeter > 0
            ? akurasiMeter
            : 0
        return (jarakMeter - toleransi) <= Double(radiusMeter)
    }
}
