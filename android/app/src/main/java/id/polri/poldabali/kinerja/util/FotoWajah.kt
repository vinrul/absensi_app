package id.polri.poldabali.kinerja.util

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.graphics.RectF
import android.media.ExifInterface
import android.net.Uri
import android.util.Log
import id.polri.poldabali.kinerja.data.BerkasFotoWajah
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/** Hasil pemrosesan unggahan foto wajah (kamera maupun galeri). */
sealed interface HasilFotoWajah {
    data class Berhasil(val berkas: BerkasFotoWajah) : HasilFotoWajah
    data class Gagal(val pesan: String) : HasilFotoWajah
}

/**
 * Mendeteksi wajah dengan MediaPipe lalu memotong foto persegi di sekitar
 * wajah dan mengompresnya menjadi JPEG untuk referensi face match.
 */
object FotoWajah {

    private const val TAG = "FotoWajah"
    private const val SISI_KERJA = 1280
    private const val SISI_SIMPAN = 640
    private const val KUALITAS_JPEG = 85
    private const val SKALA_KOTAK = 1.6f
    private const val UKURAN_MINIMAL = 0.08f
    private const val UKURAN_MAKS_SUMBER = 25 * 1024 * 1024

    suspend fun prosesUri(konteks: Context, uri: Uri): HasilFotoWajah =
        withContext(Dispatchers.Default) {
            try {
                val bytes = bacaUri(konteks, uri)
                    ?: return@withContext HasilFotoWajah.Gagal(
                        "Foto tidak dapat dibaca. Coba pilih foto lain."
                    )
                prosesBytes(konteks, bytes)
            } catch (batal: CancellationException) {
                throw batal
            } catch (galat: Throwable) {
                Log.e(TAG, "Gagal memproses foto wajah dari galeri", galat)
                HasilFotoWajah.Gagal("Foto tidak dapat dibaca. Coba pilih foto lain.")
            }
        }

    suspend fun prosesBerkas(konteks: Context, berkas: File): HasilFotoWajah =
        withContext(Dispatchers.Default) {
            try {
                if (!berkas.exists()) {
                    return@withContext HasilFotoWajah.Gagal(
                        "Berkas foto tidak ditemukan. Coba ambil foto ulang."
                    )
                }
                if (berkas.length() > UKURAN_MAKS_SUMBER) {
                    return@withContext HasilFotoWajah.Gagal(
                        "Ukuran foto sumber terlalu besar. Pilih foto lain."
                    )
                }
                prosesBytes(konteks, berkas.readBytes())
            } catch (batal: CancellationException) {
                throw batal
            } catch (galat: Throwable) {
                Log.e(TAG, "Gagal memproses foto wajah dari kamera", galat)
                HasilFotoWajah.Gagal("Foto tidak dapat diproses. Coba ambil foto ulang.")
            } finally {
                berkas.delete()
            }
        }

    private fun bacaUri(konteks: Context, uri: Uri): ByteArray? {
        val aliran = konteks.contentResolver.openInputStream(uri) ?: return null
        return aliran.use { input ->
            val keluaran = ByteArrayOutputStream()
            val potongan = ByteArray(64 * 1024)
            var total = 0
            while (true) {
                val baca = input.read(potongan)
                if (baca <= 0) break
                total += baca
                if (total > UKURAN_MAKS_SUMBER) return null
                keluaran.write(potongan, 0, baca)
            }
            keluaran.toByteArray()
        }
    }

