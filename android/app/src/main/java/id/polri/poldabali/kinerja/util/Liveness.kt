package id.polri.poldabali.kinerja.util

/** Metadata active liveness yang dikirim bersama selfie absensi. */
data class HasilLiveness(
    val lulus: Boolean,
    val tantangan: String? = null,
    val skor: Double? = null
) {
    companion object {
        const val TANTANGAN_KEDIP_TENGOK = "kedip_tengok"
        val LULUS_KEDIP_TENGOK = HasilLiveness(
            lulus = true,
            tantangan = TANTANGAN_KEDIP_TENGOK,
            skor = 1.0
        )
    }
}

/**
 * Mesin status tantangan liveness:
 *   langkah 0 = kedip (tutup lalu buka mata)
 *   langkah 1 = tengok ke salah satu sisi
 *   langkah 2 = tengok ke sisi sebaliknya
 *   langkah 3 = selesai
 */
class PelacakLiveness {
    var langkah: Int = 0
        private set
    private var sudahTutup = false
    private var arahPertama = 0

    val selesai: Boolean get() = langkah >= 3

    @Synchronized
    fun reset() {
        langkah = 0
        sudahTutup = false
        arahPertama = 0
    }

    /** @return true bila langkah tantangan berubah. */
    @Synchronized
    fun proses(mataTertutup: Boolean, mataTerbuka: Boolean, arahTengok: Int): Boolean {
        when (langkah) {
            0 -> {
                if (mataTertutup) {
                    sudahTutup = true
                } else if (sudahTutup && mataTerbuka) {
                    langkah = 1
                    sudahTutup = false
                    return true
                }
            }

            1 -> {
                if (arahTengok != 0) {
                    arahPertama = arahTengok
                    langkah = 2
                    return true
                }
            }

            2 -> {
                if (arahTengok == -arahPertama) {
                    langkah = 3
                    return true
                }
            }
        }
        return false
    }
}
