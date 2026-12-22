package id.polri.poldabali.kinerja.ui

import android.Manifest
import android.content.pm.PackageManager
import android.location.Location
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.List
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.DateRange
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Lock
import androidx.compose.material.icons.filled.Person
import androidx.compose.material.icons.filled.Place
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.core.content.ContextCompat
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions
import id.polri.poldabali.kinerja.data.Absensi
import id.polri.poldabali.kinerja.data.AbsensiPh
import id.polri.poldabali.kinerja.data.ApiException
import id.polri.poldabali.kinerja.data.JadwalPhSaya
import id.polri.poldabali.kinerja.data.KonteksAbsensi
import id.polri.poldabali.kinerja.data.KonteksStrong
import id.polri.poldabali.kinerja.data.TitikDinas
import id.polri.poldabali.kinerja.data.TitikPenempatan
import id.polri.poldabali.kinerja.lokasi.Lokasi
import id.polri.poldabali.kinerja.ui.theme.Warna
import id.polri.poldabali.kinerja.util.HasilLiveness
import id.polri.poldabali.kinerja.util.HasilSelfie
import id.polri.poldabali.kinerja.util.Selfie
import kotlinx.coroutines.launch
import java.io.File
import java.time.Instant
import java.time.LocalDate
import java.util.Locale
import java.util.UUID

private const val HALAMAN_BERANDA = 0
private const val HALAMAN_STATUS = 1
private const val HALAMAN_LOKASI = 2
private const val HALAMAN_SCAN = 3
private const val HALAMAN_FOTO = 4
private const val HALAMAN_RIWAYAT = 5
private const val HALAMAN_PIKET = 6

private const val PREFIX_QR_TITIK = "SIAPBALI:TITIK:"
private const val PREFIX_QR_APEL = "SIAPBALI:APEL:"

private data class QrAbsensi(val kode: String, val apel: Boolean)

private fun qrAbsensiDari(isi: String?): QrAbsensi? {
    val teks = isi?.trim()?.uppercase(Locale.US) ?: return null
    val prefix = when {
        teks.startsWith(PREFIX_QR_TITIK) -> PREFIX_QR_TITIK
        teks.startsWith(PREFIX_QR_APEL) -> PREFIX_QR_APEL
        else -> return null
    }
    val kode = teks.removePrefix(prefix)
    if (kode.length != 12 || !kode.all { huruf -> huruf in '0'..'9' || huruf in 'A'..'F' }) {
        return null
    }
    return QrAbsensi(kode = kode, apel = prefix == PREFIX_QR_APEL)
}

private data class OpsiStatus(
    val nilai: String,
    val label: String,
    val ikon: ImageVector,
    val keterangan: String? = null
)

private val STATUS_KEHADIRAN = listOf(
    OpsiStatus("dinas_kantor", "Dinas Kantor", Icons.Filled.Home, "Wajib di dalam radius kantor"),
    OpsiStatus("dinas_luar", "Dinas Luar", Icons.Filled.Place, "Wajib check-in dan check-out"),
    OpsiStatus("ph", "PH / Strong Point", Icons.Filled.Person, "Sesuai jadwal strong point"),
    OpsiStatus("piket", "Piket / Shift", Icons.Filled.Lock, "8/12/24 jam, bebas, atau lepas dinas"),
    OpsiStatus("operasi", "Operasi / Pam", Icons.Filled.Warning, "Boleh di luar radius kantor"),
    OpsiStatus("pendidikan", "Pendidikan", Icons.Filled.Person, "Khusus personel pendidikan"),
    OpsiStatus("cuti", "Cuti", Icons.Filled.DateRange, "Cukup satu catatan per hari"),
    OpsiStatus("izin", "Izin", Icons.AutoMirrored.Filled.List, "Cukup satu catatan per hari"),
    OpsiStatus("sakit", "Sakit", Icons.Filled.Favorite, "Cukup satu catatan per hari")
)

private data class OpsiPiket(
    val nilai: String,
    val label: String,
    val keterangan: String
)

private val OPSI_PIKET = listOf(
    OpsiPiket("delapan_jam", "Piket 8 Jam", "Check-out maksimal 9 jam"),
    OpsiPiket("dua_belas_jam", "Piket 12 Jam", "Check-out maksimal 13 jam"),
    OpsiPiket("dua_puluh_empat_jam", "Piket 24 Jam", "Check-out maksimal 25 jam"),
    OpsiPiket("bebas", "Piket Bebas", "Cukup check-in, tanpa radius"),
    OpsiPiket("lepas_dinas", "Lepas Dinas", "Cukup check-in dan selfie")
)

private data class OpsiLanjutPh(
    val nilai: String,
    val label: String,
    val keterangan: String
)

private val OPSI_LANJUT_PH = listOf(
    OpsiLanjutPh("selesai", "Selesai", "Tidak melanjutkan dinas setelah strong point."),
    OpsiLanjutPh(
        "dinas_kantor",
        "Lanjut Dinas Kantor",
        "Tanpa check-in lagi; check-out di kantor di akhir hari."
    ),
    OpsiLanjutPh(
        "dinas_luar",
        "Lanjut Dinas Luar",
        "Check-out strong point menjadi awal Dinas Luar; check-out di akhir tugas."
    )
)

private data class SesiStrongRiwayat(
    val sesi: String,
    val jadwal: String,
    val titik: String,
    val masuk: String?,
    val pulang: String?
)

private data class StatusRiwayat(
    val label: String,
    val masuk: List<String>,
    val pulang: List<String>
)

private data class BarisRiwayatHarian(
    val tanggal: String,
    val status: List<StatusRiwayat>,
    val strong: List<SesiStrongRiwayat>
)

