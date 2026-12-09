package id.polri.poldabali.kinerja.util

import android.content.Context
import android.graphics.Bitmap
import android.graphics.RectF
import com.google.mediapipe.framework.image.BitmapImageBuilder
import com.google.mediapipe.tasks.core.BaseOptions
import com.google.mediapipe.tasks.vision.core.RunningMode
import com.google.mediapipe.tasks.vision.facedetector.FaceDetector

/**
 * Pembungkus MediaPipe Face Detector untuk foto selfie absensi.
 *
 * Model `blaze_face_short_range.tflite` diambil dari MediaPipe Models
 * (Apache 2.0) dan disimpan di `assets`. Detektor dibuat sekali lalu dipakai
 * ulang karena pembuatan model cukup berat.
 */
object DetektorWajah {

    private const val NAMA_MODEL = "blaze_face_short_range.tflite"
    private const val SKOR_MINIMAL = 0.6f

    /** Ringkasan satu deteksi wajah dari MediaPipe. */
    data class Wajah(
        val kotak: RectF,
        val skor: Float,
        val jumlahKeypoint: Int
    )

    @Volatile
    private var detektor: FaceDetector? = null

    @Synchronized
    private fun ambil(konteks: Context): FaceDetector {
        detektor?.let { return it }
        val opsi = FaceDetector.FaceDetectorOptions.builder()
            .setBaseOptions(
                BaseOptions.builder()
                    .setModelAssetPath(NAMA_MODEL)
                    .build()
            )
            .setRunningMode(RunningMode.IMAGE)
            .setMinDetectionConfidence(0.5f)
            .build()
        return FaceDetector.createFromOptions(konteks.applicationContext, opsi)
            .also { detektor = it }
    }

    /**
     * Mengembalikan wajah terbesar beserta skor dan jumlah keypoint. Keypoint
     * membantu menolak pola tekstur yang menyerupai wajah (mis. plafon/ubin).
     * Pemanggilan diserialkan karena MediaPipe IMAGE mode tidak dirancang untuk
     * dipanggil bersamaan.
     */
    @Synchronized
    fun wajahTerbesar(konteks: Context, bitmap: Bitmap): Wajah? {
        val gambar = BitmapImageBuilder(bitmap).build()
        return ambil(konteks)
            .detect(gambar)
            .detections()
            .map { deteksi ->
                Wajah(
                    kotak = deteksi.boundingBox(),
                    skor = deteksi.categories().maxOfOrNull { it.score() } ?: 0f,
                    jumlahKeypoint = deteksi.keypoints().map { it.size }.orElse(0)
                )
            }
            .maxByOrNull { it.kotak.width() * it.kotak.height() }
    }

    /** Kotak wajah terbesar yang lolos ambang skor, atau `null`. */
    fun kotakTerbesar(konteks: Context, bitmap: Bitmap): RectF? =
        wajahTerbesar(konteks, bitmap)
            ?.takeIf { it.skor >= SKOR_MINIMAL }
            ?.kotak
}
