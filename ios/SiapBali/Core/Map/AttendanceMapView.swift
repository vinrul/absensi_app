import MapKit
import SwiftUI

/// Peta sederhana: posisi pengguna, titik absensi, dan radius.
struct AttendanceMapView: View {
    let latitude: Double?
    let longitude: Double?
    let titik: TitikDinas?

    var body: some View {
        PetaAbsensiRepresentable(
            latitude: latitude,
            longitude: longitude,
            titik: titik
        )
        .frame(height: 220)
        .clipShape(RoundedRectangle(cornerRadius: 16, style: .continuous))
        .overlay {
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .stroke(Warna.garis, lineWidth: 1)
        }
    }
}

private struct KunciPeta: Equatable {
    let latitude: Double?
    let longitude: Double?
    let titikId: String?
    let titikLatitude: Double?
    let titikLongitude: Double?
    let radiusM: Int?
}

private struct PetaAbsensiRepresentable: UIViewRepresentable {
    let latitude: Double?
    let longitude: Double?
    let titik: TitikDinas?

    func makeCoordinator() -> Coordinator {
        Coordinator()
    }

    func makeUIView(context: Context) -> MKMapView {
        let peta = MKMapView()
        peta.delegate = context.coordinator
        peta.isRotateEnabled = false
        peta.showsCompass = false
        perbarui(peta, coordinator: context.coordinator)
        return peta
    }

    func updateUIView(_ peta: MKMapView, context: Context) {
        perbarui(peta, coordinator: context.coordinator)
    }

    private func perbarui(_ peta: MKMapView, coordinator: Coordinator) {
        let kunci = KunciPeta(
            latitude: latitude,
            longitude: longitude,
            titikId: titik?.id,
            titikLatitude: titik?.latitude,
            titikLongitude: titik?.longitude,
            radiusM: titik?.radiusM
        )
        guard coordinator.kunci != kunci else { return }
        coordinator.kunci = kunci

        peta.removeAnnotations(peta.annotations)
        peta.removeOverlays(peta.overlays)

        if let koordinatPengguna {
            peta.addAnnotation(AnnotationPengguna(koordinat: koordinatPengguna))
        }

        if let titik, let koordinatTitik {
            peta.addAnnotation(
                AnnotationTitik(koordinat: koordinatTitik, nama: titik.nama)
            )
            peta.addOverlay(
                MKCircle(
                    center: koordinatTitik,
                    radius: CLLocationDistance(max(0, titik.radiusM))
                )
            )
        }

        peta.setRegion(region, animated: coordinator.sudahTampil)
        coordinator.sudahTampil = true
    }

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

    final class Coordinator: NSObject, MKMapViewDelegate {
        fileprivate var kunci: KunciPeta?
        var sudahTampil = false

        func mapView(
            _ mapView: MKMapView,
            viewFor annotation: MKAnnotation
        ) -> MKAnnotationView? {
            if annotation is MKUserLocation {
                return nil
            }
            if annotation is AnnotationPengguna {
                let id = "pengguna"
                let view = mapView.dequeueReusableAnnotationView(withIdentifier: id)
                    as? PenggunaAnnotationView
                    ?? PenggunaAnnotationView(annotation: annotation, reuseIdentifier: id)
                view.annotation = annotation
                return view
            }
            if annotation is AnnotationTitik {
                let id = "titik"
                let view = mapView.dequeueReusableAnnotationView(withIdentifier: id)
                    as? MKMarkerAnnotationView
                    ?? MKMarkerAnnotationView(annotation: annotation, reuseIdentifier: id)
                view.annotation = annotation
                view.canShowCallout = true
                view.markerTintColor = UIColor(Warna.brand)
                view.displayPriority = .required
                return view
            }
            return nil
        }

        func mapView(
            _ mapView: MKMapView,
            rendererFor overlay: MKOverlay
        ) -> MKOverlayRenderer {
            if let lingkaran = overlay as? MKCircle {
                let renderer = MKCircleRenderer(circle: lingkaran)
                renderer.fillColor = UIColor(Warna.brand).withAlphaComponent(0.18)
                renderer.strokeColor = UIColor(Warna.brand).withAlphaComponent(0.55)
                renderer.lineWidth = 1
                return renderer
            }
            return MKOverlayRenderer(overlay: overlay)
        }
    }
}

private final class AnnotationPengguna: NSObject, MKAnnotation {
    let coordinate: CLLocationCoordinate2D

    init(koordinat: CLLocationCoordinate2D) {
        self.coordinate = koordinat
    }
}

private final class AnnotationTitik: NSObject, MKAnnotation {
    let coordinate: CLLocationCoordinate2D
    let title: String?

    init(koordinat: CLLocationCoordinate2D, nama: String) {
        self.coordinate = koordinat
        self.title = nama
    }
}

private final class PenggunaAnnotationView: MKAnnotationView {
    override init(annotation: MKAnnotation?, reuseIdentifier: String?) {
        super.init(annotation: annotation, reuseIdentifier: reuseIdentifier)
        canShowCallout = false
        isEnabled = false
        displayPriority = .required
        bounds = CGRect(x: 0, y: 0, width: 28, height: 28)

        let halo = UIView(frame: bounds)
        halo.backgroundColor = UIColor(Warna.info).withAlphaComponent(0.18)
        halo.layer.cornerRadius = 14
        halo.isUserInteractionEnabled = false
        addSubview(halo)

        let inti = UIView(
            frame: CGRect(x: 9, y: 9, width: 10, height: 10)
        )
        inti.backgroundColor = UIColor(Warna.info)
        inti.layer.cornerRadius = 5
        inti.isUserInteractionEnabled = false
        addSubview(inti)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) tidak didukung")
    }
}
