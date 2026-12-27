package id.polri.poldabali.kinerja.ui

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.core.content.FileProvider
import id.polri.poldabali.kinerja.data.Api
import id.polri.poldabali.kinerja.data.InfoPembaruanWajib
import id.polri.poldabali.kinerja.ui.theme.Warna
import id.polri.poldabali.kinerja.util.InfoAplikasi
import id.polri.poldabali.kinerja.util.PembaruanAplikasi
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.io.FileOutputStream
import java.security.MessageDigest
import java.util.concurrent.TimeUnit

private tailrec fun Context.cariActivity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.cariActivity()
    else -> null
}

private fun bukaTautan(konteks: Context, alamat: String?) {
    val url = alamat?.trim()?.takeIf { it.startsWith("https://") }
        ?: "https://play.google.com/store/apps/details?id=${konteks.packageName}"
    runCatching {
        konteks.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
    }
}

private fun alamatApk(info: InfoPembaruanWajib): String? {
    val mentah = info.apkUrl?.trim().orEmpty()
    if (mentah.isEmpty()) return null
    val absolut = Api.urlAbsolut(mentah)
    return absolut.takeIf { it.startsWith("https://") || it.startsWith("http://") }
}

private suspend fun unduhApk(
    konteks: Context,
    info: InfoPembaruanWajib,
    onProgres: (Int?) -> Unit
): File = withContext(Dispatchers.IO) {
    val alamat = alamatApk(info) ?: error("URL APK belum diatur admin.")
    val folder = File(konteks.cacheDir, "absensi").apply { mkdirs() }
    val nama = info.minVersionName.ifBlank { "baru" }.replace(Regex("[^A-Za-z0-9._-]"), "_")
    val berkas = File(folder, "siap-bali-$nama.apk")
    val klien = OkHttpClient.Builder()
        .connectTimeout(20, TimeUnit.SECONDS)
        .readTimeout(180, TimeUnit.SECONDS)
        .build()
    klien.newCall(Request.Builder().url(alamat).get().build()).execute().use { respons ->
        if (!respons.isSuccessful) error("Unduhan gagal (${respons.code}).")
        val badan = respons.body ?: error("Berkas APK kosong.")
        val total = badan.contentLength().takeIf { it > 0 }
        val digest = MessageDigest.getInstance("SHA-256")
        var dibaca = 0L
        badan.byteStream().use { masukan ->
            FileOutputStream(berkas).use { keluaran ->
                val buffer = ByteArray(64 * 1024)
                while (true) {
                    val n = masukan.read(buffer)
                    if (n <= 0) break
                    keluaran.write(buffer, 0, n)
                    digest.update(buffer, 0, n)
                    dibaca += n
                    if (total != null) {
                        onProgres(((dibaca * 100) / total).toInt().coerceIn(0, 100))
                    }
                }
                keluaran.flush()
            }
        }
        val sha = digest.digest().joinToString("") { "%02x".format(it) }
        val harap = info.apkSha256?.trim()?.lowercase().orEmpty()
        if (harap.isNotEmpty() && harap != sha) {
            berkas.delete()
            error("Checksum APK tidak cocok. Unduhan dibatalkan.")
        }
    }
    berkas
}

private fun pasangApk(konteks: Context, berkas: File): String? {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O &&
        !konteks.packageManager.canRequestPackageInstalls()
    ) {
        runCatching {
            konteks.startActivity(
                Intent(
                    Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                    Uri.parse("package:${konteks.packageName}")
                ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            )
        }
        return "Izinkan pemasangan dari aplikasi ini, lalu tekan tombol unduh lagi."
    }
    return runCatching {
        val uri = FileProvider.getUriForFile(
            konteks,
            "${konteks.packageName}.fileprovider",
            berkas
        )
        konteks.startActivity(
            Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, "application/vnd.android.package-archive")
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
            }
        )
        null
    }.getOrElse { galat ->
        "Tidak dapat membuka pemasang APK: ${galat.message ?: "kesalahan tidak dikenal"}"
    }
}

/**
 * Layar blocking saat server menolak versi lama (HTTP 426) atau pemeriksaan
 * `/aplikasi/versi` menyatakan wajib update. Tidak ada tombol lanjut.
 */
