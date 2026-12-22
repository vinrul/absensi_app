package id.polri.poldabali.kinerja.push

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.Manifest
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import id.polri.poldabali.kinerja.MainActivity
import id.polri.poldabali.kinerja.R

/**
 * Kanal dan tampilan notifikasi push FCM (pengingat absensi & strong point).
 * FCM memakai channel id `pengingat` yang sama dengan yang dikirim server.
 */
object NotifikasiPush {
    const val CHANNEL_ID = "pengingat"
    private const val TAG_NOTIFIKASI = "pengingat"

    fun buatChannel(context: Context) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
        val manager = context.getSystemService(NotificationManager::class.java) ?: return
        val channel = NotificationChannel(
            CHANNEL_ID,
            "Pengingat Absensi & Strong Point",
            NotificationManager.IMPORTANCE_DEFAULT
        ).apply {
            description = "Pengingat jadwal strong point, absen masuk/keluar, dan piket"
        }
        manager.createNotificationChannel(channel)
    }

    fun tampilkan(
        context: Context,
        judul: String,
        isi: String,
        data: Map<String, String> = emptyMap()
    ) {
        buatChannel(context)
        if (Build.VERSION.SDK_INT >= 33 &&
            ContextCompat.checkSelfPermission(
                context,
                Manifest.permission.POST_NOTIFICATIONS
            ) != PackageManager.PERMISSION_GRANTED
        ) {
            return
        }

        val intent = Intent(context, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP
        }
        val pending = PendingIntent.getActivity(
            context,
            0,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val notifikasi = NotificationCompat.Builder(context, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_stat_pengingat)
            .setContentTitle(judul)
            .setContentText(isi)
            .setStyle(NotificationCompat.BigTextStyle().bigText(isi))
            .setContentIntent(pending)
            .setAutoCancel(true)
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .build()

        val id = (data["jenis"] ?: TAG_NOTIFIKASI).hashCode()
        runCatching {
            NotificationManagerCompat.from(context).notify(id, notifikasi)
        }
    }
}