    private fun prosesBytes(konteks: Context, bytes: ByteArray): HasilFotoWajah {
        val mentah = muat(bytes, SISI_KERJA)
            ?: return HasilFotoWajah.Gagal("Foto tidak dapat dibaca. Coba pilih foto lain.")
        val tegak = putarSesuaiExif(mentah, bytes)
        try {
            val wajah = try {
                DetektorWajah.wajahTerbesar(konteks, tegak)
            } catch (batal: CancellationException) {
                throw batal
            } catch (galat: Throwable) {
                Log.e(TAG, "Deteksi wajah gagal", galat)
                return HasilFotoWajah.Gagal("Pemeriksaan wajah gagal. Coba lagi.")
            }
            val kotak = wajah
                ?.takeIf { it.skor >= 0.6f && (it.jumlahKeypoint >= 4 || it.skor >= 0.8f) }
                ?.kotak
                ?: return HasilFotoWajah.Gagal(
                    "Wajah tidak terdeteksi. Pilih foto yang menampilkan wajah dengan jelas dan menghadap kamera."
                )
            if (kotak.width() < tegak.width * UKURAN_MINIMAL ||
                kotak.height() < tegak.height * UKURAN_MINIMAL
            ) {
                return HasilFotoWajah.Gagal(
                    "Wajah terlalu kecil. Pilih foto dengan wajah yang lebih besar dan jelas."
                )
            }

            val potong = potongWajah(tegak, kotak)
            try {
                val kecil = perkecil(potong, SISI_SIMPAN)
                try {
                    val keluaran = ByteArrayOutputStream()
                    kecil.compress(Bitmap.CompressFormat.JPEG, KUALITAS_JPEG, keluaran)
                    val data = keluaran.toByteArray()
                    if (data.isEmpty() || data.size > 5 * 1024 * 1024) {
                        return HasilFotoWajah.Gagal(
                            "Ukuran foto wajah melebihi 5 MB setelah dipotong."
                        )
                    }
                    return HasilFotoWajah.Berhasil(
                        BerkasFotoWajah(
                            nama = "foto-wajah-${System.currentTimeMillis()}.jpg",
                            mime = "image/jpeg",
                            isi = data
                        )
                    )
                } finally {
                    if (kecil !== potong) kecil.recycle()
                }
            } finally {
                if (potong !== tegak) potong.recycle()
            }
        } finally {
            if (tegak !== mentah) tegak.recycle()
            mentah.recycle()
        }
    }

    private fun muat(bytes: ByteArray, sisiMaks: Int): Bitmap? {
        val batas = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(bytes, 0, bytes.size, batas)
        if (batas.outWidth <= 0 || batas.outHeight <= 0) return null
        var skala = 1
        while (max(batas.outWidth, batas.outHeight) / (skala * 2) >= sisiMaks) {
            skala *= 2
        }
        val opsi = BitmapFactory.Options().apply { inSampleSize = skala }
        return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, opsi)
    }

    private fun putarSesuaiExif(bitmap: Bitmap, bytes: ByteArray): Bitmap {
        val derajat = runCatching {
            val exif = ExifInterface(ByteArrayInputStream(bytes))
            when (
                exif.getAttributeInt(
                    ExifInterface.TAG_ORIENTATION,
                    ExifInterface.ORIENTATION_NORMAL
                )
            ) {
                ExifInterface.ORIENTATION_ROTATE_90 -> 90f
                ExifInterface.ORIENTATION_ROTATE_180 -> 180f
                ExifInterface.ORIENTATION_ROTATE_270 -> 270f
                else -> 0f
            }
        }.getOrDefault(0f)
        if (derajat == 0f) return bitmap
        val matriks = Matrix().apply { postRotate(derajat) }
        return Bitmap.createBitmap(bitmap, 0, 0, bitmap.width, bitmap.height, matriks, true)
    }

    /** Potong persegi di sekitar wajah (1,6x sisi wajah terbesar), tetap di dalam gambar. */
    private fun potongWajah(bitmap: Bitmap, kotak: RectF): Bitmap {
        val tengahX = (kotak.left + kotak.right) / 2f
        val tengahY = (kotak.top + kotak.bottom) / 2f
        		val sisi = min(
        			min(bitmap.width, bitmap.height).toFloat(),
        			max(kotak.width(), kotak.height()) * SKALA_KOTAK
        		).roundToInt().coerceAtLeast(1)
        val kiri = (tengahX - sisi / 2f).roundToInt().coerceIn(0, bitmap.width - sisi)
        val atas = (tengahY - sisi / 2f).roundToInt().coerceIn(0, bitmap.height - sisi)
        return Bitmap.createBitmap(bitmap, kiri, atas, sisi, sisi)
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
