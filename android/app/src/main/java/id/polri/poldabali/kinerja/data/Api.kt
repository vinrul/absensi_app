package id.polri.poldabali.kinerja.data

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.builtins.serializer
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonNamingStrategy
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.MultipartBody
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.IOException
import java.util.concurrent.TimeUnit
import id.polri.poldabali.kinerja.BuildConfig
import id.polri.poldabali.kinerja.util.InfoAplikasi

class ApiException(val status: Int, message: String) : Exception(message)

/** Dilempar saat server membalas HTTP 426 (versi aplikasi di bawah minimum). */
class PerluPembaruanException(
    val info: InfoPembaruanWajib,
    message: String
) : Exception(message)

/**
 * Klien HTTP di atas OkHttp.
 *
 * Menangani bearer token, percobaan ulang setelah refresh, unggahan multipart,
 * dan pemetaan pesan kesalahan dari server.
 */
@OptIn(ExperimentalSerializationApi::class)
class Api(private val sesi: PenyimpananSesi) {

    val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        explicitNulls = false
        namingStrategy = JsonNamingStrategy.SnakeCase
    }

    private val klien = OkHttpClient.Builder()
        .connectTimeout(20, TimeUnit.SECONDS)
        .readTimeout(60, TimeUnit.SECONDS)
        .writeTimeout(60, TimeUnit.SECONDS)
        .build()

    private val mediaJson = "application/json; charset=utf-8".toMediaType()
    private val kunciSegar = Mutex()

    private fun alamat(): String =
        if (ALAMAT_BAWAAN.endsWith("/")) ALAMAT_BAWAAN else "$ALAMAT_BAWAAN/"

    suspend fun panggil(
        metode: String,
        path: String,
        bodyJson: String? = null,
        butuhToken: Boolean = true
    ): String {
        val url = alamat() + path.removePrefix("/")
        val tokenAwal = if (butuhToken) sesi.aksesToken() else null
        var hasil = kirim(metode, url, bodyJson, butuhToken)

        if (hasil.first == 401 && butuhToken && segarkan(tokenAwal)) {
            hasil = kirim(metode, url, bodyJson, butuhToken)
        }

        val (status, teks) = hasil
        if (status == 426) throw pembaruanDari(teks)
        if (status !in 200..299) {
            throw ApiException(status, pesanError(teks, status))
        }
        return teks
    }

    private fun pasangHeaderVersi(pembangun: Request.Builder) {
        pembangun.header("X-App-Platform", InfoAplikasi.PLATFORM)
        pembangun.header("X-App-Channel", InfoAplikasi.kanal(Graf.appContext))
        pembangun.header("X-App-Version-Code", InfoAplikasi.versionCode.toString())
        pembangun.header("X-App-Version-Name", InfoAplikasi.versionName)
    }

    private fun pembaruanDari(teks: String): PerluPembaruanException {
        val detail = runCatching {
            json.decodeFromString(ApiUpdateErrorBody.serializer(), teks).error
        }.getOrNull()
        val kanal = detail?.channel?.takeIf { it.isNotBlank() }
            ?: InfoAplikasi.kanal(Graf.appContext)
        val info = InfoPembaruanWajib(
            platform = detail?.platform?.takeIf { it.isNotBlank() } ?: InfoAplikasi.PLATFORM,
            channel = kanal,
            minVersionCode = detail?.minVersionCode ?: 0,
            minVersionName = detail?.minVersionName.orEmpty(),
            storeUrl = detail?.storeUrl,
            apkUrl = detail?.apkUrl,
            apkSha256 = detail?.apkSha256,
            message = detail?.message?.takeIf { it.isNotBlank() }
                ?: "Versi aplikasi Anda sudah tidak didukung. Silakan perbarui SIAP Bali."
        )
        PembaruanWajib.catat(info)
        return PerluPembaruanException(info, info.message)
    }

    private fun pesanError(teks: String, status: Int): String {
        val dariServer = runCatching {
            json.decodeFromString(ApiErrorBody.serializer(), teks).error.message
        }.getOrNull()

        return dariServer?.takeIf { it.isNotBlank() } ?: when (status) {
            401 -> "Sesi berakhir, silakan login kembali"
            403 -> "Anda tidak memiliki akses"
            404 -> "Data tidak ditemukan"
            426 -> "Versi aplikasi Anda sudah tidak didukung. Silakan perbarui SIAP Bali."
            else -> "Permintaan gagal ($status)"
        }
    }

    private suspend fun kirim(
        metode: String,
        url: String,
        bodyJson: String?,
        butuhToken: Boolean
    ): Pair<Int, String> = withContext(Dispatchers.IO) {
        val pembangun = Request.Builder().url(url)

        when (metode) {
            "GET" -> pembangun.get()
            "POST" -> pembangun.post((bodyJson ?: "").toRequestBody(mediaJson))
            "PUT" -> pembangun.put((bodyJson ?: "").toRequestBody(mediaJson))
            "PATCH" -> pembangun.patch((bodyJson ?: "").toRequestBody(mediaJson))
            "DELETE" -> if (bodyJson != null) {
                pembangun.delete(bodyJson.toRequestBody(mediaJson))
            } else {
                pembangun.delete()
            }

            else -> pembangun.method(metode, bodyJson?.toRequestBody(mediaJson))
        }

        pasangHeaderVersi(pembangun)
        if (butuhToken) {
            sesi.aksesToken()?.let { pembangun.header("Authorization", "Bearer $it") }
        }

        try {
            klien.newCall(pembangun.build()).execute().use { respons ->
                respons.code to (respons.body?.string().orEmpty())
            }
        } catch (galat: IOException) {
            throw ApiException(0, "Tidak dapat terhubung ke server. Periksa jaringan atau alamat server.")
        }
    }

    private suspend fun segarkan(tokenLama: String? = null): Boolean = kunciSegar.withLock {
        // Bila permintaan lain sudah memperbarui token saat kita menunggu lock,
        // cukup ulangi permintaan tanpa melakukan refresh kedua (token segar
        // hanya boleh dipakai sekali).
        val aksesSekarang = sesi.aksesToken()
        if (tokenLama != null && aksesSekarang != null && aksesSekarang != tokenLama) {
            return@withLock true
        }

        val segar = sesi.segarToken() ?: return@withLock false

        try {
            val tokenJson = json.encodeToString(String.serializer(), segar)
            val hasil = kirim(
                "POST",
                alamat() + "auth/refresh",
                """{"refresh_token":$tokenJson}""",
                butuhToken = false
            )
            if (hasil.first == 426) throw pembaruanDari(hasil.second)
            if (hasil.first !in 200..299) return@withLock false

            val token = json.decodeFromString(TokenResponse.serializer(), hasil.second)
            sesi.perbaruiToken(token.accessToken, token.refreshToken)
            true
        } catch (galat: PerluPembaruanException) {
            throw galat
        } catch (_: Exception) {
            false
        }
    }

    /** Unggah lampiran/bukti (multipart) sesuai kontrak `POST /lampiran`. */
    suspend fun unggah(
        ownerType: String,
        ownerId: String,
        kategori: String,
        namaBerkas: String,
        mime: String,
        byte: ByteArray
    ): String = withContext(Dispatchers.IO) {
        val isi = MultipartBody.Builder()
            .setType(MultipartBody.FORM)
            .addFormDataPart("owner_type", ownerType)
            .addFormDataPart("owner_id", ownerId)
            .addFormDataPart("kategori", kategori)
            .addFormDataPart("file", namaBerkas, byte.toRequestBody(mime.toMediaType()))
            .build()

        val kirimSekali = suspend {
            val pembangun = Request.Builder()
                .url(alamat() + "lampiran")
                .post(isi)
            pasangHeaderVersi(pembangun)
            sesi.aksesToken()?.let { pembangun.header("Authorization", "Bearer $it") }
            klien.newCall(pembangun.build()).execute().use { respons ->
                respons.code to (respons.body?.string().orEmpty())
            }
        }

        val tokenAwal = sesi.aksesToken()
        var hasil = kirimSekali()
        if (hasil.first == 401 && segarkan(tokenAwal)) hasil = kirimSekali()

        if (hasil.first == 426) throw pembaruanDari(hasil.second)
        if (hasil.first !in 200..299) {
            throw ApiException(hasil.first, pesanError(hasil.second, hasil.first))
        }
        hasil.second
    }


    /** Unggah beberapa foto wajah (multipart) ke `POST /foto-wajah`. */
    suspend fun unggahFotoWajah(berkas: List<BerkasFotoWajah>): String =
        withContext(Dispatchers.IO) {
            val multipart = MultipartBody.Builder()
                .setType(MultipartBody.FORM)
                .apply {
                    for (berkasFoto in berkas) {
                        addFormDataPart(
                            "foto",
                            berkasFoto.nama,
                            berkasFoto.isi.toRequestBody(berkasFoto.mime.toMediaType())
                        )
                    }
                }
                .build()

            val kirimSekali = suspend {
                val pembangun = Request.Builder()
                    .url(alamat() + "foto-wajah")
                    .post(multipart)
                pasangHeaderVersi(pembangun)
                sesi.aksesToken()?.let { pembangun.header("Authorization", "Bearer $it") }
                klien.newCall(pembangun.build()).execute().use { respons ->
                    respons.code to (respons.body?.string().orEmpty())
                }
            }

            val tokenAwal = sesi.aksesToken()
            var hasil = kirimSekali()
            if (hasil.first == 401 && segarkan(tokenAwal)) hasil = kirimSekali()

            if (hasil.first == 426) throw pembaruanDari(hasil.second)
            if (hasil.first !in 200..299) {
                throw ApiException(hasil.first, pesanError(hasil.second, hasil.first))
            }
            hasil.second
        }

    /** Mengunduh berkas biner (mis. lampiran) dengan bearer token + refresh otomatis. */
    suspend fun unduh(path: String): ByteArray {
        val url = alamat() + path.removePrefix("/")
        val tokenAwal = sesi.aksesToken()
        var hasil = unduhSekali(url)

        if (hasil.first == 401 && segarkan(tokenAwal)) {
            hasil = unduhSekali(url)
        }

        val (status, isi) = hasil
        if (status == 426) throw pembaruanDari(isi.toString(Charsets.UTF_8))
        if (status !in 200..299) {
            throw ApiException(status, pesanError(isi.toString(Charsets.UTF_8), status))
        }
        return isi
    }

    private suspend fun unduhSekali(url: String): Pair<Int, ByteArray> = withContext(Dispatchers.IO) {
        val pembangun = Request.Builder().url(url).get()
        pasangHeaderVersi(pembangun)
        sesi.aksesToken()?.let { pembangun.header("Authorization", "Bearer $it") }

        try {
            klien.newCall(pembangun.build()).execute().use { respons ->
                respons.code to (respons.body?.bytes() ?: ByteArray(0))
            }
        } catch (galat: IOException) {
            throw ApiException(0, "Tidak dapat terhubung ke server. Periksa jaringan atau alamat server.")
        }
    }

    companion object {
        /** Debug memakai ALAMAT_DEBUG (emulator/staging); release memakai ALAMAT_SERVER sesuai flavor. */
        val ALAMAT_BAWAAN: String = if (BuildConfig.DEBUG) {
            BuildConfig.ALAMAT_DEBUG
        } else {
            BuildConfig.ALAMAT_SERVER
        }

        /** Ubah path relatif (mis. `/api/v1/aplikasi/apk/...`) menjadi URL absolut server. */
        fun urlAbsolut(path: String): String {
            val p = path.trim()
            if (p.startsWith("https://") || p.startsWith("http://")) return p
            val dasar = ALAMAT_BAWAAN
            val indeks = dasar.indexOf("/api/v1")
            val origin = if (indeks >= 0) dasar.substring(0, indeks) else dasar.trimEnd('/')
            return if (p.startsWith("/")) origin + p else "$origin/$p"
        }
    }
}
