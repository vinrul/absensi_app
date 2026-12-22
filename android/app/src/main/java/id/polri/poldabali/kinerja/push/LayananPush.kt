package id.polri.poldabali.kinerja.push

import com.google.firebase.messaging.FirebaseMessagingService
import com.google.firebase.messaging.RemoteMessage
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

/**
 * Penerima pesan FCM. Saat aplikasi di latar depan, notifikasi dibangun manual;
 * saat di latar belakang, FCM menampilkannya memakai channel `pengingat`.
 */
class LayananPush : FirebaseMessagingService() {
    @Suppress("DEPRECATION")
    override fun onNewToken(token: String) {
        val context = applicationContext
        CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
            runCatching { PushToken.perbaruiToken(context, token) }
        }
    }

    override fun onMessageReceived(message: RemoteMessage) {
        val judul = message.notification?.title ?: "SIAP Bali"
        val isi = message.notification?.body ?: "Ada pengingat baru."
        NotifikasiPush.tampilkan(applicationContext, judul, isi, message.data)
    }
}
