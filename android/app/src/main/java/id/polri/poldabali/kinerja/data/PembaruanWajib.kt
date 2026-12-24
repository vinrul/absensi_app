package id.polri.poldabali.kinerja.data

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

/** Payload 426 yang diterima klien dari server (field mengikuti envelope error). */
data class InfoPembaruanWajib(
    val platform: String,
    val channel: String,
    val minVersionCode: Int,
    val minVersionName: String,
    val storeUrl: String?,
    val apkUrl: String?,
    val apkSha256: String?,
    val message: String
)

/**
 * Status pembaruan wajib global. Diisi oleh lapisan API saat server membalas
 * 426 atau saat pemeriksaan `/aplikasi/versi` menyatakan wajib update.
 */
object PembaruanWajib {
    var info by mutableStateOf<InfoPembaruanWajib?>(null)
        private set

    fun catat(info: InfoPembaruanWajib) {
        if (this.info != info) this.info = info
    }

    fun bersihkan() {
        info = null
    }
}