@Composable
fun AbsensiScreen(vm: KinerjaViewModel) {
    val konteksApp = LocalContext.current
    val skop = rememberCoroutineScope()

    var halaman by rememberSaveable { mutableIntStateOf(HALAMAN_BERANDA) }
    var status by rememberSaveable { mutableStateOf<String?>(null) }
    var piketJenis by rememberSaveable { mutableStateOf<String?>(null) }
    var jenis by rememberSaveable { mutableStateOf("masuk") }
    var jadwalId by rememberSaveable { mutableStateOf<String?>(null) }
    var checkout by rememberSaveable { mutableStateOf(false) }
    var checkoutLuar by rememberSaveable { mutableStateOf(false) }
    var lanjutStatus by rememberSaveable { mutableStateOf("selesai") }
    var offline by rememberSaveable { mutableStateOf(false) }

    var lat by remember { mutableStateOf<Double?>(null) }
    var lng by remember { mutableStateOf<Double?>(null) }
    var akurasi by remember { mutableStateOf<Double?>(null) }
    var mock by remember { mutableStateOf(false) }
    var devOptions by remember { mutableStateOf(false) }
    var aplikasiMock by remember { mutableStateOf<String?>(null) }
    var mengambilLokasi by remember { mutableStateOf(false) }

    var kameraSelfieTerbuka by remember { mutableStateOf(false) }
    var fotoBase64 by remember { mutableStateOf<String?>(null) }
    var liveness by remember { mutableStateOf<HasilLiveness?>(null) }
    var memprosesFoto by remember { mutableStateOf(false) }
    var galatFoto by remember { mutableStateOf<String?>(null) }
    var ukuranFotoKb by remember { mutableStateOf<Int?>(null) }

    var kodeQr by remember { mutableStateOf<String?>(null) }
    var galatQr by remember { mutableStateOf<String?>(null) }
    var jenisQr by remember { mutableStateOf<String?>(null) }
    var titikApelQrState by remember { mutableStateOf<TitikDinas?>(null) }
    val titikApelQr = titikApelQrState
    var apelKodeOffline by remember { mutableStateOf(false) }
    var mencariApel by remember { mutableStateOf(false) }

    val bulanAwal = remember {
        val acuan = runCatching {
            LocalDate.parse(vm.konteksAbsensi?.tanggal ?: vm.absensiHariIni?.tanggal ?: "")
        }.getOrNull() ?: LocalDate.now()
        acuan.withDayOfMonth(1).toString() to acuan.withDayOfMonth(acuan.lengthOfMonth()).toString()
    }
    var riwayatDari by rememberSaveable { mutableStateOf(bulanAwal.first) }
    var riwayatSampai by rememberSaveable { mutableStateOf(bulanAwal.second) }

    val hariIni = vm.absensiHariIni
    val muatKonteks = vm.memuatKonteksAbsensi
    val sesiTerpilih = vm.konteksAbsensi?.jadwalStrong?.firstOrNull { it.jadwalPhId == jadwalId }
    val titikStrong = if (sesiTerpilih == null) {
        emptyList()
    } else if (sesiTerpilih.titikPenempatan.isNotEmpty()) {
        sesiTerpilih.titikPenempatan
    } else {
        listOf(
            TitikPenempatan(
                id = sesiTerpilih.jadwalPhId,
                nama = sesiTerpilih.strongPointNama,
                latitude = sesiTerpilih.latitude,
                longitude = sesiTerpilih.longitude,
                radiusM = sesiTerpilih.radiusM
            )
        )
    }
    val latKini = lat
    val lngKini = lng
    val titikStrongTerdekat = if (latKini != null && lngKini != null) {
        titikStrong.minByOrNull { jarakMeter(latKini, lngKini, it.latitude, it.longitude) }
    } else {
        null
    }
    val titikPeta = titikUntukPeta(vm, status, sesiTerpilih, titikStrongTerdekat, titikApelQr)
    val jarakStrong = if (latKini != null && lngKini != null && titikStrongTerdekat != null) {
        jarakMeter(latKini, lngKini, titikStrongTerdekat.latitude, titikStrongTerdekat.longitude)
    } else {
        null
    }
    val jarakApel = if (lat != null && lng != null && titikApelQr != null) {
        jarakMeter(lat!!, lng!!, titikApelQr.latitude, titikApelQr.longitude)
    } else {
        null
    }
    val dalamRadiusKantor = vm.titikTerdekat?.terdekat?.dalamRadius == true
    val dalamRadiusStrong =
        jarakStrong != null && titikStrongTerdekat != null && jarakStrong <= titikStrongTerdekat.radiusM
    val dalamRadiusApel = jarakApel != null && jarakApel <= (titikApelQr?.radiusM ?: 0)
    val dalamRadius = when {
        status == "ph" -> dalamRadiusStrong
        titikApelQr != null -> dalamRadiusApel
        else -> dalamRadiusKantor
    }
    val butuhRadius = (status == "dinas_kantor" && !checkoutLuar) ||
            status == "ph" ||
            (status == "piket" && piketJenis != "bebas")
    val butuhLokasi = status == null ||
            status !in listOf("cuti", "izin", "sakit", "pendidikan", "lepas_dinas")
    val wajibSelfie = status != null && status !in listOf("cuti", "izin", "sakit")
    val jarakTampil = when {
        status == "ph" -> jarakStrong
        titikApelQr != null -> jarakApel
        else -> vm.titikTerdekat?.terdekat?.jarakM
    }
    val radiusTampil = when {
        status == "ph" -> titikStrongTerdekat?.radiusM ?: sesiTerpilih?.radiusM
        titikApelQr != null -> titikApelQr.radiusM
        else -> vm.titikTerdekat?.terdekat?.radiusM
    }
    val namaTitik = when {
        status == "ph" -> titikStrongTerdekat?.nama ?: sesiTerpilih?.strongPointNama
        titikApelQr != null -> titikApelQr.nama
        else -> titikPeta?.nama
    }
    val daftarTitikQr = vm.titikTerdekat?.titik.orEmpty()
    val daftarKodeQr = daftarTitikQr.filter { !it.kode.isNullOrBlank() }
    val idTitikTerdekat = vm.titikTerdekat?.terdekat?.titikId
    val titikQrCocok = if (jenisQr == "titik") {
        kodeQr?.let { kode ->
            val kandidat = if (idTitikTerdekat != null) {
                daftarKodeQr.filter { it.id == idTitikTerdekat }
            } else {
                daftarKodeQr
            }
            kandidat.firstOrNull { it.kode?.equals(kode, ignoreCase = true) == true }
        }
    } else {
        null
    }
    val perluScan = status == "dinas_kantor" && !checkoutLuar
    val bisaCheckoutLuar = checkout &&
            status == "dinas_kantor" &&
            !checkoutLuar &&
            (vm.konteksAbsensi?.bisaCheckoutLuar == true ||
                    vm.konteksAbsensi?.bisaAlihDinasLuar == true)
    val pilihanLanjutPh = checkout &&
            status == "ph" &&
            sesiTerpilih != null &&
            (sesiTerpilih.sesi == "pagi" ||
                    (sesiTerpilih.sesi == null && sesiTerpilih.jamMulai < "12:00"))
    val qrValid = when {
        kodeQr == null -> false
        jenisQr == "apel" -> titikApelQr != null || apelKodeOffline
        else -> daftarKodeQr.isEmpty() || titikQrCocok != null
    }

    fun punya(izin: String) =
        ContextCompat.checkSelfPermission(konteksApp, izin) == PackageManager.PERMISSION_GRANTED

    suspend fun ambilLokasi() {
        mengambilLokasi = true
        try {
            val lokasi = Lokasi.ambil(konteksApp)
            lat = lokasi.latitude
            lng = lokasi.longitude
            akurasi = lokasi.accuracy.toDouble()
            val kondisi = Lokasi.kondisi(konteksApp, lokasi)
            mock = kondisi.mock
            devOptions = kondisi.developerOptions
            aplikasiMock = kondisi.aplikasiMock
            vm.cekLokasi(lokasi.latitude, lokasi.longitude, lokasi.accuracy.toDouble())
        } catch (galat: Exception) {
            vm.pesanGalat(galat.message ?: "Gagal mengambil lokasi")
        } finally {
            mengambilLokasi = false
        }
    }

    val mintaLokasi = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions()
    ) { hasil ->
        if (hasil.values.any { it }) {
            skop.launch { ambilLokasi() }
        } else {
            vm.pesanGalat("Izin lokasi diperlukan untuk absensi berbasis radius")
        }
    }

    fun mintaAtauAmbilLokasi() {
        if (punya(Manifest.permission.ACCESS_FINE_LOCATION) ||
            punya(Manifest.permission.ACCESS_COARSE_LOCATION)
        ) {
            skop.launch { ambilLokasi() }
        } else {
            mintaLokasi.launch(
                arrayOf(
                    Manifest.permission.ACCESS_FINE_LOCATION,
                    Manifest.permission.ACCESS_COARSE_LOCATION
                )
            )
        }
    }

    val opsiScan = remember {
        ScanOptions().apply {
            setDesiredBarcodeFormats(ScanOptions.QR_CODE)
            setPrompt("Pindai QR titik dinas atau titik apel")
            setBeepEnabled(false)
            setOrientationLocked(false)
        }
    }

    val scanLauncher = rememberLauncherForActivityResult(ScanContract()) { hasil ->
        val qr = qrAbsensiDari(hasil.contents)
        if (qr == null) {
            kodeQr = null
            jenisQr = null
            titikApelQrState = null
            apelKodeOffline = false
            galatQr = "QR tidak dikenali. Pindai QR resmi titik dinas atau titik apel SIAP Bali."
            return@rememberLauncherForActivityResult
        }
        if (qr.apel && checkout) {
            kodeQr = null
            jenisQr = null
            titikApelQrState = null
            apelKodeOffline = false
            galatQr = "QR titik apel hanya untuk check-in. Check-out dilakukan di titik dinas."
            return@rememberLauncherForActivityResult
        }
        kodeQr = qr.kode
        jenisQr = if (qr.apel) "apel" else "titik"
        titikApelQrState = null
        apelKodeOffline = false
        galatQr = null
        if (!qr.apel) {
            vm.pesanSukses("QR titik dinas terbaca. Validasi titik dicek saat lokasi diambil.")
            return@rememberLauncherForActivityResult
        }
        skop.launch {
            mencariApel = true
            try {
                val titik = vm.cariTitikApel(qr.kode)
                titikApelQrState = TitikDinas(
                    id = titik.id,
                    nama = titik.nama,
                    latitude = titik.latitude,
                    longitude = titik.longitude,
                    radiusM = titik.radiusM,
                    isActive = titik.isActive,
                    kode = titik.kode
                )
                vm.pesanSukses("QR titik apel ${titik.nama} terbaca.")
            } catch (galat: ApiException) {
                if (galat.status == 0) {
                    apelKodeOffline = true
                    vm.pesanSukses("QR titik apel terbaca. Titik akan divalidasi server saat terhubung.")
                } else {
                    kodeQr = null
                    jenisQr = null
                    titikApelQrState = null
                    galatQr = galat.message ?: "QR titik apel tidak dapat diverifikasi."
                }
            } catch (galat: Exception) {
                kodeQr = null
                jenisQr = null
                titikApelQrState = null
                galatQr = galat.message ?: "QR titik apel tidak dapat diverifikasi."
            } finally {
                mencariApel = false
            }
        }
    }

    val mintaKameraScan = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { diberikan ->
        if (diberikan) {
            scanLauncher.launch(opsiScan)
        } else {
            vm.pesanGalat("Izin kamera diperlukan untuk memindai QR titik dinas")
        }
    }

    fun bukaScan() {
        if (punya(Manifest.permission.CAMERA)) {
            scanLauncher.launch(opsiScan)
        } else {
            mintaKameraScan.launch(Manifest.permission.CAMERA)
        }
    }

    fun prosesSelfie(berkas: File, hasilLiveness: HasilLiveness) {
        memprosesFoto = true
        galatFoto = null
        skop.launch {
            when (val hasil = Selfie.proses(konteksApp, berkas)) {
                is HasilSelfie.Berhasil -> {
                    fotoBase64 = hasil.base64
                    ukuranFotoKb = hasil.ukuranKb
                    liveness = hasilLiveness
                }

                is HasilSelfie.Gagal -> {
                    fotoBase64 = null
                    ukuranFotoKb = null
                    liveness = null
                    galatFoto = hasil.pesan
                    vm.pesanGalat(hasil.pesan)
                }
            }
            memprosesFoto = false
        }
    }

    val mintaKamera = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { diberikan ->
        if (diberikan) kameraSelfieTerbuka = true
        else vm.pesanGalat("Izin kamera diperlukan untuk mengambil selfie absensi")
    }

    fun resetKeBeranda() {
        vm.muatKonteksAbsensi()
        vm.muatAbsensiHariIni()
        status = null
        piketJenis = null
        jenis = "masuk"
        jadwalId = null
        checkout = false
        checkoutLuar = false
        lanjutStatus = "selesai"
        fotoBase64 = null
        liveness = null
        kameraSelfieTerbuka = false
        memprosesFoto = false
        galatFoto = null
        ukuranFotoKb = null
        kodeQr = null
        galatQr = null
        jenisQr = null
        titikApelQrState = null
        apelKodeOffline = false
        mencariApel = false
        halaman = HALAMAN_BERANDA
    }

    fun sesiMasukBerikutnya(k: KonteksAbsensi): KonteksStrong? =
        k.jadwalStrong.firstOrNull { it.bisaMasuk }

    fun sesiTerbuka(k: KonteksAbsensi): KonteksStrong? =
        k.jadwalStrong.firstOrNull { it.sudahMasuk && !it.sudahPulang }

    fun mulai() {
        vm.bersihkanPesan()
        kodeQr = null
        galatQr = null
        checkoutLuar = false
        lanjutStatus = "selesai"
        vm.muatKonteksAbsensi()
        val k = vm.konteksAbsensi
        if (k == null) {
            vm.pesanGalat("Konteks absensi belum tersedia. Periksa koneksi lalu coba lagi.")
            return
        }
        if (k.aksi == "selesai") {
            vm.pesanGalat("Absensi hari ini sudah lengkap.")
            return
        }
        if (k.aksi == "checkout") {
            checkout = true
            jenis = "pulang"
            status = k.statusTerkunci
            piketJenis = k.piketJenisTerkunci
            jadwalId = null
            kodeQr = null
            galatQr = null
            jenisQr = null
            titikApelQrState = null
            apelKodeOffline = false
            mencariApel = false
            halaman = if (k.statusTerkunci == "dinas_kantor") HALAMAN_SCAN else HALAMAN_LOKASI
            if (halaman == HALAMAN_LOKASI && lat == null) mintaAtauAmbilLokasi()
            return
        }

        if (k.strongTerbuka) {
            val baru = sesiMasukBerikutnya(k)
            val terbuka = sesiTerbuka(k)
            if (baru != null) {
                checkout = false
                jenis = "masuk"
                status = "ph"
                jadwalId = baru.jadwalPhId
                vm.pesanSukses(
                    "Check-in sesi ${labelSesi(baru)}. Sesi sebelumnya yang belum check-out ditandai tidak check-out."
                )
                halaman = HALAMAN_LOKASI
                if (lat == null) mintaAtauAmbilLokasi()
                return
            }
            if (terbuka != null) {
                checkout = true
                jenis = "pulang"
                status = "ph"
                jadwalId = terbuka.jadwalPhId
                halaman = HALAMAN_LOKASI
                if (lat == null) mintaAtauAmbilLokasi()
                return
            }
        }

        status = null
        piketJenis = null
        jenis = "masuk"
        jadwalId = null
        checkout = false
        halaman = HALAMAN_STATUS
    }

    fun pilihStatus(nilai: String) {
        if (!opsiAktif(nilai, vm.konteksAbsensi)) return
        kodeQr = null
        galatQr = null
        jenisQr = null
        titikApelQrState = null
        apelKodeOffline = false
        mencariApel = false
        checkout = false
        jenis = "masuk"
        piketJenis = null
        checkoutLuar = false
        lanjutStatus = "selesai"
        if (nilai == "piket") {
            status = "piket"
            jadwalId = null
            halaman = HALAMAN_PIKET
            return
        }
        status = nilai
        jadwalId = if (nilai == "ph") {
            vm.konteksAbsensi?.jadwalStrong?.firstOrNull { it.bisaMasuk }?.jadwalPhId
        } else {
            null
        }
        if (nilai == "ph" && jadwalId == null) {
            vm.pesanGalat("Tidak ada sesi strong point yang bisa check-in sekarang.")
            return
        }
        halaman = when {
            nilai == "dinas_kantor" -> HALAMAN_SCAN
            nilai in listOf("cuti", "izin", "sakit", "pendidikan", "lepas_dinas") -> HALAMAN_FOTO
            else -> HALAMAN_LOKASI
        }
        if (halaman == HALAMAN_LOKASI && lat == null) mintaAtauAmbilLokasi()
    }

    fun pilihPiket(nilai: String) {
        kodeQr = null
        galatQr = null
        jenisQr = null
        titikApelQrState = null
        apelKodeOffline = false
        mencariApel = false
        checkout = false
        jenis = "masuk"
        jadwalId = null
        checkoutLuar = false
        lanjutStatus = "selesai"
        if (nilai == "lepas_dinas") {
            status = "lepas_dinas"
            piketJenis = null
            halaman = HALAMAN_FOTO
            return
        }
        status = "piket"
        piketJenis = nilai
        halaman = HALAMAN_LOKASI
        if (lat == null) mintaAtauAmbilLokasi()
    }

    /** Check-out Dinas Kantor di luar kantor (tugas luar), tetap satu siklus DK. */
    fun checkoutDiLuarKantor() {
        if (!bisaCheckoutLuar) return
        vm.bersihkanPesan()
        kodeQr = null
        galatQr = null
        jenisQr = null
        titikApelQrState = null
        apelKodeOffline = false
        mencariApel = false
        checkout = true
        jenis = "pulang"
        status = "dinas_kantor"
        piketJenis = null
        jadwalId = null
        checkoutLuar = true
        lanjutStatus = "selesai"
        lat = null
        lng = null
        akurasi = null
        fotoBase64 = null
        liveness = null
        ukuranFotoKb = null
        galatFoto = null
        halaman = HALAMAN_LOKASI
        mintaAtauAmbilLokasi()
    }

    LaunchedEffect(Unit) {
        vm.muatAbsensiHariIni()
        vm.muatKonteksAbsensi()
    }

    LaunchedEffect(halaman) {
        if (halaman == HALAMAN_RIWAYAT) vm.muatRiwayatBulanIni()
    }

    LaunchedEffect(vm.riwayatDari, vm.riwayatSampai) {
        if (vm.riwayatDari.isNotBlank()) riwayatDari = vm.riwayatDari
        if (vm.riwayatSampai.isNotBlank()) riwayatSampai = vm.riwayatSampai
    }

    Column(
        Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        vm.galat?.let { KotakPesan(it, JenisPesan.Galat) }
        vm.pesan?.let { KotakPesan(it, JenisPesan.Sukses) }

        when (halaman) {
            HALAMAN_BERANDA -> {
                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(124.dp),
                    shape = RoundedCornerShape(18.dp),
                    color = Warna.Navy,
                    shadowElevation = 3.dp
                ) {
                    Column(
                        Modifier.fillMaxSize().padding(20.dp),
                        verticalArrangement = Arrangement.Center,
                        horizontalAlignment = Alignment.CenterHorizontally
                    ) {
                        Icon(
                            Icons.Filled.Place,
                            contentDescription = null,
                            tint = Color.White,
                            modifier = Modifier.size(38.dp)
                        )
                        Spacer(Modifier.height(6.dp))
                        Text(
                            "Absensi",
                            style = MaterialTheme.typography.headlineSmall,
                            color = Color.White
                        )
                        Text(
                            "Pilih status, ambil lokasi, lalu kirim",
                            style = MaterialTheme.typography.bodySmall,
                            color = Warna.NavySoft
                        )
                    }
                }

                Kartu {
                    JudulBagian("Status Absensi", ringkasanKonteks(vm.konteksAbsensi, muatKonteks))
                    vm.konteksAbsensi?.catatan?.let {
                        Spacer(Modifier.height(6.dp))
                        Text(it, style = MaterialTheme.typography.bodySmall, color = Warna.TeksLembut)
                    }
                    vm.konteksAbsensi?.let { k ->
                        if (k.adaJadwalStrong) {
                            Spacer(Modifier.height(8.dp))
                            k.jadwalStrong.forEach { sesi ->
                                BarisInfo(
                                    labelSesi(sesi),
                                    buildString {
                                        append(sesi.strongPointNama)
                                        when {
                                            sesi.sudahPulang -> append(" · selesai")
                                            sesi.sudahMasuk -> append(" · sudah check-in")
                                            sesi.bisaMasuk -> append(" · siap check-in")
                                            else -> append(" · di luar jendela")
                                        }
                                    }
                                )
                            }
                        }
                        Spacer(Modifier.height(10.dp))
                        when (k.aksi) {
                            "selesai" -> KotakPesan(
                                "Absensi hari ini sudah lengkap. Scan berikutnya baru dapat dilakukan besok.",
                                JenisPesan.Sukses
                            )

                            "checkout" -> {
                                TombolUtama("Check-out Sekarang", memuat = muatKonteks) { mulai() }
                                Text(
                                    "Check-out tidak perlu memilih status lagi.",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = Warna.TeksLembut,
                                    modifier = Modifier.padding(top = 6.dp)
                                )
                            }

                            else -> {
                                if (k.strongTerbuka && sesiMasukBerikutnya(k) == null) {
                                    KotakPesan(
                                        "Sesi strong point belum check-out. Check-out tidak perlu memilih status lagi.",
                                        JenisPesan.Info
                                    )
                                    Spacer(Modifier.height(8.dp))
                                    TombolUtama("Check-out Strong Point", memuat = muatKonteks) {
                                        mulai()
                                    }
                                } else {
                                    if (k.strongTerbuka && sesiMasukBerikutnya(k) != null) {
                                        KotakPesan(
                                            "Sesi strong point berikutnya sudah dibuka. Sesi sebelumnya yang belum check-out akan ditandai tidak check-out.",
                                            JenisPesan.Info
                                        )
                                        Spacer(Modifier.height(8.dp))
                                    }
                                    TombolUtama("Mulai Absensi", memuat = muatKonteks) { mulai() }
                                }
                            }
                        }
                    }
                    if (vm.konteksAbsensi == null && !muatKonteks) {
                        Text(
                            "Konteks absensi tidak dapat dimuat. Periksa koneksi lalu muat ulang.",
                            style = MaterialTheme.typography.bodySmall,
                            color = Warna.Merah
                        )
                        Spacer(Modifier.height(8.dp))
                        TombolKedua("Muat Ulang") { vm.muatKonteksAbsensi() }
                    }
                }

                Kartu {
                    val h = hariIni
                    val keterangan = when {
                        vm.memuatAbsensiHariIni && h == null -> "Memeriksa absensi hari ini…"
                        vm.absensiHariIniOffline -> "Tidak dapat memeriksa absensi hari ini (offline)"
                        h != null && h.masuk != null && h.pulang != null -> "Absensi hari ini sudah lengkap"
                        h?.masuk != null -> "Sudah absen masuk pukul ${h.masuk.jam}"
                        else -> "Belum ada absensi hari ini"
                    }
                    JudulBagian("Status Hari Ini", keterangan)
                    if (vm.absensiHariIniOffline) {
                        Spacer(Modifier.height(8.dp))
                        KotakPesan(
                            "Status tidak dapat diambil dari server. Absensi dapat disimpan offline dan dikirim otomatis.",
                            JenisPesan.Info
                        )
                    }
                }

                if (vm.antrean.isNotEmpty()) {
                    Kartu {
                        JudulBagian(
                            "Antrean Offline",
                            "${vm.antrean.size} absensi menunggu dikirim ke server"
                        )
                        Spacer(Modifier.height(8.dp))
                        TombolKedua(
                            teks = "Kirim Antrean Sekarang",
                            aktif = !vm.sedangMemproses,
                            onClick = { vm.sinkronkanSekarang() }
                        )
                    }
                }

                TombolKedua(
                    teks = "Riwayat Absensi",
                    onClick = {
                        vm.bersihkanPesan()
                        halaman = HALAMAN_RIWAYAT
                    }
                )
            }

            HALAMAN_STATUS -> {
                BarisKembali("Pilih Status Kehadiran") {
                    vm.bersihkanPesan()
                    halaman = HALAMAN_BERANDA
                }

                Kartu {
                    JudulBagian(
                        "Status Kehadiran",
                        "Pilih status sebelum mengambil lokasi dan foto"
                    )
                    Spacer(Modifier.height(8.dp))

                    STATUS_KEHADIRAN.chunked(2).forEach { baris ->
                        Row(
                            Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp)
                        ) {
                            baris.forEach { opsi ->
                                KartuStatus(
                                    opsi = opsi,
                                    terpilih = status == opsi.nilai,
                                    aktif = opsiAktif(opsi.nilai, vm.konteksAbsensi),
                                    alasan = alasanTidakAktif(opsi.nilai, vm.konteksAbsensi),
                                    modifier = Modifier.weight(1f)
                                ) {
                                    pilihStatus(opsi.nilai)
                                }
                            }
                            if (baris.size == 1) Spacer(Modifier.weight(1f))
                        }
                        Spacer(Modifier.height(8.dp))
                    }

                    if (vm.absensiHariIniOffline && vm.konteksAbsensi == null) {
                        Spacer(Modifier.height(4.dp))
                        KotakPesan(
                            "Server tidak terjangkau. Pilih status dan tentukan check-in/check-out secara manual.",
                            JenisPesan.Info
                        )
                        Spacer(Modifier.height(8.dp))
                        Row(
                            Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                if (checkout) "Mode check-out" else "Mode check-in",
                                style = MaterialTheme.typography.bodyMedium,
                                color = Warna.Teks
                            )
                            Switch(checked = checkout, onCheckedChange = { checkout = it })
                        }
                    }
                }
            }

            HALAMAN_LOKASI -> {
                BarisKembali("Validasi Lokasi (GPS)") {
                    vm.bersihkanPesan()
                    halaman = when {
                        perluScan -> HALAMAN_SCAN
                        checkout || vm.konteksAbsensi?.aksi == "checkout" -> HALAMAN_BERANDA
                        status == "piket" -> HALAMAN_PIKET
                        else -> HALAMAN_STATUS
                    }
                }

                Kartu {
                    PetaAbsensi(
                        latitude = lat,
                        longitude = lng,
                        akurasiM = akurasi,
                        titik = titikPeta,
                        modifier = Modifier.fillMaxWidth()
                    )

                    if (mengambilLokasi) {
                        Spacer(Modifier.height(8.dp))
                        Row(
                            Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            CircularProgressIndicator(
                                modifier = Modifier.size(18.dp),
                                strokeWidth = 2.dp,
                                color = Warna.Navy
                            )
                            Spacer(Modifier.width(8.dp))
                            Text(
                                "Mengambil lokasi…",
                                style = MaterialTheme.typography.bodySmall,
                                color = Warna.TeksLembut
                            )
                        }
                    }

                    galatQr?.let {
                        Spacer(Modifier.height(8.dp))
                        KotakPesan(it, JenisPesan.Galat)
                    }
                    Spacer(Modifier.height(8.dp))
                    TombolKedua(
                        teks = if (lat == null) "Ambil Lokasi" else "Perbarui Lokasi",
                        aktif = !mengambilLokasi,
                        onClick = { mintaAtauAmbilLokasi() }
                    )
                }

                if (lat != null) {
                    val warna = when {
                        !butuhRadius -> Warna.Biru
                        dalamRadius -> Warna.Hijau
                        vm.absensiHariIniOffline -> Warna.Kuning
                        else -> Warna.Merah
                    }
                    Surface(
                        shape = RoundedCornerShape(14.dp),
                        color = warna.copy(alpha = 0.08f),
                        border = BorderStroke(1.dp, warna.copy(alpha = 0.35f)),
                        modifier = Modifier.fillMaxWidth()
                    ) {
                        Column(Modifier.padding(14.dp)) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Icon(
                                    if (!butuhRadius || dalamRadius) {
                                        Icons.Filled.CheckCircle
                                    } else {
                                        Icons.Filled.Warning
                                    },
                                    contentDescription = null,
                                    tint = warna,
                                    modifier = Modifier.size(24.dp)
                                )
                                Spacer(Modifier.width(8.dp))
                                Text(
                                    when {
                                        checkoutLuar -> "Lokasi Tugas Luar Tercatat"
                                        !butuhRadius -> "Lokasi Tercatat"
                                        dalamRadius -> "Lokasi Terverifikasi"
                                        vm.absensiHariIniOffline -> "Lokasi Belum Terverifikasi"
                                        else -> "Di Luar Radius"
                                    },
                                    style = MaterialTheme.typography.titleMedium,
                                    color = warna,
                                    fontWeight = FontWeight.Bold
                                )
                            }
                            Spacer(Modifier.height(4.dp))
                            Text(
                                when {
                                    checkoutLuar ->
                                        "Check-out di luar kantor (tugas luar): lokasi dicatat tanpa kewajiban di dalam radius kantor."

                                    !butuhRadius ->
                                        "Status ini tidak mewajibkan absensi di dalam radius kantor."

                                    dalamRadius ->
                                        "Anda berada dalam radius ${radiusTampil ?: 20} meter dari ${namaTitik ?: "titik absensi"}."

                                    vm.absensiHariIniOffline ->
                                        "Lokasi belum dapat diverifikasi karena server tidak terjangkau."

                                    else ->
                                        "Absensi wajib di dalam radius ${namaTitik ?: "titik absensi"}. Dekati lokasi lalu perbarui."
                                },
                                style = MaterialTheme.typography.bodySmall,
                                color = Warna.TeksLembut
                            )
                            Spacer(Modifier.height(8.dp))
                            BarisInfo(
                                "Status",
                                if (checkout) {
                                    "Check-out ${labelStatusKehadiran(status ?: "-", piketJenis)}"
                                } else {
                                    "Check-in ${labelStatusKehadiran(status ?: "-", piketJenis)}"
                                }
                            )
                            if (status == "ph" && sesiTerpilih != null) {
                                BarisInfo("Sesi", labelSesi(sesiTerpilih))
                            }
                            if (perluScan) {
                                BarisInfo("QR Titik", kodeQr ?: "Belum dipindai")
                                if (titikApelQr != null) {
                                    BarisInfo("Titik Apel", titikApelQr.nama)
                                }
                            }
                            BarisInfo(
                                "Koordinat Anda",
                                if (lat != null && lng != null) {
                                    String.format(Locale.US, "%.6f, %.6f", lat, lng)
                                } else {
                                    "-"
                                }
                            )
                            BarisInfo(
                                "Jarak",
                                jarakTampil?.let { String.format(Locale.US, "%.0f meter", it) }
                                    ?: "Menghitung…"
                            )
                            BarisInfo(
                                "Akurasi GPS",
                                akurasi?.let { String.format(Locale.US, "± %.0f meter", it) } ?: "-"
                            )
                        }
                    }

                    if (mock) {
                        KotakPesan(
                            "Terdeteksi lokasi tiruan (mock). Absensi dapat ditolak server atau ditandai untuk verifikasi atasan.",
                            JenisPesan.Galat
                        )
                    } else if (aplikasiMock != null) {
                        KotakPesan(
                            "Aplikasi lokasi tiruan terpilih: $aplikasiMock. Pastikan aplikasi tersebut tidak aktif; lokasi asli tetap dapat dikirim.",
                            JenisPesan.Info
                        )
                    } else if (devOptions) {
                        KotakPesan(
                            "Developer Options aktif. Selama tidak memakai aplikasi lokasi tiruan, absensi dengan GPS asli tetap dapat dikirim.",
                            JenisPesan.Info
                        )
                    }
                    if (perluScan && kodeQr != null && jenisQr == "titik" && !qrValid && daftarKodeQr.isNotEmpty()) {
                        Spacer(Modifier.height(8.dp))
                        KotakPesan(
                            "QR yang dipindai bukan untuk titik dinas terdekat. Kembali lalu pindai QR yang terpasang di titik ini.",
                            JenisPesan.Galat
                        )
                    }
                } else {
                    KotakPesan(
                        "Ambil lokasi terlebih dahulu untuk melanjutkan absensi.",
                        JenisPesan.Info
                    )
                }

                val bolehLanjut = !mengambilLokasi &&
                        (lat != null || !butuhLokasi) &&
                        (!butuhRadius || dalamRadius || vm.absensiHariIniOffline) &&
                        (!perluScan || qrValid) &&
                        !(status == "ph" && jadwalId == null)
                if (bisaCheckoutLuar) {
                    Kartu {
                        JudulBagian(
                            "Check-out di Luar Kantor?",
                            "Tugas luar tanpa scan QR dan tanpa radius"
                        )
                        Text(
                            "Jika Anda sudah meninggalkan kantor untuk tugas luar dan tidak dapat kembali ke kantor, check-out dapat dilakukan di luar radius tanpa scan QR. Status tetap Dinas Kantor.",
                            style = MaterialTheme.typography.bodySmall,
                            color = Warna.TeksLembut,
                            modifier = Modifier.padding(top = 6.dp)
                        )
                        Spacer(Modifier.height(8.dp))
                        TombolKedua(teks = "Check-out di Luar Kantor") { checkoutDiLuarKantor() }
                    }
                }

                TombolUtama(
                    teks = "Lanjut ke Selfie",
                    aktif = bolehLanjut,
                    onClick = {
                        halaman = HALAMAN_FOTO
                    }
                )
            }

            HALAMAN_SCAN -> {
                BarisKembali(if (checkout) "Scan QR Check-out" else "Scan QR Check-in") {
                    vm.bersihkanPesan()
                    halaman = if (checkout) HALAMAN_BERANDA else HALAMAN_STATUS
                }

                Kartu {
                    JudulBagian(
                        if (checkout) "Scan QR Titik Dinas" else "Scan QR Titik Dinas / Apel",
                        "Scan hanya untuk status Dinas Kantor"
                    )
                    Spacer(Modifier.height(8.dp))
                    Text(
                        if (checkout) {
                            "Pindai QR yang terpasang di titik dinas. Check-out tidak dapat memakai QR titik apel."
                        } else {
                            "Pindai QR titik dinas, atau QR titik apel bila Anda melaksanakan apel. Lokasi GPS diambil setelah QR terbaca."
                        },
                        style = MaterialTheme.typography.bodySmall,
                        color = Warna.TeksLembut
                    )
                    Spacer(Modifier.height(8.dp))
                    BarisInfo("Kode QR", kodeQr ?: "Belum dipindai")
                    if (titikApelQr != null) {
                        BarisInfo("Titik Apel", titikApelQr.nama)
                        BarisInfo("Radius Apel", "${titikApelQr.radiusM} meter")
                    } else if (apelKodeOffline) {
                        BarisInfo("Titik Apel", "Terverifikasi saat terhubung")
                    }
                    if (titikQrCocok != null) {
                        BarisInfo("Titik QR", titikQrCocok.nama)
                    }
                    if (kodeQr != null && jenisQr == "titik" && daftarKodeQr.isEmpty()) {
                        Spacer(Modifier.height(8.dp))
                        KotakPesan(
                            "Daftar kode titik belum tersedia. QR akan divalidasi server saat absensi terkirim.",
                            JenisPesan.Info
                        )
                    }
                    galatQr?.let {
                        Spacer(Modifier.height(8.dp))
                        KotakPesan(it, JenisPesan.Galat)
                    }
                    Spacer(Modifier.height(8.dp))
                    TombolKedua(
                        teks = if (kodeQr == null) "Buka Kamera Scan" else "Scan Ulang",
                        aktif = !mencariApel,
                        onClick = { bukaScan() }
                    )
                    if (mencariApel) {
                        Spacer(Modifier.height(8.dp))
                        KotakPesan("Memeriksa QR titik apel…", JenisPesan.Info)
                    }
                    if (kodeQr == null && !mencariApel) {
                        Spacer(Modifier.height(8.dp))
                        KotakPesan(
                            "Scan QR terlebih dahulu untuk melanjutkan.",
                            JenisPesan.Info
                        )
                    }
                }

                if (bisaCheckoutLuar) {
                    Kartu {
                        JudulBagian(
                            "Check-out di Luar Kantor?",
                            "Tugas luar tanpa scan QR dan tanpa radius"
                        )
                        Text(
                            "Jika Anda sudah meninggalkan kantor untuk tugas luar dan tidak dapat kembali ke kantor, check-out dapat dilakukan di luar radius tanpa scan QR. Status tetap Dinas Kantor.",
                            style = MaterialTheme.typography.bodySmall,
                            color = Warna.TeksLembut,
                            modifier = Modifier.padding(top = 6.dp)
                        )
                        Spacer(Modifier.height(8.dp))
                        TombolKedua(teks = "Check-out di Luar Kantor") { checkoutDiLuarKantor() }
                    }
                }

                TombolUtama(
                    teks = "Lanjut ke Lokasi",
                    aktif = kodeQr != null && !mencariApel,
                    onClick = {
                        halaman = HALAMAN_LOKASI
                        if (lat == null) mintaAtauAmbilLokasi()
                    }
                )
            }

            HALAMAN_FOTO -> {
                BarisKembali("Selfie & Kirim") {
                    vm.bersihkanPesan()
                    halaman = if (butuhLokasi) HALAMAN_LOKASI else HALAMAN_STATUS
                }

                Kartu {
                    JudulBagian(
                        if (checkout) "Konfirmasi Check-out" else "Konfirmasi Check-in",
                        "Periksa data sebelum mengirim"
                    )
                    Spacer(Modifier.height(8.dp))
                    BarisInfo("Aksi", if (checkout) "Check-out" else "Check-in")
                    if (checkoutLuar) {
                        BarisInfo("Mode", "Check-out di luar kantor (tugas luar)")
                    }
                    BarisInfo("Status", labelStatusKehadiran(status ?: "-", piketJenis))
                    BarisInfo(
                        "Liveness",
                        when {
                            liveness?.lulus == true -> "Terverifikasi (kedip + tengok)"
                            liveness != null -> "Gagal"
                            else -> "-"
                        }
                    )
                    if (status == "ph" && sesiTerpilih != null) {
                        BarisInfo("Sesi", labelSesi(sesiTerpilih))
                        BarisInfo("Titik", titikStrongTerdekat?.nama ?: sesiTerpilih.strongPointNama)
                    } else if (namaTitik != null) {
                        BarisInfo("Titik", namaTitik)
                    }
                    if (perluScan) {
                        BarisInfo("QR Titik", kodeQr ?: "Belum dipindai")
                        if (titikApelQr != null) {
                            BarisInfo("Titik Apel", titikApelQr.nama)
                        }
                    }
                    BarisInfo(
                        "Lokasi",
                        if (lat != null && lng != null) {
                            String.format(Locale.US, "%.6f, %.6f", lat, lng)
                        } else {
                            "Tidak dilampirkan"
                        }
                    )
                }

                if (pilihanLanjutPh) {
                    Kartu {
                        JudulBagian(
                            "Lanjutan setelah Strong Point",
                            "Pilih kegiatan setelah check-out strong point pagi"
                        )
                        Spacer(Modifier.height(8.dp))
                        OPSI_LANJUT_PH.forEach { opsi ->
                            val terpilih = lanjutStatus == opsi.nilai
                            Surface(
                                shape = RoundedCornerShape(14.dp),
                                color = if (terpilih) Warna.NavySoft else Color.White,
                                border = BorderStroke(
                                    if (terpilih) 2.dp else 1.dp,
                                    if (terpilih) Warna.Navy else Color(0xFFE2E8F0)
                                ),
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(bottom = 8.dp)
                                    .clickable { lanjutStatus = opsi.nilai }
                            ) {
                                Column(Modifier.padding(12.dp)) {
                                    Text(
                                        opsi.label,
                                        style = MaterialTheme.typography.titleSmall,
                                        color = Warna.Teks
                                    )
                                    Text(
                                        opsi.keterangan,
                                        style = MaterialTheme.typography.bodySmall,
                                        color = Warna.TeksLembut
                                    )
                                }
                            }
                        }
                    }
                }

                Kartu {
                    JudulBagian(
                        "Selfie Wajib",
                        if (wajibSelfie) {
                            "Wajah diperiksa di perangkat, foto diperkecil otomatis"
                        } else {
                            "Tidak wajib untuk status Cuti/Izin/Sakit"
                        }
                    )
                    Spacer(Modifier.height(8.dp))
                    val pratinjauSelfie = remember(fotoBase64) { bitmapDariBase64(fotoBase64) }
                    if (pratinjauSelfie != null) {
                        Image(
                            bitmap = pratinjauSelfie,
                            contentDescription = "Pratinjau selfie",
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(220.dp)
                                .background(Warna.NavySoft, RoundedCornerShape(12.dp)),
                            contentScale = ContentScale.Crop
                        )
                        Spacer(Modifier.height(8.dp))
                    }
                    Text(
                        when {
                            memprosesFoto -> "Memeriksa wajah…"
                            fotoBase64 != null -> "Selfie siap diunggah (±${ukuranFotoKb ?: 0} KB)."
                            else -> "Belum ada selfie."
                        },
                        style = MaterialTheme.typography.bodySmall,
                        color = if (fotoBase64 != null) Warna.Hijau else Warna.TeksLembut
                    )
                    galatFoto?.let {
                        Spacer(Modifier.height(8.dp))
                        KotakPesan(it, JenisPesan.Galat)
                    }
                    Spacer(Modifier.height(8.dp))
                    TombolKedua(
                        teks = when {
                            memprosesFoto -> "Memeriksa Wajah…"
                            fotoBase64 == null -> "Ambil Selfie"
                            else -> "Ganti Selfie"
                        },
                        aktif = !memprosesFoto,
                        onClick = {
                            if (punya(Manifest.permission.CAMERA)) kameraSelfieTerbuka = true
                            else mintaKamera.launch(Manifest.permission.CAMERA)
                        }
                    )
                    Spacer(Modifier.height(8.dp))
                    KotakPesan(
                        if (wajibSelfie) {
                            "Selfie wajib untuk Dinas Kantor, Dinas Luar, Piket, Operasi, PH, Pendidikan, dan Lepas Dinas. " +
                                    "Kamera depan terbuka otomatis; tombol foto aktif setelah wajah terdeteksi."
                        } else {
                            "Selfie opsional. Kamera depan terbuka otomatis; tombol foto aktif setelah wajah terdeteksi."
                        },
                        JenisPesan.Info
                    )
                }

                if (vm.absensiHariIniOffline && vm.konteksAbsensi == null) {
                    Kartu {
                        Row(
                            Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Column(Modifier.weight(1f)) {
                                Text(
                                    "Mode offline",
                                    style = MaterialTheme.typography.titleMedium,
                                    color = Warna.Teks
                                )
                                Text(
                                    "Absensi disimpan di perangkat lalu dikirim otomatis",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = Warna.TeksLembut
                                )
                            }
                            Switch(checked = offline, onCheckedChange = { offline = it })
                        }
                    }
                }

                val bolehKirim = status != null &&
                        (checkout || status != "ph" || jadwalId != null) &&
                        (lat != null || !butuhLokasi) &&
                        (!butuhRadius || dalamRadius || vm.absensiHariIniOffline) &&
                        (!perluScan || qrValid) &&
                        (!wajibSelfie || fotoBase64 != null) &&
                        !memprosesFoto &&
                        !vm.sedangMemproses

                TombolUtama(
                    teks = if (offline) "Simpan Absensi (Offline)" else "Kirim Absensi",
                    memuat = vm.sedangMemproses,
                    aktif = bolehKirim,
                    onClick = {
                        val finalStatus = status ?: return@TombolUtama
                        val finalJenis = if (checkout) "pulang" else "masuk"
                        if (finalStatus == "ph") {
                            val idJadwal = jadwalId
                            if (idJadwal == null) {
                                vm.pesanGalat("Sesi strong point tidak ditemukan.")
                                return@TombolUtama
                            }
                            vm.kirimAbsensiPh(
                                clientUuid = UUID.randomUUID().toString(),
                                jadwalId = idJadwal,
                                jenis = finalJenis,
                                capturedAt = Instant.now().toString(),
                                latitude = lat,
                                longitude = lng,
                                akurasi = akurasi,
                                mock = mock,
                                fotoBase64 = fotoBase64,
                                offline = false,
                                lanjutStatus = if (checkout && status == "ph") {
                                    lanjutStatus.takeIf { it != "selesai" }
                                } else {
                                    null
                                },
                                liveness = liveness
                            ) { sukses, info ->
                                if (sukses) {
                                    vm.pesanSukses(info)
                                    resetKeBeranda()
                                } else {
                                    vm.pesanGalat(info)
                                }
                            }
                        } else {
                            vm.kirimAbsensi(
                                jenis = finalJenis,
                                statusKehadiran = finalStatus,
                                piketJenis = if (finalStatus == "piket") piketJenis else null,
                                latitude = lat,
                                longitude = lng,
                                akurasi = akurasi,
                                mock = mock,
                                fotoBase64 = fotoBase64,
                                kodeTitik = if (jenisQr == "apel") null else kodeQr,
                                kodeApel = if (jenisQr == "apel") kodeQr else null,
                                checkoutLuar = checkoutLuar,
                                offline = offline,
                                liveness = liveness
                            ) { info ->
                                val pesanAkhir = if (checkoutLuar) {
                                    if (offline) {
                                        "Check-out di luar kantor disimpan di perangkat dan akan dikirim otomatis."
                                    } else {
                                        "Check-out di luar kantor tercatat. Terima kasih telah melaksanakan tugas hari ini."
                                    }
                                } else {
                                    info
                                }
                                vm.pesanSukses(pesanAkhir)
                                resetKeBeranda()
                            }
                        }
                    }
                )
            }

            HALAMAN_PIKET -> {
                BarisKembali("Pilih Jenis Piket") {
                    vm.bersihkanPesan()
                    halaman = HALAMAN_STATUS
                }

                Kartu {
                    JudulBagian(
                        "Jenis Piket",
                        "Pilih durasi piket, piket bebas, atau lepas dinas"
                    )
                    Spacer(Modifier.height(8.dp))
                    OPSI_PIKET.forEach { opsi ->
                        Surface(
                            shape = RoundedCornerShape(14.dp),
                            color = Color.White,
                            border = BorderStroke(1.dp, Color(0xFFE2E8F0)),
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(bottom = 8.dp)
                                .clickable { pilihPiket(opsi.nilai) }
                        ) {
                            Column(Modifier.padding(12.dp)) {
                                Text(
                                    opsi.label,
                                    style = MaterialTheme.typography.titleMedium,
                                    color = Warna.Teks,
                                    fontWeight = FontWeight.Bold
                                )
                                Text(
                                    opsi.keterangan,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = Warna.TeksLembut
                                )
                            }
                        }
                    }
                }
            }

            else -> {
                BarisKembali("Riwayat Absensi") {
                    vm.bersihkanPesan()
                    halaman = HALAMAN_BERANDA
                }

                Kartu {
                    JudulBagian("Filter Tanggal", "Default tanggal 1 sampai akhir bulan berjalan")
                    Spacer(Modifier.height(8.dp))
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        FieldTanggal(
                            label = "Dari",
                            nilai = riwayatDari,
                            modifier = Modifier.weight(1f),
                            onPilih = { riwayatDari = it }
                        )
                        FieldTanggal(
                            label = "Sampai",
                            nilai = riwayatSampai,
                            modifier = Modifier.weight(1f),
                            onPilih = { riwayatSampai = it }
                        )
                    }
                    val rentangValid = runCatching {
                        LocalDate.parse(riwayatDari) <= LocalDate.parse(riwayatSampai)
                    }.getOrDefault(false)
                    if (!rentangValid) {
                        Spacer(Modifier.height(6.dp))
                        Text(
                            "Tanggal mulai harus sebelum atau sama dengan tanggal selesai.",
                            style = MaterialTheme.typography.bodySmall,
                            color = Warna.Merah
                        )
                    }
                    Spacer(Modifier.height(8.dp))
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        TombolKedua(
                            teks = "Bulan Ini",
                            modifier = Modifier.weight(1f),
                            aktif = !vm.sedangMemproses,
                            onClick = {
                                val acuan = runCatching {
                                    LocalDate.parse(
                                        vm.konteksAbsensi?.tanggal
                                            ?: vm.absensiHariIni?.tanggal
                                            ?: ""
                                    )
                                }.getOrNull() ?: LocalDate.now()
                                riwayatDari = acuan.withDayOfMonth(1).toString()
                                riwayatSampai = acuan.withDayOfMonth(acuan.lengthOfMonth()).toString()
                                vm.muatRiwayat(riwayatDari, riwayatSampai)
                            }
                        )
                        TombolKedua(
                            teks = "Tampilkan",
                            modifier = Modifier.weight(1f),
                            aktif = rentangValid && !vm.sedangMemproses,
                            onClick = { vm.muatRiwayat(riwayatDari, riwayatSampai) }
                        )
                    }
                }

                Kartu {
                    val barisRiwayat = remember(
                        vm.riwayat,
                        vm.jadwalPhRiwayat,
                        vm.absensiPhRiwayat
                    ) {
                        riwayatHarian(vm.riwayat, vm.jadwalPhRiwayat, vm.absensiPhRiwayat)
                    }
                    val labelRentang = if (
                        vm.riwayatDari.isNotBlank() && vm.riwayatSampai.isNotBlank()
                    ) {
                        rentangIndo(vm.riwayatDari, vm.riwayatSampai)
                    } else {
                        "Bulan Ini"
                    }
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Column(Modifier.weight(1f)) {
                            Text(
                                labelRentang,
                                style = MaterialTheme.typography.titleMedium,
                                color = Warna.Teks
                            )
                            Text(
                                "${barisRiwayat.size} tanggal",
                                style = MaterialTheme.typography.bodySmall,
                                color = Warna.TeksLembut
                            )
                        }
                        TextButton(
                            onClick = {
                                if (
                                    vm.riwayatDari.isNotBlank() &&
                                    vm.riwayatSampai.isNotBlank()
                                ) {
                                    vm.muatRiwayat(vm.riwayatDari, vm.riwayatSampai)
                                } else {
                                    vm.muatRiwayatBulanIni()
                                }
                            }
                        ) {
                            Text("Muat ulang", color = Warna.Navy)
                        }
                    }
                    Spacer(Modifier.height(6.dp))

                    if (barisRiwayat.isEmpty()) {
                        LayarKosong(
                            "Belum ada absensi atau jadwal strong point pada rentang tanggal ini."
                        )
                    } else {
                        barisRiwayat.forEachIndexed { indeks, item ->
                            Column(
                                Modifier.fillMaxWidth().padding(vertical = 9.dp),
                                verticalArrangement = Arrangement.spacedBy(3.dp)
                            ) {
                                Text(
                                    tanggalIndo(item.tanggal),
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = Warna.Teks,
                                    fontWeight = FontWeight.Medium
                                )
                                item.status.forEach { status ->
                                    Text(
                                        status.label,
                                        style = MaterialTheme.typography.bodySmall,
                                        color = Warna.TeksLembut
                                    )
                                    if (status.masuk.isNotEmpty() || status.pulang.isNotEmpty()) {
                                        Text(
                                            buildString {
                                                append("Check-in: ")
                                                append(status.masuk.joinToString(", ").ifEmpty { "-" })
                                                append("   ·   Check-out: ")
                                                append(status.pulang.joinToString(", ").ifEmpty { "-" })
                                            },
                                            style = MaterialTheme.typography.bodySmall,
                                            color = Warna.Teks
                                        )
                                    }
                                }
                                item.strong.forEach { sesi ->
                                    Text(
                                        buildString {
                                            append("Strong Point ${sesi.sesi} ${sesi.jadwal}")
                                            append(" · ${sesi.titik}")
                                            append(" · ")
                                            append(
                                                when {
                                                    sesi.masuk == null -> "belum absen"
                                                    sesi.pulang == null ->
                                                        "${sesi.masuk} → belum check-out"

                                                    else -> "${sesi.masuk} → ${sesi.pulang}"
                                                }
                                            )
                                        },
                                        style = MaterialTheme.typography.bodySmall,
                                        color = if (sesi.masuk != null) Warna.Hijau else Warna.TeksLembut
                                    )
                                }
                                if (indeks < barisRiwayat.lastIndex) {
                                    Spacer(Modifier.height(2.dp))
                                    Box(
                                        Modifier
                                            .fillMaxWidth()
                                            .height(1.dp)
                                            .background(Color(0xFFE2E8F0))
                                    )
                                }
                            }
                        }
                    }
                }

                if (vm.antrean.isNotEmpty()) {
                    Kartu {
                        JudulBagian(
                            "Antrean Offline",
                            "${vm.antrean.size} absensi menunggu dikirim"
                        )
                        Spacer(Modifier.height(8.dp))
                        TombolKedua(
                            teks = "Kirim Antrean Sekarang",
                            aktif = !vm.sedangMemproses,
                            onClick = { vm.sinkronkanSekarang() }
                        )
                    }
                }
            }
        }
    }

    if (kameraSelfieTerbuka) {
        Dialog(
            onDismissRequest = { if (!memprosesFoto) kameraSelfieTerbuka = false },
            properties = DialogProperties(
                usePlatformDefaultWidth = false,
                decorFitsSystemWindows = false
            )
        ) {
            KameraSelfieScreen(
                onBatal = { kameraSelfieTerbuka = false },
                onHasil = { berkas, hasilLiveness ->
                    kameraSelfieTerbuka = false
                    prosesSelfie(berkas, hasilLiveness)
                }
            )
        }
    }
}

