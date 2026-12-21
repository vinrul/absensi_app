import CoreGraphics
import CoreVideo
import Foundation
import ImageIO
import Vision

/// Deteksi wajah dengan Vision. Ini deteksi, bukan verifikasi identitas.
enum FaceDetector {
    private static let ambangTengok: CGFloat = 0.06
    /// Sudut yaw Vision (radian) yang dianggap kepala menoleh ke samping (±17°).
    private static let ambangYaw: CGFloat = 0.30
    private static let ukuranMinimal: CGFloat = 0.14

    static func deteksiTerbesar(pada gambar: CGImage) throws -> CGRect? {
        let request = VNDetectFaceRectanglesRequest()
        let handler = VNImageRequestHandler(
            cgImage: gambar,
            orientation: .up,
            options: [:]
        )
        try handler.perform([request])
        return kotakTerbesar(request.results)
    }

    static func adaWajah(
        pada pixelBuffer: CVPixelBuffer,
        orientasi: CGImagePropertyOrientation = .leftMirrored,
        ambang: CGFloat = 0.12
    ) -> Bool {
        let request = VNDetectFaceRectanglesRequest()
        let handler = VNImageRequestHandler(
            cvPixelBuffer: pixelBuffer,
            orientation: orientasi,
            options: [:]
        )
        do {
            try handler.perform([request])
        } catch {
            return false
        }
        guard let kotak = kotakTerbesar(request.results) else {
            return false
        }
        return max(kotak.width, kotak.height) >= ambang
    }

    /// Analisis kedip (langkah 0): rasio tinggi/lebar area mata dari landmark.
    static func analisisKedip(
        pada pixelBuffer: CVPixelBuffer,
        orientasi: CGImagePropertyOrientation = .leftMirrored
    ) -> SampelLiveness {
        let request = VNDetectFaceLandmarksRequest()
        let handler = VNImageRequestHandler(
            cvPixelBuffer: pixelBuffer,
            orientation: orientasi,
            options: [:]
        )
        do {
            try handler.perform([request])
        } catch {
            return .tanpaWajah
        }
        guard let wajah = wajahTerbesar(request.results) else {
            return .tanpaWajah
        }

        let kotak = wajah.boundingBox
        let cukup = kualitas(kotak)
        guard let landmarks = wajah.landmarks else {
            return SampelLiveness(
                adaWajah: true,
                cukup: cukup,
                rasioMata: nil,
                arahTengok: 0
            )
        }

        let ukuran = ukuranTerenormalisasi(pixelBuffer, orientasi: orientasi)
        func rasioMata(_ region: VNFaceLandmarkRegion2D?) -> CGFloat? {
            guard let region else { return nil }
            let titik = region.normalizedPoints
            guard let pertama = titik.first else { return nil }

            var minX = pertama.x
            var maxX = pertama.x
            var minY = pertama.y
            var maxY = pertama.y
            for p in titik {
                minX = min(minX, p.x)
                maxX = max(maxX, p.x)
                minY = min(minY, p.y)
                maxY = max(maxY, p.y)
            }

            // normalizedPoints relatif terhadap bounding box wajah.
            let dxPx = (maxX - minX) * kotak.width * ukuran.width
            let dyPx = (maxY - minY) * kotak.height * ukuran.height
            guard dxPx > 0.5, dyPx.isFinite else { return nil }
            return max(0, dyPx / dxPx)
        }

        let kiri = rasioMata(landmarks.leftEye)
        let kanan = rasioMata(landmarks.rightEye)
        let rasio: CGFloat?
        if let kiri, let kanan {
            rasio = (kiri + kanan) / 2
        } else {
            rasio = kiri ?? kanan
        }

        return SampelLiveness(
            adaWajah: true,
            cukup: cukup,
            rasioMata: rasio,
            arahTengok: 0
        )
    }

