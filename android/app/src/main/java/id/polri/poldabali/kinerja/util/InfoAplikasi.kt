package id.polri.poldabali.kinerja.util

import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import id.polri.poldabali.kinerja.BuildConfig

/**
 * Identitas versi & kanal distribusi aplikasi Android.
 *
 * Kanal `play` dipakai bila aplikasi terpasang dari Google Play
 * (`com.android.vending`); selain itu (APK sideload, browser, ADB) kanal `apk`.
 */
object InfoAplikasi {
    const val PLATFORM = "android"
    const val KANAL_PLAY = "play"
    const val KANAL_APK = "apk"

    @Volatile
    private var kanalTersimpan: String? = null

    val versionCode: Int
        get() = BuildConfig.VERSION_CODE

    val versionName: String
        get() = BuildConfig.VERSION_NAME

    fun kanal(context: Context): String {
        kanalTersimpan?.let { return it }
        val baru = hitungKanal(context)
        kanalTersimpan = baru
        return baru
    }

    private fun hitungKanal(context: Context): String {
        val pm = context.packageManager
        val pemasang = runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                pm.getInstallSourceInfo(context.packageName).installingPackageName
            } else {
                @Suppress("DEPRECATION")
                pm.getInstallerPackageName(context.packageName)
            }
        }.getOrNull()
        return if (pemasang == "com.android.vending") KANAL_PLAY else KANAL_APK
    }
}