private fun rentangIndo(dari: String, sampai: String): String =
    "${tanggalIndo(dari)} – ${tanggalIndo(sampai)}"

private fun riwayatHarian(
    riwayat: List<Absensi>,
    jadwalPh: List<JadwalPhSaya>,
    absensiPh: List<AbsensiPh>
): List<BarisRiwayatHarian> {
    val absensiPerTanggal = riwayat.distinctBy { it.id }.groupBy { it.tanggal }
    val jadwalUnik = jadwalPh.distinctBy { it.id }
    val jadwalPerTanggal = jadwalUnik.groupBy { it.tanggal }
    val jadwalById = jadwalUnik.associateBy { it.id }
    val absensiPhPerJadwal = absensiPh.distinctBy { it.id }.groupBy { it.jadwalPhId }
    val semuaTanggal = sortedSetOf<String>()
    semuaTanggal.addAll(absensiPerTanggal.keys)
    semuaTanggal.addAll(jadwalPerTanggal.keys)
    for (catatan in absensiPh) {
        jadwalById[catatan.jadwalPhId]?.let { semuaTanggal.add(it.tanggal) }
    }

    return semuaTanggal.sortedDescending().map { tanggal ->
        val catatan = absensiPerTanggal[tanggal].orEmpty()
        val jadwal = jadwalPerTanggal[tanggal].orEmpty()
        val adaStrong = jadwal.isNotEmpty()
        // Cermin absensi strong point tidak diulang sebagai absensi kantor.
        val utama = catatan.filter { !adaStrong || it.statusKehadiran != "ph" }
        val status = utama
            .groupBy { it.statusKehadiran to it.piketJenis }
            .map { (kunci, daftar) ->
                val kode = kunci.first
                val piket = kunci.second
                StatusRiwayat(
                    label = if (daftar.any { it.viaApel }) {
                        "Dinas Kantor (Apel)"
                    } else {
                        labelStatusKehadiran(kode, piket)
                    },
                    masuk = daftar.filter { it.jenis == "masuk" }.map { it.jam }.distinct().sorted(),
                    pulang = daftar.filter { it.jenis == "pulang" }.map { it.jam }.distinct().sorted()
                )
            }
            .toMutableList()
        if (adaStrong) status.add(StatusRiwayat("PH / Strong Point", emptyList(), emptyList()))
        val strong = jadwal
            .sortedWith(compareBy<JadwalPhSaya>({ it.jamMulai }, { it.sesi.orEmpty() }))
            .map { item ->
                val sesi = absensiPhPerJadwal[item.id].orEmpty()
                SesiStrongRiwayat(
                    sesi = when (item.sesi) {
                        "pagi" -> "Pagi"
                        "sore" -> "Sore"
                        else -> "Sesi"
                    },
                    jadwal = "${item.jamMulai}–${item.jamSelesai}",
                    titik = sesi.firstNotNullOfOrNull {
                        it.strongPointNama.takeIf { nama -> nama.isNotBlank() }
                    } ?: item.strongPointNama,
                    masuk = sesi.filter { it.jenis == "masuk" }.minByOrNull { it.jam }?.jam,
                    pulang = sesi.filter { it.jenis == "pulang" }.maxByOrNull { it.jam }?.jam
                )
            }
        BarisRiwayatHarian(
            tanggal = tanggal,
            status = status,
            strong = strong
        )
    }
}

