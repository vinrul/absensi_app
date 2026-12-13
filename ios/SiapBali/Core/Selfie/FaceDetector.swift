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
}
