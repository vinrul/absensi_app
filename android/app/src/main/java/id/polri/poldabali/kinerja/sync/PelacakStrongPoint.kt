package id.polri.poldabali.kinerja.sync

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.location.Location
import android.os.Build
import android.os.IBinder
import android.os.Looper
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import com.google.android.gms.location.FusedLocationProviderClient
import com.google.android.gms.location.LocationCallback
import com.google.android.gms.location.LocationRequest
import com.google.android.gms.location.LocationResult
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority
import id.polri.poldabali.kinerja.MainActivity
import id.polri.poldabali.kinerja.data.Graf
import id.polri.poldabali.kinerja.data.KirimLokasiRequest
import id.polri.poldabali.kinerja.lokasi.Lokasi
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import java.time.Instant
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZonedDateTime
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.roundToInt

/** Data sesi strong point yang dibutuhkan pemantauan radius. */
data class SesiPelacakan(
    val jadwalPhId: String,
    val nama: String,
    val latitude: Double,
    val longitude: Double,
    val radiusM: Int,
    val jamSelesai: String,
    val tanggal: String,
    val sesi: String? = null
)

/**
 * Pemantauan lokasi strong point.
 *
 * Setelah check-in, aplikasi menjalankan foreground service dengan tipe
 * `location`. Lokasi diperiksa tiap ±30 detik: bila personel keluar dari
 * radius titik strong point, muncul notifikasi lokal agar segera kembali atau
 * check-out. Titik lokasi juga dikirim ke server tiap ±30 detik agar halaman
 * Tracking dashboard dapat menampilkan posisi dan status radius secara realtime.
 */
object PelacakStrongPoint {
    const val CHANNEL_AKTIF = "strong_point_aktif"
    const val CHANNEL_PERINGATAN = "strong_point_peringatan"
    const val ID_AKTIF = 4101
    const val ID_PERINGATAN = 4102

    internal const val ACTION_HENTIKAN = "id.polri.poldabali.kinerja.STOPPELACAK_STRONG_POINT"
    internal const val EXTRA_JADWAL_ID = "jadwal_ph_id"
    internal const val EXTRA_NAMA = "nama"
    internal const val EXTRA_LATITUDE = "latitude"
    internal const val EXTRA_LONGITUDE = "longitude"
    internal const val EXTRA_RADIUS = "radius_m"
    internal const val EXTRA_JAM_SELESAI = "jam_selesai"
    internal const val EXTRA_TANGGAL = "tanggal"
    internal const val EXTRA_SESI = "sesi"

    internal const val INTERVAL_LOKASI_MS = 30_000L
    internal const val JEDA_KIRIM_MS = 25_000L
    internal const val JEDA_PERINGATAN_MS = 5 * 60_000L
    internal const val TOLERANSI_AKURASI_MAKS_M = 25.0

    fun buatChannel(context: Context) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
        val manager = context.getSystemService(NotificationManager::class.java) ?: return
        manager.createNotificationChannel(
            NotificationChannel(
                CHANNEL_AKTIF,
                "Pemantauan Strong Point",
                NotificationManager.IMPORTANCE_LOW
            ).apply {
                description = "Pemberitahuan bahwa pemantauan lokasi strong point sedang aktif"
                setShowBadge(false)
            }
        )
        manager.createNotificationChannel(
            NotificationChannel(
                CHANNEL_PERINGATAN,
                "Peringatan Strong Point",
                NotificationManager.IMPORTANCE_HIGH
            ).apply {
                description = "Peringatan saat personel keluar dari radius strong point"
                enableVibration(true)
            }
        )
    }

    /**
     * Mulai pemantauan. Mengembalikan false bila izin lokasi (termasuk latar
     * belakang) belum mencukupi, sehingga service tidak dijalankan.
     */
    fun mulai(context: Context, sesi: SesiPelacakan): Boolean {
        if (!Lokasi.punyaIzin(context) || !Lokasi.punyaIzinLatarBelakang(context)) {
            return false
        }
        buatChannel(context)
        val intent = Intent(context, PelacakStrongPointService::class.java).apply {
            putExtra(EXTRA_JADWAL_ID, sesi.jadwalPhId)
            putExtra(EXTRA_NAMA, sesi.nama)
            putExtra(EXTRA_LATITUDE, sesi.latitude)
            putExtra(EXTRA_LONGITUDE, sesi.longitude)
            putExtra(EXTRA_RADIUS, sesi.radiusM)
            putExtra(EXTRA_JAM_SELESAI, sesi.jamSelesai)
            putExtra(EXTRA_TANGGAL, sesi.tanggal)
            putExtra(EXTRA_SESI, sesi.sesi)
        }
        return runCatching {
            ContextCompat.startForegroundService(context, intent)
            true
        }.getOrDefault(false)
    }

    /** Hentikan pemantauan dan hapus notifikasi. */
    fun hentikan(context: Context) {
        runCatching {
            context.stopService(Intent(context, PelacakStrongPointService::class.java))
        }
        runCatching {
            NotificationManagerCompat.from(context).cancel(ID_AKTIF)
            NotificationManagerCompat.from(context).cancel(ID_PERINGATAN)
        }
    }
}

