package id.polri.poldabali.kinerja.sync

import android.content.Context
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import com.google.android.gms.location.Priority
import id.polri.poldabali.kinerja.data.ApiException
import id.polri.poldabali.kinerja.data.Graf
import id.polri.poldabali.kinerja.data.KirimLokasiRequest
import id.polri.poldabali.kinerja.lokasi.Lokasi
import java.time.Instant
import java.time.ZoneId
import java.time.ZonedDateTime
import java.util.concurrent.TimeUnit

/**
 * Mengirim titik lokasi personel ke server maksimal sekali per jam.
 *
 * Worker hanya berjalan bila pengguna sudah login dan izin lokasi (termasuk
 * lokasi latar belakang di Android 10+) sudah diberikan. WorkManager dapat
 * menunda eksekusi saat perangkat berada di Doze; itu diterima demi baterai.
 */
class PelacakLokasiWorker(context: Context, params: WorkerParameters) :
    CoroutineWorker(context, params) {

    override suspend fun doWork(): Result {
        if (Graf.sesi.pengguna() == null) return Result.success()
        if (!Lokasi.punyaIzin(applicationContext) ||
            !Lokasi.punyaIzinLatarBelakang(applicationContext)
        ) {
            return Result.success()
        }

        val terakhir = Graf.sesi.lokasiTerakhirKirim()
        val sekarang = System.currentTimeMillis()
        if (terakhir != null && sekarang - terakhir < 55 * 60_000L) {
            return Result.success()
        }

        // Tracking hanya saat bertugas sampai pukul 17:00 WITA.
        val jamWita = ZonedDateTime.now(ZoneId.of("Asia/Makassar")).hour
        if (jamWita >= 17) return Result.success()

        val konteks = try {
            Graf.repositori.konteksAbsensi()
        } catch (galat: ApiException) {
            return if (galat.status == 0 || galat.status >= 500) {
                Result.retry()
            } else {
                Result.success()
            }
        } catch (_: Exception) {
            return Result.retry()
        }
        val sedangBertugas = konteks.aksi == "checkout" || konteks.strongTerbuka
        if (!sedangBertugas) return Result.success()

        return try {
            val lokasi = Lokasi.ambil(
                applicationContext,
                batasMs = 30_000,
                prioritas = Priority.PRIORITY_BALANCED_POWER_ACCURACY
            )

            val waktuLokasi = if (lokasi.time > 0L) lokasi.time else sekarang
            if (sekarang - waktuLokasi > 30 * 60_000L) {
                // Titik lama tidak layak dikirim sebagai "lokasi terakhir".
                return Result.retry()
            }

            Graf.repositori.kirimLokasi(
                KirimLokasiRequest(
                    latitude = lokasi.latitude,
                    longitude = lokasi.longitude,
                    akurasiM = if (lokasi.hasAccuracy()) lokasi.accuracy.toDouble() else null,
                    capturedAt = Instant.ofEpochMilli(waktuLokasi).toString(),
                    isMockSuspect = Lokasi.adalahMock(lokasi)
                )
            )
            Graf.sesi.setLokasiTerakhirKirim(sekarang)
            Result.success()
        } catch (galat: ApiException) {
            if (galat.status == 0 || galat.status >= 500) Result.retry() else Result.success()
        } catch (_: Exception) {
            Result.retry()
        }
    }
}

object PelacakLokasi {
    private const val NAMA_BERKALA = "kirim-lokasi-berkala"
    private const val NAMA_SEGERA = "kirim-lokasi-segera"

    private val syarat = Constraints.Builder()
        .setRequiredNetworkType(NetworkType.CONNECTED)
        .build()

    fun jadwalkan(context: Context) {
        val permintaan = PeriodicWorkRequestBuilder<PelacakLokasiWorker>(1, TimeUnit.HOURS)
            .setConstraints(syarat)
            .build()
        WorkManager.getInstance(context).enqueueUniquePeriodicWork(
            NAMA_BERKALA,
            ExistingPeriodicWorkPolicy.KEEP,
            permintaan
        )
    }

    /** Kirim sekali saat aplikasi dibuka; worker tetap menghormati jeda 55 menit. */
    fun segera(context: Context) {
        val permintaan = OneTimeWorkRequestBuilder<PelacakLokasiWorker>()
            .setConstraints(syarat)
            .build()
        WorkManager.getInstance(context).enqueueUniqueWork(
            NAMA_SEGERA,
            ExistingWorkPolicy.REPLACE,
            permintaan
        )
    }
}
