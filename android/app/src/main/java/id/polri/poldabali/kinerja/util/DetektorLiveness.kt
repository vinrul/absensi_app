package id.polri.poldabali.kinerja.util

import android.content.Context
import android.graphics.Bitmap
import com.google.mediapipe.framework.image.BitmapImageBuilder
import com.google.mediapipe.tasks.core.BaseOptions
import com.google.mediapipe.tasks.vision.core.RunningMode
import com.google.mediapipe.tasks.vision.facelandmarker.FaceLandmarker
import kotlin.math.abs

/**
 * Ekstraksi sinyal active liveness dari MediaPipe Face Landmarker.
 *
 * Model `face_landmarker.task` (±3,7 MB, MediaPipe Models, Apache 2.0)
 * disimpan di `assets`. Landmark dipakai untuk menghitung:
 *  - rasio tinggi/lebar mata (kedip),
 *  - pergeseran ujung hidung terhadap lebar pipi (tengok kiri/kanan).
 */
object DetektorLiveness {

    private const val NAMA_MODEL = "face_landmarker.task"
    private const val MATA_TERTUTUP = 0.16f
    private const val MATA_TERBUKA = 0.22f
    private const val AMBANG_TENGOK = 0.08f
    private const val UKURAN_MINIMAL = 0.14f

    private val bingkai = intArrayOf(10, 152, 234, 454, 33, 263, 1)

    data class Sampel(
        val adaWajah: Boolean,
        val cukup: Boolean,
        val mataTertutup: Boolean,
        val mataTerbuka: Boolean,
        val arahTengok: Int
    )

    @Volatile
    private var landmarker: FaceLandmarker? = null

    @Synchronized
    private fun ambil(konteks: Context): FaceLandmarker {
        landmarker?.let { return it }
        val opsi = FaceLandmarker.FaceLandmarkerOptions.builder()
            .setBaseOptions(
                BaseOptions.builder()
                    .setModelAssetPath(NAMA_MODEL)
                    .build()
            )
            .setRunningMode(RunningMode.IMAGE)
            .setNumFaces(1)
            .setMinFaceDetectionConfidence(0.5f)
            .setMinFacePresenceConfidence(0.5f)
            .setMinTrackingConfidence(0.5f)
            .build()
        return FaceLandmarker.createFromOptions(konteks.applicationContext, opsi)
            .also { landmarker = it }
    }

    @Synchronized
    fun analisis(konteks: Context, bitmap: Bitmap): Sampel {
        val kosong = Sampel(false, false, false, false, 0)
        if (bitmap.width <= 0 || bitmap.height <= 0) return kosong
        val gambar = BitmapImageBuilder(bitmap).build()
        val hasil = ambil(konteks).detect(gambar)
        val wajah = hasil.faceLandmarks().firstOrNull() ?: return kosong
        if (wajah.size < 468) return kosong

        val lebar = bitmap.width.toFloat()
        val tinggi = bitmap.height.toFloat()

        var minX = 1f
        var maxX = 0f
        var minY = 1f
        var maxY = 0f
        for (indeks in bingkai) {
            val titik = wajah.getOrNull(indeks) ?: continue
            if (titik.x() < minX) minX = titik.x()
            if (titik.x() > maxX) maxX = titik.x()
            if (titik.y() < minY) minY = titik.y()
            if (titik.y() > maxY) maxY = titik.y()
        }
        val lebarWajah = maxX - minX
        val tinggiWajah = maxY - minY
        val tengahX = (minX + maxX) / 2f
        val tengahY = (minY + maxY) / 2f
        val cukup = lebarWajah >= UKURAN_MINIMAL &&
                tinggiWajah >= UKURAN_MINIMAL &&
                tengahX in 0.15f..0.85f &&
                tengahY in 0.15f..0.85f

        fun rasioMata(kiri: Int, kanan: Int, atas: Int, bawah: Int): Float? {
            val kiriTitik = wajah.getOrNull(kiri) ?: return null
            val kananTitik = wajah.getOrNull(kanan) ?: return null
            val atasTitik = wajah.getOrNull(atas) ?: return null
            val bawahTitik = wajah.getOrNull(bawah) ?: return null
            val horizontal = abs(kananTitik.x() * lebar - kiriTitik.x() * lebar)
            if (horizontal < 1f) return null
            val vertikal = abs(atasTitik.y() * tinggi - bawahTitik.y() * tinggi)
            return vertikal / horizontal
        }

        val kiri = rasioMata(33, 133, 159, 145)
        val kanan = rasioMata(362, 263, 386, 374)
        val rasio = if (kiri != null && kanan != null) (kiri + kanan) / 2f else (kiri ?: kanan)

        var arahTengok = 0
        val pipiKiri = wajah.getOrNull(234)?.x()
        val pipiKanan = wajah.getOrNull(454)?.x()
        val ujungHidung = wajah.getOrNull(1)?.x()
        if (pipiKiri != null && pipiKanan != null && ujungHidung != null) {
            val lebarPipi = abs(pipiKanan - pipiKiri)
            if (lebarPipi > 0.001f) {
                val tengahPipi = (pipiKiri + pipiKanan) / 2f
                val offset = (ujungHidung - tengahPipi) / lebarPipi
                if (offset > AMBANG_TENGOK) arahTengok = 1
                else if (offset < -AMBANG_TENGOK) arahTengok = -1
            }
        }

        return Sampel(
            adaWajah = true,
            cukup = cukup,
            mataTertutup = rasio != null && rasio < MATA_TERTUTUP,
            mataTerbuka = rasio != null && rasio > MATA_TERBUKA,
            arahTengok = arahTengok
        )
    }
}