class PelacakStrongPointService : Service() {

    private lateinit var klien: FusedLocationProviderClient
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val sedangKirim = AtomicBoolean(false)

    private var sesi: SesiPelacakan? = null
    private var batasAkhirMs: Long = Long.MAX_VALUE
    private var diLuarRadius = false
    private var terakhirPeringatanMs = 0L
    private var terakhirKirimMs = 0L

    private val callback = object : LocationCallback() {
        override fun onLocationResult(result: LocationResult) {
            result.lastLocation?.let { proses(it) }
        }
    }

    override fun onCreate() {
        super.onCreate()
        PelacakStrongPoint.buatChannel(this)
        klien = LocationServices.getFusedLocationProviderClient(this)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val data = intent
        if (data == null) {
            stopSendiri()
            return START_NOT_STICKY
        }
        if (data.action == PelacakStrongPoint.ACTION_HENTIKAN) {
            stopSendiri()
            return START_NOT_STICKY
        }
        val jadwalId = data.getStringExtra(PelacakStrongPoint.EXTRA_JADWAL_ID)
        if (jadwalId == null) {
            stopSendiri()
            return START_NOT_STICKY
        }

        val baru = SesiPelacakan(
            jadwalPhId = jadwalId,
            nama = data.getStringExtra(PelacakStrongPoint.EXTRA_NAMA) ?: "strong point",
            latitude = data.getDoubleExtra(PelacakStrongPoint.EXTRA_LATITUDE, 0.0),
            longitude = data.getDoubleExtra(PelacakStrongPoint.EXTRA_LONGITUDE, 0.0),
            radiusM = data.getIntExtra(PelacakStrongPoint.EXTRA_RADIUS, 20),
            jamSelesai = data.getStringExtra(PelacakStrongPoint.EXTRA_JAM_SELESAI) ?: "23:59",
            tanggal = data.getStringExtra(PelacakStrongPoint.EXTRA_TANGGAL)
                ?: LocalDate.now().toString(),
            sesi = data.getStringExtra(PelacakStrongPoint.EXTRA_SESI)
        )
        if (sesi?.jadwalPhId == baru.jadwalPhId) {
            // Sesi yang sama sudah dipantau; pastikan foreground tetap aktif.
            pastikanForeground()
            return START_NOT_STICKY
        }

        sesi = baru
        batasAkhirMs = hitungBatasAkhir(baru)
        diLuarRadius = false
        terakhirPeringatanMs = 0L
        terakhirKirimMs = 0L

        if (System.currentTimeMillis() > batasAkhirMs) {
            stopSendiri()
            return START_NOT_STICKY
        }

        pastikanForeground()
        mulaiLokasi()
        return START_NOT_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        runCatching { klien.removeLocationUpdates(callback) }
        runCatching {
            NotificationManagerCompat.from(this).cancel(PelacakStrongPoint.ID_PERINGATAN)
        }
        scope.cancel()
        super.onDestroy()
    }

    private fun hitungBatasAkhir(sesi: SesiPelacakan): Long = runCatching {
        val tanggal = LocalDate.parse(sesi.tanggal)
        val jam = LocalTime.parse(sesi.jamSelesai)
        var akhir = ZonedDateTime.of(tanggal, jam, ZoneId.of("Asia/Makassar")).plusMinutes(30)
        // Sesi yang jam selesainya lewat tengah malam.
        if (!akhir.toLocalDate().isAfter(tanggal)) akhir = akhir.plusDays(1)
        akhir.toInstant().toEpochMilli()
    }.getOrDefault(Long.MAX_VALUE)