private fun ringkasanKonteks(konteks: KonteksAbsensi?, memuat: Boolean): String = when {
    memuat && konteks == null -> "Memeriksa status absensi…"
    konteks == null -> "Konteks absensi tidak tersedia"
    konteks.aksi == "selesai" -> "Absensi hari ini sudah lengkap"
    konteks.aksi == "checkout" -> "Siap check-out ${
        labelStatusKehadiran(
            konteks.statusTerkunci ?: "-",
            konteks.piketJenisTerkunci
        )
    }"

    konteks.strongTerbuka && konteks.jadwalStrong.any { it.bisaMasuk } ->
        "Sesi strong point berikutnya siap check-in"

    konteks.strongTerbuka -> "Sesi strong point belum check-out"
    konteks.adaJadwalStrongPagi -> "Hari ini ada jadwal strong point pagi"
    konteks.adaJadwalStrong -> "Ada jadwal strong point sore; Dinas Kantor/Apel tetap bisa pagi"
    else -> "Siap check-in"
}

private fun opsiAktif(nilai: String, konteks: KonteksAbsensi?): Boolean {
    if (konteks == null) return nilai != "ph" && nilai != "pendidikan"
    if (konteks.aksi == "selesai") return false
    return when (nilai) {
        "dinas_kantor" -> !konteks.adaJadwalStrongPagi && dalamJamKantor(konteks)
        "ph" -> konteks.jadwalStrong.any { it.bisaMasuk }
        "pendidikan" -> konteks.bolehPendidikan
        else -> true
    }
}

