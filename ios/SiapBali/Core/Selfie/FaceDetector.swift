import CoreGraphics
import CoreVideo
import Foundation
import ImageIO
import Vision

/// Deteksi wajah dengan Vision. Ini deteksi, bukan verifikasi identitas.
enum FaceDetector {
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

    private static func kotakTerbesar(_ hasil: [VNFaceObservation]?) -> CGRect? {
        hasil?
            .map(\.boundingBox)
            .max { luas($0) < luas($1) }
    }

    private static func luas(_ kotak: CGRect) -> CGFloat {
        kotak.width * kotak.height
    }

    private static let mataTertutup: CGFloat = 0.16
    private static let mataTerbuka: CGFloat = 0.22
    private static let ambangTengok: CGFloat = 0.06
    private static let ukuranMinimal: CGFloat = 0.14

    /// Analisis liveness dari landmark wajah (Vision). Bukan verifikasi identitas.
    static func analisisLiveness(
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
        guard let wajah = request.results?.max(by: {
            luas($0.boundingBox) < luas($1.boundingBox)
        }) else {
            return .tanpaWajah
        }

        let kotak = wajah.boundingBox
        let cukup = max(kotak.width, kotak.height) >= ukuranMinimal
            && kotak.midX >= 0.15 && kotak.midX <= 0.85
            && kotak.midY >= 0.15 && kotak.midY <= 0.85
        guard let landmarks = wajah.landmarks else {
            return SampelLiveness(
                adaWajah: true,
                cukup: cukup,
                mataTertutup: false,
                mataTerbuka: false,
                arahTengok: 0
            )
        }

        let lebarMentah = CGFloat(CVPixelBufferGetWidth(pixelBuffer))
        let tinggiMentah = CGFloat(CVPixelBufferGetHeight(pixelBuffer))
        let diputar = orientasi == .left || orientasi == .right
            || orientasi == .leftMirrored || orientasi == .rightMirrored
        let lebarGambar = diputar ? tinggiMentah : lebarMentah
        let tinggiGambar = diputar ? lebarMentah : tinggiMentah

        func titikRegion(_ region: VNFaceLandmarkRegion2D) -> [CGPoint] {
            Array(
                UnsafeBufferPointer(
                    start: region.normalizedPoints,
                    count: Int(region.pointCount)
                )
            )
        }

        func rasioMata(_ region: VNFaceLandmarkRegion2D?) -> CGFloat? {
            guard let region, Int(region.pointCount) >= 4 else { return nil }
            let titik = titikRegion(region)
            var minX = CGFloat.greatestFiniteMagnitude
            var maxX: CGFloat = -CGFloat.greatestFiniteMagnitude
            var minY = CGFloat.greatestFiniteMagnitude
            var maxY: CGFloat = -CGFloat.greatestFiniteMagnitude
            for p in titik {
                minX = min(minX, p.x)
                maxX = max(maxX, p.x)
                minY = min(minY, p.y)
                maxY = max(maxY, p.y)
            }
            // normalizedPoints relatif terhadap bounding box wajah.
            let dxPx = (maxX - minX) * kotak.width * lebarGambar
            let dyPx = (maxY - minY) * kotak.height * tinggiGambar
            guard dxPx > 0.5 else { return nil }
            return dyPx / dxPx
        }

        let kiri = rasioMata(landmarks.leftEye)
        let kanan = rasioMata(landmarks.rightEye)
        let rasio: CGFloat?
        if let kiri, let kanan {
            rasio = (kiri + kanan) / 2
        } else {
            rasio = kiri ?? kanan
        }

        var arahTengok = 0
        if let hidung = landmarks.nose, Int(hidung.pointCount) > 0 {
            let titik = titikRegion(hidung)
            let rataX = titik.map(\.x).reduce(0, +) / CGFloat(titik.count)
            let offset = rataX - 0.5
            if offset > ambangTengok {
                arahTengok = 1
            } else if offset < -ambangTengok {
                arahTengok = -1
            }
        }

        return SampelLiveness(
            adaWajah: true,
            cukup: cukup,
            mataTertutup: rasio.map { $0 < mataTertutup } ?? false,
            mataTerbuka: rasio.map { $0 > mataTerbuka } ?? false,
            arahTengok: arahTengok
        )
    }
}
