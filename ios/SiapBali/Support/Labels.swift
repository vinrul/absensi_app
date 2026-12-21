import SwiftUI

/// Label dan warna status yang dipakai lintas layar.
enum LabelAbsensi {
    static func status(_ kode: String?, piketJenis: String? = nil) -> String {
        switch kode {
        case "dinas_kantor":
            return "Dinas Kantor"
        case "dinas_luar":
            return "Dinas Luar"
        case "piket":
            if let piketJenis, let label = labelPiket(piketJenis) {
                return label
            }
            return "Piket / Shift"
        case "pendidikan":
            return "Pendidikan"
        case "lepas_dinas":
            return "Lepas Dinas"
        case "operasi":
            return "Operasi / Pam"
        case "cuti":
            return "Cuti"
        case "izin":
            return "Izin"
        case "sakit":
            return "Sakit"
        case "ph":
            return "PH / Strong Point"
        case "libur_nasional":
            return "Libur Nasional"
        case "tanpa_keterangan":
            return "Tanpa Keterangan"
        default:
            return kode?.isEmpty == false ? kode! : "-"
        }
    }

    static func labelPiket(_ kode: String?) -> String? {
        switch kode {
        case "delapan_jam":
            return "Piket 8 Jam"
        case "dua_belas_jam":
            return "Piket 12 Jam"
        case "dua_puluh_empat_jam":
            return "Piket 24 Jam"
        case "bebas":
            return "Piket Bebas"
        default:
            return nil
        }
    }

    static func warnaStatus(_ kode: String?) -> Color {
        switch kode {
        case "dinas_kantor":
            return Warna.brand
        case "dinas_luar":
            return Warna.info
        case "piket":
            return Warna.peringatan
        case "pendidikan":
            return Warna.info
        case "lepas_dinas":
            return Warna.sukses
        case "operasi":
            return Warna.brandDalam
        case "cuti", "izin":
            return Warna.tintaLembut
        case "sakit":
            return Warna.galat
        case "ph":
            return Warna.brandTua
        default:
            return Warna.tintaLembut
        }
    }

    static func sesi(_ kode: String?) -> String {
        switch kode {
        case "pagi":
            return "Pagi"
        case "sore":
            return "Sore"
        default:
            return "Sesi"
        }
    }

    static func ringkasanKonteks(_ konteks: KonteksAbsensi?) -> String {
        guard let konteks else {
            return "Konteks absensi belum tersedia"
        }
        switch konteks.aksi {
        case "selesai":
            return "Absensi hari ini sudah lengkap"
        case "checkout":
            return "Siap check-out \(status(konteks.statusTerkunci, piketJenis: konteks.piketJenisTerkunci))"
        default:
            if konteks.strongTerbuka {
                return "Ada sesi strong point yang perlu diselesaikan"
            }
            if konteks.adaJadwalStrongPagi {
                return "Hari ini ada jadwal strong point pagi"
            }
            return "Siap check-in"
        }
    }
}
