import MapKit
import SwiftUI

/// Peta sederhana: posisi pengguna, titik absensi, dan radius.
struct AttendanceMapView: View {
    let latitude: Double?
    let longitude: Double?
    let titik: TitikDinas?

    @State private var posisi: MapCameraPosition = .automatic

    private var koordinatPengguna: CLLocationCoordinate2D? {
        guard let latitude, let longitude else { return nil }
        return CLLocationCoordinate2D(latitude: latitude, longitude: longitude)
    }

    private var koordinatTitik: CLLocationCoordinate2D? {
        guard let titik else { return nil }
        return CLLocationCoordinate2D(
            latitude: titik.latitude,
            longitude: titik.longitude
        )
    }

    private var koordinatPusat: CLLocationCoordinate2D {
        koordinatPengguna ?? koordinatTitik
            ?? CLLocationCoordinate2D(latitude: -8.65, longitude: 115.216)
    }

    private var region: MKCoordinateRegion {
        let adaDuaTitik = koordinatPengguna != nil && koordinatTitik != nil
        let span = adaDuaTitik ? 0.005 : 0.03
        return MKCoordinateRegion(
            center: koordinatPusat,
            span: MKCoordinateSpan(latitudeDelta: span, longitudeDelta: span)
        )
    }

    var body: some View {
        Map(position: $posisi) {
            if let koordinatPengguna {
                Annotation("Anda", coordinate: koordinatPengguna) {
                    ZStack {
                        Circle()
                            .fill(Warna.info.opacity(0.18))
                            .frame(width: 28, height: 28)
                        Circle()
                            .fill(Warna.info)
                            .frame(width: 10, height: 10)
                    }
                }
            }

            if let titik, let koordinatTitik {
                MapCircle(
                    center: koordinatTitik,
                    radius: Double(titik.radiusM)
                )
                .foregroundStyle(Warna.brand.opacity(0.18))
                .stroke(Warna.brand.opacity(0.55), lineWidth: 1)

                Marker(titik.nama, coordinate: koordinatTitik)
                    .tint(Warna.brand)
            }
        }
        .frame(height: 220)
        .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
        .overlay {
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .stroke(Warna.garis, lineWidth: 1)
        }
        .onAppear {
            posisi = .region(region)
        }
        .onChange(of: latitude) { _, _ in
            posisi = .region(region)
        }
        .onChange(of: longitude) { _, _ in
            posisi = .region(region)
        }
        .onChange(of: titik?.id) { _, _ in
            posisi = .region(region)
        }
    }
}
