package id.polri.poldabali.kinerja.ui

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuAnchorType
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.LifecycleResumeEffect
import id.polri.poldabali.kinerja.data.BerkasFotoWajah
import id.polri.poldabali.kinerja.data.Pengguna
import id.polri.poldabali.kinerja.data.UbahProfilRequest
import id.polri.poldabali.kinerja.lokasi.Lokasi
import id.polri.poldabali.kinerja.ui.theme.Warna
import id.polri.poldabali.kinerja.util.FotoWajah
import id.polri.poldabali.kinerja.util.HasilFotoWajah
import kotlinx.coroutines.launch

@Composable
fun ProfilScreen(
    vm: KinerjaViewModel,
    onLihatIzin: () -> Unit,
    onKeluar: () -> Unit
) {
    val pengguna = vm.pengguna
    val konteks = LocalContext.current
    val skop = rememberCoroutineScope()
    var editProfil by remember { mutableStateOf(false) }
    var ubahPassword by remember { mutableStateOf(false) }
    var kameraWajahTerbuka by remember { mutableStateOf(false) }
    var memprosesWajah by remember { mutableStateOf(false) }
    var versiIzin by remember { mutableStateOf(0) }

    LifecycleResumeEffect(Unit) {
        versiIzin += 1
        onPauseOrDispose {}
    }

    val izinKamera = remember(versiIzin) {
        ContextCompat.checkSelfPermission(konteks, Manifest.permission.CAMERA) ==
                PackageManager.PERMISSION_GRANTED
    }
    val izinLokasi = remember(versiIzin) { Lokasi.punyaIzin(konteks) }
    val izinLokasiLatar = remember(versiIzin) {
        Lokasi.punyaIzin(konteks) && Lokasi.punyaIzinLatarBelakang(konteks)
    }
    val izinNotifikasi = remember(versiIzin) {
        NotificationManagerCompat.from(konteks).areNotificationsEnabled() &&
                (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
                        ContextCompat.checkSelfPermission(
                            konteks,
                            Manifest.permission.POST_NOTIFICATIONS
                        ) == PackageManager.PERMISSION_GRANTED)
    }
    val teksKamera = if (izinKamera) "Diizinkan" else "Belum diizinkan"
    val warnaKamera = if (izinKamera) Warna.Hijau else Warna.Kuning
    val teksLokasi = when {
        izinLokasiLatar -> "Diizinkan (selalu)"
        izinLokasi -> "Diizinkan saat dipakai"
        else -> "Belum diizinkan"
    }
    val warnaLokasi = if (izinLokasi) Warna.Hijau else Warna.Kuning
    val teksNotifikasi = if (izinNotifikasi) "Diizinkan" else "Belum diizinkan"
    val warnaNotifikasi = if (izinNotifikasi) Warna.Hijau else Warna.Kuning

    fun bukaPengaturanAplikasi() {
        konteks.startActivity(
            Intent(
                Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
                Uri.fromParts("package", konteks.packageName, null)
            )
        )
    }

    LaunchedEffect(pengguna?.id) {
        vm.muatFotoProfil()
        vm.muatFotoWajah()
    }


    val pilihFotoWajah = rememberLauncherForActivityResult(
        ActivityResultContracts.GetMultipleContents()
    ) { uris ->
        if (uris.isEmpty()) return@rememberLauncherForActivityResult
        val sisa = 20 - vm.fotoWajah.size
        val batas = minOf(10, sisa)
        if (batas <= 0) {
            vm.pesanGalat("Maksimal 20 foto wajah per personel")
            return@rememberLauncherForActivityResult
        }
        if (uris.size > batas) {
            vm.pesanGalat("Pilih maksimal $batas foto per unggahan")
            return@rememberLauncherForActivityResult
        }
        skop.launch {
            memprosesWajah = true
            try {
                val berkas = mutableListOf<BerkasFotoWajah>()
                var dilewati = 0
                var pesanGagal: String? = null
                for (uri in uris) {
                    when (val hasil = FotoWajah.prosesUri(konteks, uri)) {
                        is HasilFotoWajah.Berhasil -> berkas.add(hasil.berkas)
                        is HasilFotoWajah.Gagal -> {
                            dilewati += 1
                            if (pesanGagal == null) pesanGagal = hasil.pesan
                        }
                    }
                }
                if (berkas.isEmpty()) {
                    vm.pesanGalat(
                        pesanGagal ?: "Wajah tidak terdeteksi pada foto yang dipilih"
                    )
                } else {
                    vm.unggahFotoWajah(berkas, dilewati)
                }
            } finally {
                memprosesWajah = false
            }
        }
    }

    val mintaKameraWajah = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { diberikan ->
        if (diberikan) kameraWajahTerbuka = true
        else vm.pesanGalat("Izin kamera diperlukan untuk mengambil foto wajah")
    }

    fun bukaKameraWajah() {
        if (ContextCompat.checkSelfPermission(konteks, Manifest.permission.CAMERA) ==
            PackageManager.PERMISSION_GRANTED
        ) {
            kameraWajahTerbuka = true
        } else {
            mintaKameraWajah.launch(Manifest.permission.CAMERA)
        }
    }

    val sibukWajah = vm.sedangMemproses || memprosesWajah

    Column(
        Modifier
            .fillMaxWidth()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        Kartu {
            Row(verticalAlignment = Alignment.CenterVertically) {
                FotoProfil(vm.fotoProfil, pengguna?.nama, 84.dp)
                Spacer(Modifier.width(14.dp))
                Column(Modifier.weight(1f)) {
                    Text(
                        pengguna?.nama ?: "-",
                        style = MaterialTheme.typography.titleMedium,
                        color = Warna.Teks,
                        fontWeight = FontWeight.SemiBold
                    )
                    Text(
                        listOfNotNull(pengguna?.pangkat, pengguna?.jabatan)
                            .joinToString(" · "),
                        style = MaterialTheme.typography.bodySmall,
                        color = Warna.TeksLembut
                    )
                    Text(
                        pengguna?.satkerNama ?: "-",
                        style = MaterialTheme.typography.bodySmall,
                        color = Warna.Gold
                    )
                }
            }

            Spacer(Modifier.height(12.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                TombolKedua(
                    teks = "Edit Profil",
                    modifier = Modifier.weight(1f),
                    aktif = !vm.sedangMemproses,
                    onClick = {
                        vm.bersihkanPesan()
                        editProfil = true
                    }
                )
                TombolKedua(
                    teks = "Ganti Password",
                    modifier = Modifier.weight(1f),
                    aktif = !vm.sedangMemproses,
                    onClick = {
                        vm.bersihkanPesan()
                        ubahPassword = true
                    }
                )
            }
            Spacer(Modifier.height(6.dp))
            Text(
                "Foto profil mengikuti foto wajah pertama yang diunggah. Satker, NRP, dan peran hanya dapat diubah admin.",
                style = MaterialTheme.typography.bodySmall,
                color = Warna.TeksLembut
            )
        }

        Kartu {
            JudulBagian("Izin Aplikasi")
            Spacer(Modifier.height(8.dp))
            Text(
                "Kamera dipakai untuk selfie absensi, pemindai QR, dan foto wajah. Lokasi dipakai saat absensi. Notifikasi untuk pengingat Strong Point.",
                style = MaterialTheme.typography.bodySmall,
                color = Warna.TeksLembut
            )
            Spacer(Modifier.height(10.dp))
            BarisInfo("Kamera", teksKamera, warnaKamera)
            HorizontalDivider(color = Warna.NavySoft)
            BarisInfo("Lokasi", teksLokasi, warnaLokasi)
            HorizontalDivider(color = Warna.NavySoft)
            BarisInfo("Notifikasi", teksNotifikasi, warnaNotifikasi)
            if (!izinKamera) {
                Spacer(Modifier.height(8.dp))
                KotakPesan(
                    "Kamera belum diizinkan. Izinkan lewat tombol di bawah atau buka penjelasan izin.",
                    JenisPesan.Info
                )
            } else if (!izinLokasi || !izinNotifikasi) {
                Spacer(Modifier.height(8.dp))
                KotakPesan(
                    "Ada izin yang belum diizinkan. Buka Pengaturan Android lalu aktifkan izin yang diperlukan agar kamera, lokasi, dan notifikasi berfungsi.",
                    JenisPesan.Info
                )
            }
            Spacer(Modifier.height(10.dp))
            TombolKedua(teks = "Buka Pengaturan Android", onClick = { bukaPengaturanAplikasi() })
            Spacer(Modifier.height(8.dp))
            TombolKedua(teks = "Lihat Penjelasan Izin", onClick = onLihatIzin)
        }

        Kartu {
            JudulBagian("Foto Wajah", "Referensi face match")
            Spacer(Modifier.height(8.dp))
            Text(
                "Ambil foto langsung dari kamera atau pilih dari galeri. Wajah dideteksi dan foto dipotong otomatis ke area wajah. Maks. 10 per unggahan dan total 20 foto. Foto pertama yang diunggah dipakai sebagai foto profil/avatar.",
                style = MaterialTheme.typography.bodySmall,
                color = Warna.TeksLembut
            )
            Spacer(Modifier.height(10.dp))
            when {
                vm.memuatFotoWajah && vm.fotoWajah.isEmpty() -> {
                    Text(
                        "Memuat foto wajah…",
                        style = MaterialTheme.typography.bodySmall,
                        color = Warna.TeksLembut
                    )
                }

                vm.fotoWajah.isEmpty() -> {
                    Text(
                        "Belum ada foto wajah.",
                        style = MaterialTheme.typography.bodySmall,
                        color = Warna.TeksLembut
                    )
                }

                else -> {
                    vm.fotoWajah.chunked(3).forEach { baris ->
                        Row(
                            Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.Top
                        ) {
                            baris.forEach { foto ->
                                Column(
                                    Modifier.weight(1f),
                                    horizontalAlignment = Alignment.CenterHorizontally
                                ) {
                                    FotoWajahThumbnail(foto.foto, 96.dp)
                                    TextButton(
                                        onClick = { vm.hapusFotoWajah(foto.id) },
                                        enabled = !vm.sedangMemproses,
                                        contentPadding = androidx.compose.foundation.layout.PaddingValues(0.dp)
                                    ) {
                                        Text(
                                            "Hapus",
                                            style = MaterialTheme.typography.labelSmall,
                                            color = Warna.Merah
                                        )
                                    }
                                }
                            }
                            repeat(3 - baris.size) { Spacer(Modifier.weight(1f)) }
                        }
                        Spacer(Modifier.height(4.dp))
                    }
                }
            }
            Spacer(Modifier.height(8.dp))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                TombolKedua(
                    teks = if (memprosesWajah) "Memproses…" else "Ambil Kamera",
                    modifier = Modifier.weight(1f),
                    aktif = !sibukWajah && vm.fotoWajah.size < 20,
                    onClick = { bukaKameraWajah() }
                )
                TombolKedua(
                    teks = if (sibukWajah && !memprosesWajah) "Mengunggah…" else "Dari Galeri",
                    modifier = Modifier.weight(1f),
                    aktif = !sibukWajah && vm.fotoWajah.size < 20,
                    onClick = { pilihFotoWajah.launch("image/*") }
                )
            }
        }

        Kartu {
            JudulBagian("Profil Personel")
            Spacer(Modifier.height(10.dp))
            BarisInfo("Nama", pengguna?.nama ?: "-")
            BarisInfo("NRP", pengguna?.nrp ?: "-")
            BarisInfo("Pangkat", pengguna?.pangkat ?: "-")
            BarisInfo("Jabatan", pengguna?.jabatan ?: "-")
            BarisInfo("Satker", pengguna?.satkerNama ?: "-")
            BarisInfo("Peran", pengguna?.peranUtama ?: "-")
            BarisInfo("Telepon", pengguna?.phone ?: "-")
            BarisInfo("Email", pengguna?.email ?: "-")
            Spacer(Modifier.height(10.dp))
            HorizontalDivider(color = Warna.NavySoft)
            Spacer(Modifier.height(10.dp))
            TombolKedua(teks = "Muat ulang profil", onClick = { vm.segarkanProfil() })
        }

        Kartu {
            JudulBagian("Perangkat")
            Spacer(Modifier.height(8.dp))
            BarisInfo("Model", "${android.os.Build.MANUFACTURER} ${android.os.Build.MODEL}")
            BarisInfo("Android", android.os.Build.VERSION.RELEASE ?: "-")
            BarisInfo("Antrean offline", "${vm.antrean.size} absensi")
            Spacer(Modifier.height(8.dp))
            TombolKedua(
                teks = "Kirim antrean sekarang",
                aktif = vm.antrean.isNotEmpty() && !vm.sedangMemproses,
                onClick = { vm.sinkronkanSekarang() }
            )
        }

        Kartu {
            JudulBagian("Tracking Lokasi", "Dikirim otomatis setiap 1 jam")
            Spacer(Modifier.height(8.dp))
            Text(
                if (izinLokasiLatar) {
                    "Lokasi latar belakang aktif. Titik lokasi dikirim setiap jam selama Anda bertugas (setelah check-in) sampai pukul 17.00 WITA."
                } else {
                    "Izin lokasi latar belakang belum aktif. Tracking tidak berjalan sampai izin diberikan."
                },
                style = MaterialTheme.typography.bodySmall,
                color = if (izinLokasiLatar) Warna.Hijau else Warna.TeksLembut
            )
            Spacer(Modifier.height(8.dp))
            TombolKedua(
                teks = if (izinLokasiLatar) {
                    "Buka Pengaturan Lokasi"
                } else {
                    "Aktifkan Lokasi Latar Belakang"
                },
                onClick = { bukaPengaturanAplikasi() }
            )
            Spacer(Modifier.height(6.dp))
            Text(
                "Pilih Izin > Lokasi > Izinkan sepanjang waktu. Anda dapat menonaktifkannya kapan saja.",
                style = MaterialTheme.typography.bodySmall,
                color = Warna.TeksLembut
            )
        }

        vm.galat?.let { KotakPesan(it, JenisPesan.Galat) }
        vm.pesan?.let { KotakPesan(it, JenisPesan.Sukses) }

        TombolUtama(teks = "Keluar", onClick = { vm.keluar(onKeluar) })

        Text(
            "Aplikasi Absensi & Penilaian Kinerja Personel · Polda Bali",
            style = MaterialTheme.typography.bodySmall,
            color = Warna.TeksLembut,
            modifier = Modifier.padding(top = 8.dp)
        )
    }

    if (editProfil) {
        DialogEditProfil(vm, pengguna) { editProfil = false }
    }

    if (ubahPassword) {
        DialogGantiPassword(vm) { ubahPassword = false }
    }

    if (kameraWajahTerbuka) {
        Dialog(
            onDismissRequest = { if (!memprosesWajah) kameraWajahTerbuka = false },
            properties = DialogProperties(
                usePlatformDefaultWidth = false,
                decorFitsSystemWindows = false
            )
        ) {
            KameraFotoWajahScreen(
                onBatal = { kameraWajahTerbuka = false },
                onHasil = { berkas ->
                    kameraWajahTerbuka = false
                    skop.launch {
                        memprosesWajah = true
                        try {
                            when (val hasil = FotoWajah.prosesBerkas(konteks, berkas)) {
                                is HasilFotoWajah.Berhasil -> vm.unggahFotoWajah(listOf(hasil.berkas))
                                is HasilFotoWajah.Gagal -> vm.pesanGalat(hasil.pesan)
                            }
                        } finally {
                            memprosesWajah = false
                        }
                    }
                }
            )
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun DialogEditProfil(
    vm: KinerjaViewModel,
    pengguna: Pengguna?,
    onTutup: () -> Unit
) {
    var nama by remember { mutableStateOf(pengguna?.nama.orEmpty()) }
    var pangkat by remember { mutableStateOf(pengguna?.pangkat.orEmpty()) }
    var jabatan by remember { mutableStateOf(pengguna?.jabatan.orEmpty()) }
    var phone by remember { mutableStateOf(pengguna?.phone.orEmpty()) }
    var email by remember { mutableStateOf(pengguna?.email.orEmpty()) }
    var pilihPangkat by remember { mutableStateOf(false) }
    var galat by remember { mutableStateOf<String?>(null) }

    fun simpan() {
        val namaBersih = nama.trim()
        val jabatanBersih = jabatan.trim()
        val pesan = when {
            namaBersih.length < 3 -> "Nama minimal 3 karakter"
            PANGKAT_SEMUA.none { it.first == pangkat } -> "Pilih pangkat dari daftar"
            jabatanBersih.length < 3 -> "Jabatan minimal 3 karakter"
            email.isNotBlank() && !email.contains('@') -> "Alamat email tidak valid"
            else -> null
        }
        galat = pesan
        if (pesan != null) return

        vm.simpanProfil(
            UbahProfilRequest(
                nama = namaBersih,
                pangkat = pangkat,
                jabatan = jabatanBersih,
                phone = phone.trim().ifBlank { null },
                email = email.trim().ifBlank { null }
            )
        ) { onTutup() }
    }

    Dialog(onDismissRequest = onTutup) {
        Surface(shape = RoundedCornerShape(16.dp), color = Color.White) {
            Column(
                Modifier
                    .heightIn(max = 620.dp)
                    .imePadding()
                    .padding(16.dp)
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Text(
                    "Edit Profil",
                    style = MaterialTheme.typography.titleMedium,
                    color = Warna.Teks
                )

                OutlinedTextField(
                    value = nama,
                    onValueChange = { nama = it },
                    label = { Text("Nama lengkap") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth()
                )

                ExposedDropdownMenuBox(
                    expanded = pilihPangkat,
                    onExpandedChange = { pilihPangkat = it }
                ) {
                    OutlinedTextField(
                        value = labelPangkat(pangkat),
                        onValueChange = {},
                        readOnly = true,
                        label = { Text("Pangkat") },
                        trailingIcon = {
                            ExposedDropdownMenuDefaults.TrailingIcon(expanded = pilihPangkat)
                        },
                        modifier = Modifier
                            .menuAnchor(MenuAnchorType.PrimaryNotEditable)
                            .fillMaxWidth()
                    )
                    ExposedDropdownMenu(
                        expanded = pilihPangkat,
                        onDismissRequest = { pilihPangkat = false },
                        modifier = Modifier.heightIn(max = 400.dp)
                    ) {
                        PANGKAT_POLRI.forEach { (nilai, label) ->
                            DropdownMenuItem(
                                text = { Text(label) },
                                onClick = {
                                    pangkat = nilai
                                    pilihPangkat = false
                                }
                            )
                        }
                        HorizontalDivider(color = Warna.NavySoft)
                        DropdownMenuItem(
                            text = {
                                Text(
                                    "ASN (PNS)",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = Warna.TeksLembut
                                )
                            },
                            onClick = {},
                            enabled = false
                        )
                        PANGKAT_ASN.forEach { (nilai, label) ->
                            DropdownMenuItem(
                                text = { Text(label) },
                                onClick = {
                                    pangkat = nilai
                                    pilihPangkat = false
                                }
                            )
                        }
                        HorizontalDivider(color = Warna.NavySoft)
                        DropdownMenuItem(
                            text = {
                                Text(
                                    "PPPK",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = Warna.TeksLembut
                                )
                            },
                            onClick = {},
                            enabled = false
                        )
                        PANGKAT_PPPK.forEach { (nilai, label) ->
                            DropdownMenuItem(
                                text = { Text(label) },
                                onClick = {
                                    pangkat = nilai
                                    pilihPangkat = false
                                }
                            )
                        }
                    }
                }

                OutlinedTextField(
                    value = jabatan,
                    onValueChange = { jabatan = it },
                    label = { Text("Jabatan") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth()
                )
                OutlinedTextField(
                    value = phone,
                    onValueChange = { phone = it },
                    label = { Text("Nomor telepon") },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Phone),
                    modifier = Modifier.fillMaxWidth()
                )
                OutlinedTextField(
                    value = email,
                    onValueChange = { email = it },
                    label = { Text("Email") },
                    singleLine = true,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email),
                    modifier = Modifier.fillMaxWidth()
                )

                galat?.let { KotakPesan(it, JenisPesan.Galat) }
                vm.galat?.let { KotakPesan(it, JenisPesan.Galat) }

                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    TombolKedua(
                        teks = "Batal",
                        modifier = Modifier.weight(1f),
                        onClick = onTutup
                    )
                    TombolUtama(
                        teks = "Simpan",
                        modifier = Modifier.weight(1f),
                        memuat = vm.sedangMemproses,
                        aktif = !vm.sedangMemproses,
                        onClick = { simpan() }
                    )
                }
            }
        }
    }
}

@Composable
private fun DialogGantiPassword(
    vm: KinerjaViewModel,
    onTutup: () -> Unit
) {
    var lama by remember { mutableStateOf("") }
    var baru by remember { mutableStateOf("") }
    var ulangi by remember { mutableStateOf("") }
    var tampilLama by remember { mutableStateOf(false) }
    var tampilBaru by remember { mutableStateOf(false) }
    var tampilUlangi by remember { mutableStateOf(false) }
    var galat by remember { mutableStateOf<String?>(null) }

    fun simpan() {
        val pesan = when {
            lama.isBlank() -> "Password lama wajib diisi"
            baru.length < 8 -> "Password baru minimal 8 karakter"
            baru != ulangi -> "Konfirmasi password tidak sama"
            else -> null
        }
        galat = pesan
        if (pesan != null) return

        vm.gantiPassword(lama, baru) { onTutup() }
    }

    Dialog(onDismissRequest = onTutup) {
        Surface(shape = RoundedCornerShape(16.dp), color = Color.White) {
            Column(
                Modifier
                    .heightIn(max = 620.dp)
                    .imePadding()
                    .padding(16.dp)
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                Text(
                    "Ganti Password",
                    style = MaterialTheme.typography.titleMedium,
                    color = Warna.Teks
                )
                Text(
                    "Setelah password diubah, semua sesi berakhir dan Anda harus login kembali.",
                    style = MaterialTheme.typography.bodySmall,
                    color = Warna.TeksLembut
                )

                OutlinedTextField(
                    value = lama,
                    onValueChange = { lama = it },
                    label = { Text("Password lama") },
                    singleLine = true,
                    visualTransformation = if (tampilLama) {
                        VisualTransformation.None
                    } else {
                        PasswordVisualTransformation()
                    },
                    trailingIcon = {
                        TombolMata(
                            terbuka = tampilLama,
                            onClick = { tampilLama = !tampilLama }
                        )
                    },
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                    modifier = Modifier.fillMaxWidth()
                )
                OutlinedTextField(
                    value = baru,
                    onValueChange = { baru = it },
                    label = { Text("Password baru (min. 8 karakter)") },
                    singleLine = true,
                    visualTransformation = if (tampilBaru) {
                        VisualTransformation.None
                    } else {
                        PasswordVisualTransformation()
                    },
                    trailingIcon = {
                        TombolMata(
                            terbuka = tampilBaru,
                            onClick = { tampilBaru = !tampilBaru }
                        )
                    },
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                    modifier = Modifier.fillMaxWidth()
                )
                OutlinedTextField(
                    value = ulangi,
                    onValueChange = { ulangi = it },
                    label = { Text("Ulangi password baru") },
                    singleLine = true,
                    visualTransformation = if (tampilUlangi) {
                        VisualTransformation.None
                    } else {
                        PasswordVisualTransformation()
                    },
                    trailingIcon = {
                        TombolMata(
                            terbuka = tampilUlangi,
                            onClick = { tampilUlangi = !tampilUlangi }
                        )
                    },
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                    modifier = Modifier.fillMaxWidth()
                )

                galat?.let { KotakPesan(it, JenisPesan.Galat) }
                vm.galat?.let { KotakPesan(it, JenisPesan.Galat) }

                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    TombolKedua(
                        teks = "Batal",
                        modifier = Modifier.weight(1f),
                        onClick = onTutup
                    )
                    TombolUtama(
                        teks = "Simpan",
                        modifier = Modifier.weight(1f),
                        memuat = vm.sedangMemproses,
                        aktif = !vm.sedangMemproses,
                        onClick = { simpan() }
                    )
                }
            }
        }
    }
}

@Composable
private fun TombolMata(terbuka: Boolean, onClick: () -> Unit) {
    IconButton(
        onClick = onClick,
        modifier = Modifier.semantics {
            contentDescription = if (terbuka) "Sembunyikan password" else "Tampilkan password"
        }
    ) {
        IkonMata(terbuka = terbuka, warna = Warna.TeksLembut)
    }
}
