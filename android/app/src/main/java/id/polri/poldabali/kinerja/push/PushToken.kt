package id.polri.poldabali.kinerja.push

import android.content.Context
import android.util.Log
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import com.google.firebase.FirebaseApp
import com.google.firebase.messaging.FirebaseMessaging
import id.polri.poldabali.kinerja.BuildConfig
import id.polri.poldabali.kinerja.data.Api
import id.polri.poldabali.kinerja.data.PenyimpananSesi
import id.polri.poldabali.kinerja.data.dataStore
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlin.coroutines.resume

/**
 * Registrasi token Firebase Cloud Messaging ke backend (`POST/DELETE /push/token`).
 *
 * Token disimpan di DataStore agar dapat dinonaktifkan saat logout; token baru
 * dari `onNewToken` langsung dikirim bila sesi masih aktif.
 */
object PushToken {
    private const val TAG = "PushToken"
    private val KUNCI_TOKEN = stringPreferencesKey("fcm_token")

    private fun firebaseSiap(context: Context): Boolean =
        BuildConfig.FIREBASE_APP_ID.isNotBlank() &&
                FirebaseApp.getApps(context).isNotEmpty()

    suspend fun ambilToken(context: Context): String? {
        if (!firebaseSiap(context)) return null
        val messaging = runCatching { FirebaseMessaging.getInstance() }.getOrNull() ?: return null

        @Suppress("DEPRECATION")
        val tugasToken = messaging.token
        return suspendCancellableCoroutine { lanjut ->
            tugasToken
                .addOnSuccessListener { token -> if (lanjut.isActive) lanjut.resume(token) }
                .addOnFailureListener { galat ->
                    Log.w(TAG, "Gagal mengambil token FCM: ${galat.message}")
                    if (lanjut.isActive) lanjut.resume(null)
                }
        }
    }

    suspend fun simpanTokenLokal(context: Context, token: String) {
        runCatching {
            context.dataStore.edit { pref -> pref[KUNCI_TOKEN] = token }
        }
    }

    suspend fun bacaTokenLokal(context: Context): String? =
        runCatching { context.dataStore.data.first()[KUNCI_TOKEN] }.getOrNull()

    /** Ambil token FCM terbaru lalu daftarkan ke server bila sedang login. */
    suspend fun daftarkan(context: Context) {
        val token = ambilToken(context) ?: return
        perbaruiToken(context, token)
    }

    /** Simpan token (mis. dari onNewToken) dan kirim ke server bila sesi aktif. */
    suspend fun perbaruiToken(context: Context, token: String) {
        simpanTokenLokal(context, token)
        val sesi = PenyimpananSesi(context)
        if (sesi.aksesToken() == null) return
        val body = buildJsonObject {
            put("token", token)
            put("platform", "android")
            put("device_id", deviceId())
        }.toString()
        runCatching { Api(sesi).panggil("POST", "push/token", body) }
            .onFailure { Log.w(TAG, "Gagal mendaftarkan token push: ${it.message}") }
    }

    /** Nonaktifkan token di server dan hapus salinan lokal (dipanggil sebelum sesi dihapus). */
    suspend fun hapus(context: Context) {
        val token = bacaTokenLokal(context) ?: ambilToken(context) ?: return
        val sesi = PenyimpananSesi(context)
        if (sesi.aksesToken() != null) {
            val body = buildJsonObject { put("token", token) }.toString()
            runCatching { Api(sesi).panggil("DELETE", "push/token", body) }
                .onFailure { Log.w(TAG, "Gagal menonaktifkan token push: ${it.message}") }
        }
        runCatching { context.dataStore.edit { pref -> pref.remove(KUNCI_TOKEN) } }
    }

    private fun deviceId(): String =
        "${android.os.Build.MANUFACTURER} ${android.os.Build.MODEL}".trim().take(128)
}