    /// Analisis tengok (langkah 1–2): yaw wajah Vision, fallback landmark hidung.
    static func analisisTengok(
        pada pixelBuffer: CVPixelBuffer,
        orientasi: CGImagePropertyOrientation = .leftMirrored
    ) -> SampelLiveness {
        let request = VNDetectFaceRectanglesRequest()
        let handler = VNImageRequestHandler(
            cvPixelBuffer: pixelBuffer,
            orientation: orientasi,
            options: [:]
        )
        do {
            try handler.perform([request])
        } catch {
            return .tanpaWajah
        }
        guard let wajah = wajahTerbesar(request.results) else {
            return .tanpaWajah
        }

        let kotak = wajah.boundingBox
        let cukup = kualitas(kotak)

        if let yaw = wajah.yaw?.doubleValue, yaw.isFinite {
            let arah = arahDariYaw(CGFloat(yaw))
            return SampelLiveness(
                adaWajah: true,
                cukup: cukup,
                rasioMata: nil,
                arahTengok: arah
            )
        }

        return analisisTengokDariLandmark(
            pada: pixelBuffer,
            orientasi: orientasi,
            cadanganCukup: cukup
        )
    }

    private static func arahDariYaw(_ yaw: CGFloat) -> Int {
        if yaw > ambangYaw { return 1 }
        if yaw < -ambangYaw { return -1 }
        return 0
    }

    private static func analisisTengokDariLandmark(
        pada pixelBuffer: CVPixelBuffer,
        orientasi: CGImagePropertyOrientation,
        cadanganCukup: Bool
    ) -> SampelLiveness {
        let request = VNDetectFaceLandmarksRequest()
        let handler = VNImageRequestHandler(
            cvPixelBuffer: pixelBuffer,
            orientation: orientasi,
            options: [:]
        )
        do {
            try handler.perform([request])
        } catch {
            return SampelLiveness(
                adaWajah: true,
                cukup: cadanganCukup,
                rasioMata: nil,
                arahTengok: 0
            )
        }
        guard let wajah = wajahTerbesar(request.results) else {
            return SampelLiveness(
                adaWajah: true,
                cukup: cadanganCukup,
                rasioMata: nil,
                arahTengok: 0
            )
        }
        let cukup = kualitas(wajah.boundingBox)
        guard let hidung = wajah.landmarks?.nose else {
            return SampelLiveness(
                adaWajah: true,
                cukup: cukup,
                rasioMata: nil,
                arahTengok: 0
            )
        }

        let titik = hidung.normalizedPoints
        guard !titik.isEmpty else {
            return SampelLiveness(
                adaWajah: true,
                cukup: cukup,
                rasioMata: nil,
                arahTengok: 0
            )
        }
        let rataX = titik.map(\.x).reduce(0, +) / CGFloat(titik.count)
        let offset = rataX - 0.5
        let arah: Int
        if offset > ambangTengok {
            arah = 1
        } else if offset < -ambangTengok {
            arah = -1
        } else {
            arah = 0
        }
        return SampelLiveness(
            adaWajah: true,
            cukup: cukup,
            rasioMata: nil,
            arahTengok: arah
        )
    }

    private static func kualitas(_ kotak: CGRect) -> Bool {
        max(kotak.width, kotak.height) >= ukuranMinimal
            && kotak.midX >= 0.15 && kotak.midX <= 0.85
            && kotak.midY >= 0.15 && kotak.midY <= 0.85
    }

    private static func ukuranTerenormalisasi(
        _ pixelBuffer: CVPixelBuffer,
        orientasi: CGImagePropertyOrientation
    ) -> CGSize {
        let lebarMentah = CGFloat(CVPixelBufferGetWidth(pixelBuffer))
        let tinggiMentah = CGFloat(CVPixelBufferGetHeight(pixelBuffer))
        switch orientasi {
        case .left, .right, .leftMirrored, .rightMirrored:
            return CGSize(width: tinggiMentah, height: lebarMentah)
        default:
            return CGSize(width: lebarMentah, height: tinggiMentah)
        }
    }

    private static func wajahTerbesar(
        _ hasil: [VNFaceObservation]?
    ) -> VNFaceObservation? {
        hasil?.max { luas($0.boundingBox) < luas($1.boundingBox) }
    }

    private static func kotakTerbesar(_ hasil: [VNFaceObservation]?) -> CGRect? {
        hasil?
            .map(\.boundingBox)
            .max { luas($0) < luas($1) }
    }

    private static func luas(_ kotak: CGRect) -> CGFloat {
        kotak.width * kotak.height
    }
}
