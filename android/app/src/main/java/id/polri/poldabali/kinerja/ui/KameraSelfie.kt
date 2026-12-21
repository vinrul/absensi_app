package id.polri.poldabali.kinerja.ui

import android.graphics.Bitmap
import android.graphics.Matrix
import android.os.SystemClock
import android.util.Log
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageCapture
import androidx.camera.core.ImageCaptureException
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.view.PreviewView
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LocalLifecycleOwner
import id.polri.poldabali.kinerja.ui.theme.Warna
import id.polri.poldabali.kinerja.util.DetektorLiveness
import id.polri.poldabali.kinerja.util.Foto
import id.polri.poldabali.kinerja.util.HasilLiveness
import id.polri.poldabali.kinerja.util.PelacakLiveness
import java.io.File
import java.util.concurrent.Executors

private const val TAG_KAMERA = "KameraSelfie"

/**
 * Kamera depan untuk selfie absensi dengan active liveness.
 *
 * Tombol foto baru aktif setelah MediaPipe Face Landmarker mendeteksi wajah
 * dan tantangan liveness selesai (kedip mata, tengok ke samping, lalu ke arah
 * sebaliknya). Hasil foto disimpan ke berkas sementara lalu diproses oleh
 * `Selfie.proses` (potong wajah + kompres) sebelum dikirim.
 */
