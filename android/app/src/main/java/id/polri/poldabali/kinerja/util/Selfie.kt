package id.polri.poldabali.kinerja.util

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.graphics.RectF
import android.media.ExifInterface
import android.util.Base64
import android.util.Log
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileInputStream
import kotlin.math.max
import kotlin.math.roundToInt

/** Hasil pemrosesan foto selfie absensi di perangkat. */
sealed interface HasilSelfie {
    data class Berhasil(
        val base64: String,
        val ukuranKb: Int,
        val sisi: Int
    ) : HasilSelfie

    data class Gagal(val pesan: String) : HasilSelfie
}

/**
 * Memproses foto kamera menjadi selfie terverifikasi wajah:
 * orientasi dibetulkan, wajah dideteksi dengan MediaPipe, area wajah
 * dipotong, lalu gambar diperkecil dan dikompres sebelum dikirim ke server.
 */
object Selfie {

    private const val TAG = "Selfie"
    private const val SISI_DETEKSI = 1280
    private const val SISI_SIMPAN = 640
    private const val KUALITAS_JPEG = 80

    suspend fun proses(konteks: Context, berkas: File): HasilSelfie =
        withContext(Dispatchers.Default) {
            try {
                val dasar = muat(berkas, SISI_DETEKSI)
                    ?: return@withContext HasilSelfie.Gagal(
                        "Foto tidak dapat dibaca. Ulangi pengambilan foto."
                    )
                val tegak = putarSesuaiExif(dasar, berkas)
                try {
                    val wajah = try {
                        DetektorWajah.wajahTerbesar(konteks, tegak)
                    } catch (batal: kotlinx.coroutines.CancellationException) {
                        throw batal
                    } catch (galat: Throwable) {
                        Log.e(TAG, "Deteksi wajah gagal", galat)
                        return@withContext HasilSelfie.Gagal(
                            "Pemeriksaan wajah gagal. Coba ambil foto ulang."
                        )
                    }
                    val kotak = wajah
                        ?.takeIf {
                            it.skor >= 0.6f &&
                                    (it.jumlahKeypoint >= 4 || it.skor >= 0.8f)
                        }
                        ?.kotak
                        ?: return@withContext HasilSelfie.Gagal(
                            "Wajah tidak terdeteksi. Pastikan wajah terlihat jelas, tidak tertutup, dan pencahayaan cukup."
                        )

                    if (kotak.width() < tegak.width * 0.12f ||
                        kotak.height() < tegak.height * 0.12f
                    ) {
                        return@withContext HasilSelfie.Gagal(
                            "Wajah terlalu kecil. Dekatkan kamera dan pastikan wajah memenuhi layar."
                        )
                    }

                    val potong = potongWajah(tegak, kotak)
                    try {
                        val kecil = perkecil(potong, SISI_SIMPAN)
                        try {
                            val keluaran = ByteArrayOutputStream()
                            kecil.compress(Bitmap.CompressFormat.JPEG, KUALITAS_JPEG, keluaran)
                            val bytes = keluaran.toByteArray()
                            HasilSelfie.Berhasil(
                                base64 = Base64.encodeToString(bytes, Base64.NO_WRAP),
                                ukuranKb = max(1, bytes.size / 1024),
                                sisi = max(kecil.width, kecil.height)
                            )
                        } finally {
                            if (kecil !== potong) kecil.recycle()
                        }
                    } finally {
                        if (potong !== tegak) potong.recycle()
                    }
                } finally {
                    if (tegak !== dasar) tegak.recycle()
                    dasar.recycle()
                }
            } finally {
                berkas.delete()
            }
        }

    private fun muat(berkas: File, sisiMaks: Int): Bitmap? {
        val batas = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(berkas.absolutePath, batas)
        if (batas.outWidth <= 0 || batas.outHeight <= 0) return null

        var skala = 1
        while (max(batas.outWidth, batas.outHeight) / (skala * 2) >= sisiMaks) {
            skala *= 2
        }
        val opsi = BitmapFactory.Options().apply { inSampleSize = skala }
        return BitmapFactory.decodeFile(berkas.absolutePath, opsi)
    }

    private fun putarSesuaiExif(bitmap: Bitmap, berkas: File): Bitmap {
        val derajat = runCatching {
            FileInputStream(berkas).use { aliran ->
                when (
                    ExifInterface(aliran).getAttributeInt(
                        ExifInterface.TAG_ORIENTATION,
                        ExifInterface.ORIENTATION_NORMAL
                    )
                ) {
                    ExifInterface.ORIENTATION_ROTATE_90 -> 90f
                    ExifInterface.ORIENTATION_ROTATE_180 -> 180f
                    ExifInterface.ORIENTATION_ROTATE_270 -> 270f
                    else -> 0f
                }
            }
        }.getOrDefault(0f)
        if (derajat == 0f) return bitmap

        val matriks = Matrix().apply { postRotate(derajat) }
        return Bitmap.createBitmap(bitmap, 0, 0, bitmap.width, bitmap.height, matriks, true)
    }

    /**
     * Memotong area sekitar wajah dengan margin agar kepala dan bahu tetap
     * terlihat, lalu membatasi ke tepi gambar.
     */
    private fun potongWajah(bitmap: Bitmap, kotak: RectF): Bitmap {
        val marginX = kotak.width() * 0.45f
        val marginY = kotak.height() * 0.55f
        val kiri = (kotak.left - marginX).coerceIn(0f, bitmap.width.toFloat())
        val atas = (kotak.top - marginY).coerceIn(0f, bitmap.height.toFloat())
        val kanan = (kotak.right + marginX).coerceIn(0f, bitmap.width.toFloat())
        val bawah = (kotak.bottom + marginY).coerceIn(0f, bitmap.height.toFloat())
        val lebar = (kanan - kiri).roundToInt().coerceAtLeast(1)
        val tinggi = (bawah - atas).roundToInt().coerceAtLeast(1)
        return Bitmap.createBitmap(bitmap, kiri.roundToInt(), atas.roundToInt(), lebar, tinggi)
    }

    private fun perkecil(bitmap: Bitmap, sisiMaks: Int): Bitmap {
        val sisi = max(bitmap.width, bitmap.height)
        if (sisi <= sisiMaks) return bitmap
        val rasio = sisiMaks.toFloat() / sisi
        return Bitmap.createScaledBitmap(
            bitmap,
            (bitmap.width * rasio).roundToInt().coerceAtLeast(1),
            (bitmap.height * rasio).roundToInt().coerceAtLeast(1),
            true
        )
    }
}