private fun alasanTidakAktif(nilai: String, konteks: KonteksAbsensi?): String? {
    if (konteks == null) {
        return when (nilai) {
            "ph" -> "Butuh koneksi ke server"
            "pendidikan" -> "Butuh koneksi ke server"
            else -> null
        }
    }
    if (konteks.aksi == "selesai") return "Absensi hari ini sudah lengkap"
    return when (nilai) {
        "dinas_kantor" -> when {
            konteks.adaJadwalStrongPagi -> "Hari ini wajib strong point pagi"
            !dalamJamKantor(konteks) -> "Di luar jam ${konteks.bukaKantor}–${konteks.tutupKantor}"
            else -> null
        }

        "ph" -> if (konteks.jadwalStrong.any { it.bisaMasuk }) null else "Belum ada sesi yang dibuka"
        "pendidikan" -> if (konteks.bolehPendidikan) null else "Hanya untuk personel yang ditandai admin sedang pendidikan"
        else -> null
    }
}

private fun dalamJamKantor(konteks: KonteksAbsensi): Boolean =
    konteks.jam >= konteks.bukaKantor && konteks.jam <= konteks.tutupKantor

private fun titikUntukPeta(
    vm: KinerjaViewModel,
    status: String?,
    sesi: KonteksStrong?,
    titikStrong: TitikPenempatan?,
    apel: TitikDinas?
): TitikDinas? {
    if (status == "dinas_kantor" && apel != null) return apel
    if (status == "ph" && sesi != null) {
        return TitikDinas(
            id = titikStrong?.id ?: sesi.jadwalPhId,
            nama = titikStrong?.nama ?: sesi.strongPointNama,
            jenis = "kantor",
            latitude = titikStrong?.latitude ?: sesi.latitude,
            longitude = titikStrong?.longitude ?: sesi.longitude,
            radiusM = titikStrong?.radiusM ?: sesi.radiusM
        )
    }
    return vm.titikTerdekat?.titik?.minByOrNull { it.jarakM ?: Double.MAX_VALUE }
}

