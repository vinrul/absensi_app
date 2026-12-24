package id.polri.poldabali.kinerja.util

import android.app.Activity
import android.util.Log
import com.google.android.play.core.appupdate.AppUpdateInfo
import com.google.android.play.core.appupdate.AppUpdateManager
import com.google.android.play.core.appupdate.AppUpdateManagerFactory
import com.google.android.play.core.appupdate.AppUpdateOptions
import com.google.android.play.core.install.model.AppUpdateType
import com.google.android.play.core.install.model.UpdateAvailability

/**
 * Pemeriksaan pembaruan Play Store saat aplikasi dibuka.
 *
 * Mode IMMEDIATE dipakai agar Play Store langsung menampilkan layar pembaruan
 * penuh; setelah selesai aplikasi dimulai ulang. API ini hanya berlaku untuk
 * aplikasi yang dipasang dari Play Store — build debug/sideload akan
 * dilewati tanpa mengganggu pengguna.
 */
object PembaruanAplikasi {
    private const val TAG = "PembaruanAplikasi"
    private const val KODE_PERMINTAAN = 7301

    private var manajer: AppUpdateManager? = null
    private var sudahDiperiksa = false
    private var sedangMemeriksa = false

    /** Dipanggil sekali saat proses aplikasi dibuka. Khusus kanal Play Store. */
    fun saatDibuka(activity: Activity) {
        if (InfoAplikasi.kanal(activity) != InfoAplikasi.KANAL_PLAY) return
        if (sudahDiperiksa) return
        sudahDiperiksa = true
        periksa(activity, bolehMemulaiBaru = true)
    }

    /** Dipanggil saat activity kembali aktif untuk melanjutkan alur yang terputus. */
    fun saatKembali(activity: Activity) {
        if (InfoAplikasi.kanal(activity) != InfoAplikasi.KANAL_PLAY) return
        periksa(activity, bolehMemulaiBaru = false)
    }

    /**
     * Dipanggil dari layar pembaruan wajib (HTTP 426) untuk kanal Play Store.
     * Bila Play In-App Update tidak tersedia, pemanggil diarahkan membuka
     * halaman Play Store di browser.
     */
    fun cobaPerbarui(activity: Activity, onTidakTersedia: () -> Unit) {
        if (InfoAplikasi.kanal(activity) != InfoAplikasi.KANAL_PLAY) {
            onTidakTersedia()
            return
        }
        val m = manajer ?: AppUpdateManagerFactory.create(activity).also { manajer = it }
        m.appUpdateInfo
            .addOnSuccessListener(activity) { info ->
                val bisa =
                    info.updateAvailability() == UpdateAvailability.UPDATE_AVAILABLE &&
                            info.isUpdateTypeAllowed(AppUpdateType.IMMEDIATE)
                if (bisa) {
                    mulai(m, activity, info)
                } else {
                    onTidakTersedia()
                }
            }
            .addOnFailureListener(activity) { onTidakTersedia() }
    }

    private fun periksa(activity: Activity, bolehMemulaiBaru: Boolean) {
        if (InfoAplikasi.kanal(activity) != InfoAplikasi.KANAL_PLAY) return
        if (sedangMemeriksa) return
        sedangMemeriksa = true
        val m = manajer ?: AppUpdateManagerFactory.create(activity).also { manajer = it }
        m.appUpdateInfo
            .addOnSuccessListener(activity) { info ->
                sedangMemeriksa = false
                val sedangBerjalan =
                    info.updateAvailability() ==
                            UpdateAvailability.DEVELOPER_TRIGGERED_UPDATE_IN_PROGRESS
                val adaPembaruan =
                    info.updateAvailability() == UpdateAvailability.UPDATE_AVAILABLE &&
                            info.isUpdateTypeAllowed(AppUpdateType.IMMEDIATE)
                if (sedangBerjalan || (bolehMemulaiBaru && adaPembaruan)) {
                    mulai(m, activity, info)
                } else if (bolehMemulaiBaru) {
                    Log.d(TAG, "Tidak ada pembaruan Play Store yang dapat diterapkan")
                }
            }
            .addOnFailureListener(activity) { galat ->
                sedangMemeriksa = false
                // Build debug/sideload tidak punya metadata Play Store.
                Log.d(TAG, "Pemeriksaan pembaruan dilewati: ${galat.message}")
            }
    }

    private fun mulai(manajer: AppUpdateManager, activity: Activity, info: AppUpdateInfo) {
        try {
            manajer.startUpdateFlowForResult(
                info,
                activity,
                AppUpdateOptions.newBuilder(AppUpdateType.IMMEDIATE).build(),
                KODE_PERMINTAAN
            )
        } catch (galat: Exception) {
            Log.w(TAG, "Alur pembaruan tidak dapat dimulai: ${galat.message}")
        }
    }
}