@Composable
fun LayarPembaruan(info: InfoPembaruanWajib) {
    val konteks = LocalContext.current
    val activity = konteks.cariActivity()
    val scope = rememberCoroutineScope()
    val kanalApk = info.channel == InfoAplikasi.KANAL_APK
    var mengunduh by remember { mutableStateOf(false) }
    var progres by remember { mutableStateOf<Int?>(null) }
    var galat by remember { mutableStateOf<String?>(null) }
    var berkasApk by remember { mutableStateOf<File?>(null) }
    var keterangan by remember { mutableStateOf<String?>(null) }

    Box(
        Modifier
            .fillMaxSize()
            .background(Warna.Navy)
            .imePadding()
    ) {
        Column(
            Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(24.dp),
            verticalArrangement = Arrangement.Center
        ) {
            Text(
                "SIAP Bali",
                style = MaterialTheme.typography.headlineMedium,
                color = Color.White,
                textAlign = TextAlign.Center,
                modifier = Modifier.fillMaxWidth()
            )
            Text(
                "Sistem Informasi Absensi Parame Bali",
                style = MaterialTheme.typography.bodyMedium,
                color = Warna.NavySoft,
                textAlign = TextAlign.Center,
                modifier = Modifier.fillMaxWidth()
            )

            Spacer(Modifier.height(20.dp))

            Surface(
                shape = RoundedCornerShape(18.dp),
                color = Color.White,
                modifier = Modifier.fillMaxWidth()
            ) {
                Column(Modifier.padding(20.dp)) {
                    Text(
                        "Perbarui Aplikasi",
                        style = MaterialTheme.typography.titleLarge,
                        color = Warna.Teks
                    )
                    Spacer(Modifier.height(8.dp))
                    Text(
                        info.message.ifBlank {
                            "Versi aplikasi Anda sudah tidak didukung. Silakan perbarui SIAP Bali ke versi ${info.minVersionName}."
                        },
                        style = MaterialTheme.typography.bodyMedium,
                        color = Warna.TeksLembut
                    )

                    if (info.minVersionName.isNotBlank()) {
                        Spacer(Modifier.height(12.dp))
                        Text(
                            "Versi minimum: ${info.minVersionName}",
                            style = MaterialTheme.typography.titleMedium,
                            color = Warna.Navy
                        )
                    }

                    if (kanalApk && !info.apkSha256.isNullOrBlank()) {
                        Spacer(Modifier.height(8.dp))
                        Text(
                            "SHA-256 APK: ${info.apkSha256}",
                            style = MaterialTheme.typography.bodySmall,
                            color = Warna.TeksLembut
                        )
                    }

                    Spacer(Modifier.height(8.dp))
                    Text(
                        if (kanalApk) {
                            "Aplikasi ini dipasang dari berkas APK (bukan Play Store). Unduh APK terbaru, lalu konfirmasi pemasangan. Data dan antrean offline tetap aman bila tidak menghapus aplikasi."
                        } else {
                            "Perbarui aplikasi melalui Play Store. Setelah selesai, buka kembali aplikasi."
                        },
                        style = MaterialTheme.typography.bodySmall,
                        color = Warna.TeksLembut
                    )

                    if (mengunduh) {
                        Spacer(Modifier.height(14.dp))
                        val persen = progres
                        if (persen != null) {
                            LinearProgressIndicator(
                                progress = { persen / 100f },
                                modifier = Modifier.fillMaxWidth(),
                                color = Warna.Navy
                            )
                            Spacer(Modifier.height(6.dp))
                            Text(
                                "Mengunduh APK… $persen%",
                                style = MaterialTheme.typography.bodySmall,
                                color = Warna.TeksLembut
                            )
                        } else {
                            LinearProgressIndicator(
                                modifier = Modifier.fillMaxWidth(),
                                color = Warna.Navy
                            )
                            Spacer(Modifier.height(6.dp))
                            Text(
                                "Mengunduh APK…",
                                style = MaterialTheme.typography.bodySmall,
                                color = Warna.TeksLembut
                            )
                        }
                    }

                    if (!keterangan.isNullOrBlank()) {
                        Spacer(Modifier.height(12.dp))
                        Text(
                            keterangan!!,
                            style = MaterialTheme.typography.bodySmall,
                            color = Warna.Kuning
                        )
                    }
                    if (!galat.isNullOrBlank()) {
                        Spacer(Modifier.height(12.dp))
                        Text(
                            galat!!,
                            style = MaterialTheme.typography.bodySmall,
                            color = Warna.Merah
                        )
                    }

                    Spacer(Modifier.height(18.dp))

                    Button(
                        onClick = {
                            galat = null
                            keterangan = null
                            if (kanalApk) {
                                val tersimpan = berkasApk
                                if (tersimpan != null && tersimpan.exists()) {
                                    keterangan = pasangApk(konteks, tersimpan)
                                } else {
                                    mengunduh = true
                                    progres = null
                                    scope.launch {
                                        try {
                                            val berkas = unduhApk(konteks, info) { progres = it }
                                            berkasApk = berkas
                                            keterangan = pasangApk(konteks, berkas)
                                        } catch (e: Exception) {
                                            galat = e.message ?: "Unduhan APK gagal."
                                        } finally {
                                            mengunduh = false
                                        }
                                    }
                                }
                            } else {
                                val cadangan = {
                                    bukaTautan(konteks, info.storeUrl)
                                }
                                if (activity != null) {
                                    PembaruanAplikasi.cobaPerbarui(activity, cadangan)
                                } else {
                                    cadangan()
                                }
                            }
                        },
                        enabled = !mengunduh && (!kanalApk || !info.apkUrl.isNullOrBlank()),
                        modifier = Modifier.fillMaxWidth(),
                        colors = ButtonDefaults.buttonColors(containerColor = Warna.Navy)
                    ) {
                        Text(
                            when {
                                mengunduh -> "Mengunduh…"
                                kanalApk -> "Unduh APK Terbaru"
                                else -> "Perbarui di Play Store"
                            },
                            fontWeight = FontWeight.SemiBold
                        )
                    }
                }
            }

            Spacer(Modifier.height(16.dp))
            Text(
                "Aplikasi tidak dapat dipakai sebelum diperbarui.",
                style = MaterialTheme.typography.bodySmall,
                color = Warna.NavySoft,
                textAlign = TextAlign.Center,
                modifier = Modifier.fillMaxWidth()
            )
        }
    }
}