@Composable
fun KameraSelfieScreen(
    onBatal: () -> Unit,
    onHasil: (File, HasilLiveness) -> Unit
) {
    val konteks = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val eksekutor = remember { Executors.newSingleThreadExecutor() }
    val previewView = remember {
        PreviewView(konteks).apply { scaleType = PreviewView.ScaleType.FILL_CENTER }
    }

    var imageCapture by remember { mutableStateOf<ImageCapture?>(null) }
    var wajahTerlihat by remember { mutableStateOf(false) }
    var langkahLiveness by remember { mutableStateOf(0) }
    var livenessLulus by remember { mutableStateOf(false) }
    val pelacak = remember { PelacakLiveness() }
    var siapKamera by remember { mutableStateOf(false) }
    var memotret by remember { mutableStateOf(false) }
    var galat by remember { mutableStateOf<String?>(null) }

    DisposableEffect(lifecycleOwner) {
        var dibuang = false
        val future = ProcessCameraProvider.getInstance(konteks)
        future.addListener(
            {
                if (dibuang) return@addListener
                try {
                    val penyedia = future.get()
                    val pratinjau = Preview.Builder().build().also {
                        it.setSurfaceProvider(previewView.surfaceProvider)
                    }
                    val analisis = ImageAnalysis.Builder()
                        .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                        .setOutputImageFormat(ImageAnalysis.OUTPUT_IMAGE_FORMAT_RGBA_8888)
                        .build()

                    var terakhirAnalisis = 0L
                    var positifBerturut = 0
                    analisis.setAnalyzer(eksekutor) { proxy: ImageProxy ->
                        try {
                            val sekarang = SystemClock.elapsedRealtime()
                            if (sekarang - terakhirAnalisis < 350) return@setAnalyzer
                            terakhirAnalisis = sekarang

                            val bitmap = proxy.toBitmap()
                            val tegak = putar(bitmap, proxy.imageInfo.rotationDegrees)
                            try {
                                val sampel = DetektorLiveness.analisis(konteks, tegak)
                                val cukupBesar = sampel.adaWajah && sampel.cukup
                                positifBerturut = if (cukupBesar) positifBerturut + 1 else 0
                                wajahTerlihat = positifBerturut >= 2
                                if (!pelacak.selesai) {
                                    pelacak.proses(
                                        sampel.mataTertutup,
                                        sampel.mataTerbuka,
                                        sampel.arahTengok
                                    )
                                    val langkahBaru = pelacak.langkah
                                    if (langkahBaru != langkahLiveness) {
                                        langkahLiveness = langkahBaru
                                        if (langkahBaru >= 3) livenessLulus = true
                                    }
                                }
                            } finally {
                                if (tegak !== bitmap) tegak.recycle()
                                bitmap.recycle()
                            }
                        } catch (galat: Throwable) {
                            Log.w(TAG_KAMERA, "Analisis liveness gagal", galat)
                        } finally {
                            proxy.close()
                        }
                    }

                    val tangkap = ImageCapture.Builder()
                        .setCaptureMode(ImageCapture.CAPTURE_MODE_MINIMIZE_LATENCY)
                        .build()

                    penyedia.unbindAll()
                    penyedia.bindToLifecycle(
                        lifecycleOwner,
                        CameraSelector.DEFAULT_FRONT_CAMERA,
                        pratinjau,
                        analisis,
                        tangkap
                    )
                    imageCapture = tangkap
                    siapKamera = true
                } catch (galatKamera: Throwable) {
                    Log.e(TAG_KAMERA, "Kamera depan gagal dibuka", galatKamera)
                    galat = "Kamera depan tidak dapat dibuka: ${galatKamera.message ?: "kesalahan tidak dikenal"}"
                }
            },
            ContextCompat.getMainExecutor(konteks)
        )

        onDispose {
            dibuang = true
            eksekutor.shutdown()
            if (future.isDone) {
                runCatching { future.get().unbindAll() }
            }
        }
    }

    fun ambilFoto() {
        val capture = imageCapture ?: return
        if (!wajahTerlihat || !livenessLulus || memotret) return
        memotret = true
        galat = null
        val berkas = Foto.berkasSementara(File(konteks.cacheDir, "selfie"))
        val metadata = ImageCapture.Metadata().apply { isReversedHorizontal = true }
        val opsi = ImageCapture.OutputFileOptions.Builder(berkas)
            .setMetadata(metadata)
            .build()
        capture.takePicture(
            opsi,
            ContextCompat.getMainExecutor(konteks),
            object : ImageCapture.OnImageSavedCallback {
                override fun onImageSaved(output: ImageCapture.OutputFileResults) {
                    memotret = false
                    onHasil(berkas, HasilLiveness.LULUS_KEDIP_TENGOK)
                }

                override fun onError(exception: ImageCaptureException) {
                    memotret = false
                    galat = "Gagal mengambil foto: ${exception.message ?: "kesalahan kamera"}"
                }
            }
        )
    }

    val bisaFoto = siapKamera && wajahTerlihat && livenessLulus && !memotret && galat == null

    Box(Modifier.fillMaxSize().background(Color.Black)) {
        AndroidView(
            factory = { previewView },
            modifier = Modifier.fillMaxSize()
        )

        Canvas(
            Modifier
                .align(Alignment.Center)
                .offset(y = (-40).dp)
                .fillMaxWidth(0.62f)
                .aspectRatio(0.78f)
        ) {
            drawOval(
                color = when {
                    livenessLulus -> Color(0xFF7EE2B8)
                    wajahTerlihat -> Color(0xFFFDE68A)
                    else -> Color.White.copy(alpha = 0.75f)
                },
                style = Stroke(width = 3.dp.toPx())
            )
        }

        Box(
            Modifier
                .align(Alignment.TopStart)
                .systemBarsPadding()
                .padding(16.dp)
                .size(44.dp)
                .background(Color.Black.copy(alpha = 0.45f), CircleShape)
                .clickable(enabled = !memotret) { onBatal() },
            contentAlignment = Alignment.Center
        ) {
            Text(
                "✕",
                color = Color.White,
                style = MaterialTheme.typography.titleLarge,
                fontWeight = FontWeight.Bold
            )
        }

        Text(
            "Selfie Absensi",
            color = Color.White,
            style = MaterialTheme.typography.titleMedium,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier
                .align(Alignment.TopCenter)
                .systemBarsPadding()
                .padding(top = 24.dp)
        )

        Column(
            Modifier
                .align(Alignment.BottomCenter)
                .fillMaxWidth()
                .navigationBarsPadding()
                .background(Color.Black.copy(alpha = 0.55f))
                .padding(horizontal = 20.dp, vertical = 22.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(14.dp)
        ) {
            Surface(
                color = Color.Black.copy(alpha = 0.55f),
                shape = RoundedCornerShape(999.dp)
            ) {
                Text(
                    when {
                        galat != null -> galat!!
                        !siapKamera -> "Menyiapkan kamera depan…"
                        memotret -> "Mengambil foto…"
                        !wajahTerlihat -> "Arahkan wajah ke kamera depan"
                        !livenessLulus -> when (langkahLiveness) {
                            0 -> "Langkah 1/3: Kedipkan mata"
                            1 -> "Langkah 2/3: Tengok kepala ke samping"
                            else -> "Langkah 3/3: Tengok ke arah sebaliknya"
                        }

                        else -> "Liveness terverifikasi — tekan tombol untuk foto"
                    },
                    color = if (galat != null) Color(0xFFFFB4AB) else Color.White,
                    style = MaterialTheme.typography.bodyMedium,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp)
                )
            }

            if (memotret) {
                CircularProgressIndicator(color = Color.White)
            } else {
                Box(
                    Modifier
                        .size(78.dp)
                        .background(
                            if (bisaFoto) Color.White else Color.White.copy(alpha = 0.35f),
                            CircleShape
                        )
                        .clickable(enabled = bisaFoto) { ambilFoto() },
                    contentAlignment = Alignment.Center
                ) {
                    Box(
                        Modifier
                            .size(60.dp)
                            .background(
                                if (bisaFoto) Warna.Navy else Color.White.copy(alpha = 0.25f),
                                CircleShape
                            )
                    )
                }
            }

            if (galat != null) {
                Text(
                    "Tutup kamera lalu coba lagi.",
                    color = Color.White.copy(alpha = 0.8f),
                    style = MaterialTheme.typography.bodySmall
                )
            } else {
                Spacer(Modifier.height(2.dp))
                Text(
                    "Tantangan liveness: kedip mata lalu tengok kepala ke samping. Foto hanya dipakai untuk absensi dan diproses di perangkat.",
                    color = Color.White.copy(alpha = 0.8f),
                    style = MaterialTheme.typography.bodySmall,
                    textAlign = TextAlign.Center
                )
            }
        }
    }
}

private fun putar(bitmap: Bitmap, derajat: Int): Bitmap {
    if (derajat == 0) return bitmap
    val matriks = Matrix().apply { postRotate(derajat.toFloat()) }
    return Bitmap.createBitmap(bitmap, 0, 0, bitmap.width, bitmap.height, matriks, true)
}