private fun labelSesi(sesi: KonteksStrong): String {
    val nama = when (sesi.sesi) {
        "sore" -> "Sore"
        "pagi" -> "Pagi"
        else -> "Sesi"
    }
    return "$nama ${sesi.jamMulai}–${sesi.jamSelesai}"
}

private fun jarakMeter(lat1: Double, lng1: Double, lat2: Double, lng2: Double): Double {
    val hasil = FloatArray(1)
    Location.distanceBetween(lat1, lng1, lat2, lng2, hasil)
    return hasil[0].toDouble()
}

@Composable
private fun BarisKembali(judul: String, onKembali: () -> Unit) {
    Row(
        Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically
    ) {
        TextButton(onClick = onKembali) {
            Text("‹ Kembali", color = Warna.Navy)
        }
        Spacer(Modifier.width(4.dp))
        Text(
            judul,
            style = MaterialTheme.typography.titleMedium,
            color = Warna.Teks
        )
    }
}

@Composable
private fun KartuStatus(
    opsi: OpsiStatus,
    terpilih: Boolean,
    aktif: Boolean,
    alasan: String?,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    val warna = when {
        terpilih -> Warna.Hijau
        !aktif -> Warna.TeksLembut
        else -> Warna.TeksLembut
    }
    Surface(
        modifier = modifier.clickable(enabled = aktif) { onClick() },
        shape = RoundedCornerShape(12.dp),
        color = when {
            terpilih -> Warna.Hijau.copy(alpha = 0.08f)
            !aktif -> Color(0xFFF1F5F9)
            else -> Color.White
        },
        border = BorderStroke(
            1.dp,
            when {
                terpilih -> Warna.Hijau
                !aktif -> Color(0xFFE2E8F0)
                else -> Color(0xFFCBD5E1)
            }
        )
    ) {
        Row(
            Modifier.padding(horizontal = 8.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically
        ) {
            RadioButton(selected = terpilih, onClick = if (aktif) onClick else null, enabled = aktif)
            Icon(
                opsi.ikon,
                contentDescription = null,
                tint = when {
                    terpilih -> Warna.Hijau
                    !aktif -> Color(0xFF94A3B8)
                    else -> Warna.Navy
                },
                modifier = Modifier.size(20.dp)
            )
            Spacer(Modifier.width(6.dp))
            Column {
                Text(
                    opsi.label,
                    style = MaterialTheme.typography.bodySmall,
                    color = when {
                        terpilih -> Warna.Hijau
                        !aktif -> Color(0xFF94A3B8)
                        else -> Warna.Teks
                    },
                    fontWeight = FontWeight.Medium
                )
                (alasan ?: opsi.keterangan)?.let {
                    Text(
                        it,
                        style = MaterialTheme.typography.labelSmall,
                        color = warna
                    )
                }
            }
        }
    }
}
