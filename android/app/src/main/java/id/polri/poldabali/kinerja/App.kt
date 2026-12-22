package id.polri.poldabali.kinerja

import android.app.Application
import com.google.firebase.FirebaseApp
import com.google.firebase.FirebaseOptions
import id.polri.poldabali.kinerja.data.Graf
import id.polri.poldabali.kinerja.push.NotifikasiPush
import id.polri.poldabali.kinerja.sync.PelacakLokasi
import id.polri.poldabali.kinerja.sync.PelacakStrongPoint
import id.polri.poldabali.kinerja.sync.Sinkronisasi

class App : Application() {
    override fun onCreate() {
        super.onCreate()
        inisialisasiFirebase()
        Graf.init(this)
        NotifikasiPush.buatChannel(this)
        PelacakStrongPoint.buatChannel(this)
        Sinkronisasi.jadwalkan(this)
        PelacakLokasi.jadwalkan(this)
        PelacakLokasi.segera(this)
    }

    /** Inisialisasi Firebase manual dari BuildConfig (tanpa plugin google-services). */
    private fun inisialisasiFirebase() {
        if (BuildConfig.FIREBASE_APP_ID.isBlank()) return
        if (FirebaseApp.getApps(this).isNotEmpty()) return
        runCatching {
            val opsi = FirebaseOptions.Builder()
                .setApiKey(BuildConfig.FIREBASE_API_KEY)
                .setApplicationId(BuildConfig.FIREBASE_APP_ID)
                .setProjectId(BuildConfig.FIREBASE_PROJECT_ID)
                .setGcmSenderId(BuildConfig.FIREBASE_SENDER_ID)
                .build()
            FirebaseApp.initializeApp(this, opsi)
        }.onFailure {
            android.util.Log.w("SiapBali", "Firebase gagal diinisialisasi: ${it.message}")
        }
    }
}