    private fun pastikanForeground() {
        val tipe = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION
        } else {
            0
        }
        ServiceCompat.startForeground(
            this,
            PelacakStrongPoint.ID_AKTIF,
            notifikasiAktif(),
            tipe
        )
    }

    private fun mulaiLokasi() {
        if (!Lokasi.punyaIzin(this)) {
            stopSendiri()
            return
        }
        runCatching { klien.removeLocationUpdates(callback) }
        val permintaan = LocationRequest.Builder(
            Priority.PRIORITY_HIGH_ACCURACY,
            PelacakStrongPoint.INTERVAL_LOKASI_MS
        )
            .setMinUpdateIntervalMillis(20_000L)
            .setMaxUpdateDelayMillis(60_000L)
            .setWaitForAccurateLocation(false)
            .build()
        try {
            klien.requestLocationUpdates(permintaan, callback, Looper.getMainLooper())
        } catch (_: SecurityException) {
            stopSendiri()
        }
    }

    private fun proses(lokasi: Location) {
        val aktif = sesi ?: return
        if (System.currentTimeMillis() > batasAkhirMs) {
            stopSendiri()
            return
        }

        val akurasi = if (lokasi.hasAccuracy()) lokasi.accuracy.toDouble() else 0.0
        val jarak = Lokasi.jarakMeter(
            lokasi.latitude,
            lokasi.longitude,
            aktif.latitude,
            aktif.longitude
        )
        val toleransi = akurasi.coerceIn(0.0, PelacakStrongPoint.TOLERANSI_AKURASI_MAKS_M)
        val keluar = (jarak - toleransi) > aktif.radiusM

        val sekarang = System.currentTimeMillis()
        if (keluar) {
            if (!diLuarRadius ||
                sekarang - terakhirPeringatanMs >= PelacakStrongPoint.JEDA_PERINGATAN_MS
            ) {
                tampilkanPeringatan(jarak)
                terakhirPeringatanMs = sekarang
            }
        } else if (diLuarRadius) {
            NotificationManagerCompat.from(this).cancel(PelacakStrongPoint.ID_PERINGATAN)
        }
        diLuarRadius = keluar

        kirimKeServer(lokasi)
    }

    private fun kirimKeServer(lokasi: Location) {
        val sekarang = System.currentTimeMillis()
        if (sekarang - terakhirKirimMs < PelacakStrongPoint.JEDA_KIRIM_MS) return
        if (!sedangKirim.compareAndSet(false, true)) return
        terakhirKirimMs = sekarang

        scope.launch {
            try {
                if (Graf.sesi.pengguna() == null) {
                    stopSendiri()
                    return@launch
                }
                Graf.repositori.kirimLokasi(
                    KirimLokasiRequest(
                        latitude = lokasi.latitude,
                        longitude = lokasi.longitude,
                        akurasiM = if (lokasi.hasAccuracy()) lokasi.accuracy.toDouble() else null,
                        capturedAt = Instant.ofEpochMilli(
                            if (lokasi.time > 0L) lokasi.time else sekarang
                        ).toString(),
                        isMockSuspect = Lokasi.adalahMock(lokasi)
                    )
                )
            } catch (_: Exception) {
                // Offline: titik berikutnya akan dicoba lagi.
            } finally {
                sedangKirim.set(false)
            }
        }
    }

    private fun notifikasiAktif(): android.app.Notification {
        val aktif = sesi
        val judul = "Sedang bertugas di ${aktif?.nama ?: "strong point"}"
        val isi = "Pemantauan lokasi aktif hingga ${aktif?.jamSelesai ?: "-"} WITA"
        return NotificationCompat.Builder(this, PelacakStrongPoint.CHANNEL_AKTIF)
            .setSmallIcon(android.R.drawable.ic_menu_mylocation)
            .setContentTitle(judul)
            .setContentText(isi)
            .setContentIntent(intentBukaAplikasi())
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .build()
    }

    private fun tampilkanPeringatan(jarak: Double) {
        if (Build.VERSION.SDK_INT >= 33 &&
            ContextCompat.checkSelfPermission(
                this,
                Manifest.permission.POST_NOTIFICATIONS
            ) != PackageManager.PERMISSION_GRANTED
        ) {
            return
        }
        val aktif = sesi ?: return
        val isi = "Anda berada ${jarak.roundToInt()} m dari ${aktif.nama} " +
                "(radius ${aktif.radiusM} m). Segera kembali ke area strong point atau lakukan check-out."
        val notifikasi = NotificationCompat.Builder(this, PelacakStrongPoint.CHANNEL_PERINGATAN)
            .setSmallIcon(android.R.drawable.ic_dialog_alert)
            .setContentTitle("Anda keluar dari area strong point")
            .setContentText(isi)
            .setStyle(NotificationCompat.BigTextStyle().bigText(isi))
            .setContentIntent(intentBukaAplikasi())
            .setAutoCancel(true)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setCategory(NotificationCompat.CATEGORY_ALARM)
            .build()
        runCatching {
            NotificationManagerCompat.from(this)
                .notify(PelacakStrongPoint.ID_PERINGATAN, notifikasi)
        }
    }

    private fun intentBukaAplikasi(): PendingIntent {
        val intent = Intent(this, MainActivity::class.java)
        return PendingIntent.getActivity(
            this,
            0,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    private fun stopSendiri() {
        runCatching {
            klien.removeLocationUpdates(callback)
        }
        runCatching {
            NotificationManagerCompat.from(this).cancel(PelacakStrongPoint.ID_PERINGATAN)
        }
        ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
        stopSelf()
    }
}
