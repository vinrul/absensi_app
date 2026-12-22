import Combine
import Foundation

/// Ringkasan satu sesi strong point untuk ditampilkan di daftar.
struct SesiStrongPointHariIni: Identifiable, Equatable {
    let jadwal: JadwalPhSaya
    let jamMasuk: String?
    let jamPulang: String?
    let menitTelat: Int
    let menitPulangCepat: Int
    let adaMasuk: Bool
    let adaPulang: Bool
    let menungguKirim: Bool
    let bisaMasuk: Bool
    let bisaPulang: Bool
    let alasan: String?
    let titikNama: String

    var id: String { jadwal.id }

    var terbuka: Bool { adaMasuk && !adaPulang }
    var selesai: Bool { adaMasuk && adaPulang }

    var labelStatus: String {
        if menungguKirim && selesai {
            return "Menunggu kirim"
        }
        if selesai {
            return "Selesai"
        }
        if terbuka {
            return "Sedang bertugas"
        }
        if bisaMasuk {
            return "Siap check-in"
        }
        return "Belum check-in"
    }
}

@MainActor
final class StrongPointViewModel: ObservableObject {
    enum Halaman: Equatable {
        case daftar
        case lokasi
        case selfie
        case selesai
    }

    private let strongPoint: any StrongPointProviding
    private let queue: any StrongPointQueueProviding
    private let sekarang: () -> Date
    private let tanggalHariIni: () -> String
    private let onSelesai: () -> Void

    let locationService = LocationService()

    @Published private(set) var jadwal: [JadwalPhSaya] = []
    @Published private(set) var absensi: [AbsensiPh] = []
    @Published private(set) var antrean: [AbsensiPhAntrean] = []
    @Published private(set) var memuat = false
    @Published private(set) var offline = false
    @Published private(set) var halaman: Halaman = .daftar
    @Published private(set) var sesiDipilih: JadwalPhSaya?
    @Published private(set) var jenis = "masuk"
    @Published private(set) var lat: Double?
    @Published private(set) var lng: Double?
    @Published private(set) var akurasi: Double?
    @Published private(set) var mengambilLokasi = false
    @Published private(set) var fotoBase64: String?
    @Published private(set) var ukuranFotoKb: Int?
    @Published private(set) var liveness: HasilLiveness?
    @Published private(set) var mengirim = false
    @Published private(set) var pesanSukses: String?
    @Published private(set) var pesanAntrean: String?
    @Published private(set) var lanjutStatus = "selesai"

    @Published var galat: String?
    @Published var galatLokasi: String?
    @Published var galatFoto: String?

    init(
        strongPoint: any StrongPointProviding,
        queue: any StrongPointQueueProviding,
        sekarang: @escaping () -> Date = { Date() },
        tanggalHariIni: @escaping () -> String = { WaktuWITA.tanggal(Date()) },
        onSelesai: @escaping () -> Void = {}
    ) {
        self.strongPoint = strongPoint
        self.queue = queue
        self.sekarang = sekarang
        self.tanggalHariIni = tanggalHariIni
        self.onSelesai = onSelesai
    }

    // MARK: - Data

    func muat() async {
        guard !memuat else { return }
        memuat = true
        galat = nil
        offline = false
        defer { memuat = false }

        let tanggal = tanggalHariIni()

        do {
            let hasil = try await strongPoint.jadwalSaya(dari: tanggal, sampai: tanggal)
            jadwal = hasil.sorted {
                (WaktuWITA.menit($0.jamMulai) ?? 0) < (WaktuWITA.menit($1.jamMulai) ?? 0)
            }
        } catch {
            if galat == nil {
                galat = pesan(error)
            }
            offline = offline || adalahGangguanJaringan(error)
        }

        do {
            absensi = try await strongPoint.absensiSaya(dari: tanggal, sampai: tanggal)
        } catch {
            if galat == nil {
                galat = pesan(error)
            }
            offline = offline || adalahGangguanJaringan(error)
        }

        antrean = await queue.daftar()
    }

    func sinkronkanAntrean() async {
        let hasil = await queue.sinkronkan()
        antrean = await queue.daftar()

        if hasil.ditolak > 0 {
            pesanAntrean = "\(hasil.berhasil) terkirim, \(hasil.ditolak) ditolak server dan dihapus dari antrean."
        } else if hasil.berhasil > 0 {
            pesanAntrean = "\(hasil.berhasil) antrean strong point berhasil dikirim."
        } else if !antrean.isEmpty {
            pesanAntrean = "Antrean belum dapat dikirim. Periksa jaringan lalu coba lagi."
        } else {
            pesanAntrean = nil
        }

        if hasil.berhasil > 0 {
            await muat()
        }
    }

    // MARK: - Daftar sesi

    var sesiHariIni: [SesiStrongPointHariIni] {
        let tanggal = tanggalHariIni()
        return jadwal
            .filter { $0.tanggal == tanggal }
            .sorted {
                (WaktuWITA.menit($0.jamMulai) ?? 0) < (WaktuWITA.menit($1.jamMulai) ?? 0)
            }
            .map { status(untuk: $0) }
    }

    func status(untuk jadwal: JadwalPhSaya) -> SesiStrongPointHariIni {
        let server = absensi.filter { $0.jadwalPhId == jadwal.id }
        let antreanSesi = antrean.filter { $0.jadwalPhId == jadwal.id }

        let masukServer = server
            .filter { $0.jenis == "masuk" }
            .min { waktuServer($0) < waktuServer($1) }
        let pulangServer = server
            .filter { $0.jenis == "pulang" }
            .max { waktuServer($0) < waktuServer($1) }

        let masukAntrean = masukServer == nil
            ? antreanSesi.filter { $0.jenis == "masuk" }.min { $0.dibuatPada < $1.dibuatPada }
            : nil
        let pulangAntrean = pulangServer == nil
            ? antreanSesi.filter { $0.jenis == "pulang" }.max { $0.dibuatPada < $1.dibuatPada }
            : nil

        let adaMasuk = masukServer != nil || masukAntrean != nil
        let adaPulang = pulangServer != nil || pulangAntrean != nil
        let menungguKirim = masukAntrean != nil || pulangAntrean != nil

        let jamMasuk = masukServer?.jam
            ?? masukAntrean.flatMap { WaktuWITA.jamDariISO($0.capturedAt) }
        let jamPulang = pulangServer?.jam
            ?? pulangAntrean.flatMap { WaktuWITA.jamDariISO($0.capturedAt) }

        let menitSekarang = WaktuWITA.menitSekarang(sekarang())
        let tanggalSama = jadwal.tanggal == tanggalHariIni()
        let mulai = WaktuWITA.menit(jadwal.jamMulai)
        let selesai = WaktuWITA.menit(jadwal.jamSelesai)
        let bukaCheckIn = mulai.map { $0 - 30 }

        let jendelaCheckIn = tanggalSama
            && !adaMasuk
            && !adaPulang
            && (bukaCheckIn.map { menitSekarang >= $0 } ?? false)
            && (selesai.map { menitSekarang <= $0 } ?? false)
        let bisaPulang = tanggalSama && adaMasuk && !adaPulang
        let bisaMasuk = jendelaCheckIn

        let alasan: String?
        if adaMasuk && adaPulang {
            alasan = nil
        } else if !tanggalSama {
            alasan = "Jadwal bukan untuk hari ini"
        } else if adaMasuk {
            alasan = nil
        } else if let bukaCheckIn, let selesai {
            if menitSekarang < bukaCheckIn {
                alasan = "Check-in dibuka pukul \(WaktuWITA.formatMenit(bukaCheckIn))"
            } else if menitSekarang > selesai {
                alasan = "Sesi sudah berakhir pukul \(jadwal.jamSelesai)"
            } else {
                alasan = "Check-in belum dapat dilakukan"
            }
        } else {
            alasan = "Jam sesi tidak valid"
        }

        let titikNama = [masukServer?.strongPointNama, pulangServer?.strongPointNama]
            .compactMap { $0 }
            .first { !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
            ?? jadwal.strongPointNama

        return SesiStrongPointHariIni(
            jadwal: jadwal,
            jamMasuk: jamMasuk,
            jamPulang: jamPulang,
            menitTelat: masukServer?.menitTelat ?? 0,
            menitPulangCepat: pulangServer?.menitPulangCepat ?? 0,
            adaMasuk: adaMasuk,
            adaPulang: adaPulang,
            menungguKirim: menungguKirim,
            bisaMasuk: bisaMasuk,
            bisaPulang: bisaPulang,
            alasan: alasan,
            titikNama: titikNama
        )
    }

    // MARK: - Wizard

    func pilihSesi(_ sesi: JadwalPhSaya, jenis: String) {
        guard jenis == "masuk" || jenis == "pulang" else { return }
        let status = status(untuk: sesi)
        guard jenis == "masuk" ? status.bisaMasuk : status.bisaPulang else {
            galat = status.alasan ?? "Aksi strong point belum dapat dilakukan"
            return
        }

        galat = nil
        galatLokasi = nil
        galatFoto = nil
        pesanSukses = nil
        sesiDipilih = sesi
        self.jenis = jenis
        lanjutStatus = "selesai"
        lat = nil
        lng = nil
        akurasi = nil
        fotoBase64 = nil
        ukuranFotoKb = nil
        liveness = nil
        halaman = .lokasi
    }

    func ambilLokasi() async {
        guard !mengambilLokasi else { return }
        mengambilLokasi = true
        galatLokasi = nil
        defer { mengambilLokasi = false }

        do {
            let lokasi = try await locationService.ambilLokasi()
            perbaruiLokasi(
                latitude: lokasi.coordinate.latitude,
                longitude: lokasi.coordinate.longitude,
                akurasi: lokasi.horizontalAccuracy
            )
        } catch {
            galatLokasi = (error as? LocalizedError)?.errorDescription
                ?? error.localizedDescription
        }
    }

    /// Dipisah agar dapat diuji tanpa CoreLocation.
    func perbaruiLokasi(latitude: Double, longitude: Double, akurasi: Double) {
        lat = latitude
        lng = longitude
        self.akurasi = akurasi.isFinite ? max(0, akurasi) : 0
    }

    func lanjutKeSelfie() {
        guard bolehLanjutLokasi else { return }
        galatLokasi = nil
        halaman = .selfie
    }

    func terimaSelfie(_ hasil: HasilSelfie, liveness: HasilLiveness) {
        fotoBase64 = hasil.base64
        ukuranFotoKb = hasil.ukuranKb
        self.liveness = liveness
        galatFoto = nil
    }

    func hapusSelfie() {
        fotoBase64 = nil
        ukuranFotoKb = nil
        liveness = nil
        galatFoto = nil
    }

    func kirim() async {
        guard bolehKirim, let request = buatRequest(isOffline: false) else {
            return
        }

        mengirim = true
        galat = nil
        defer { mengirim = false }

        do {
            _ = try await strongPoint.kirim(request)
            if jenis == "pulang" {
                if bisaLanjut && lanjutStatus == "dinas_kantor" {
                    pesanSukses = "Check-out Strong Point tercatat. Lanjut Dinas Kantor: jangan lupa check-out di kantor di akhir hari."
                } else if bisaLanjut && lanjutStatus == "dinas_luar" {
                    pesanSukses = "Check-out Strong Point tercatat. Lanjut Dinas Luar: jangan lupa check-out Dinas Luar di akhir tugas."
                } else {
                    pesanSukses = "Check-out Strong Point berhasil dicatat."
                }
            } else {
                pesanSukses = "Check-in Strong Point berhasil dicatat."
            }
            halaman = .selesai
            onSelesai()
        } catch let error as ApiError {
            if case .network = error {
                await simpanKeAntrean(request)
            } else {
                galat = error.errorDescription
            }
        } catch {
            galat = error.localizedDescription
        }
    }

    func kembali() {
        galat = nil
        galatLokasi = nil
        galatFoto = nil
        switch halaman {
        case .lokasi:
            bersihkanPilihan()
            halaman = .daftar
        case .selfie:
            halaman = .lokasi
        case .daftar, .selesai:
            halaman = .daftar
        }
    }

    func selesai() async {
        bersihkanPilihan()
        pesanSukses = nil
        halaman = .daftar
        await muat()
    }

    // MARK: - Validasi

    /// Titik yang dipakai validasi radius: titik penempatan terdekat untuk jadwal
    /// `sesuai_penempatan`, atau titik jadwal untuk jadwal biasa.
    private var titikAktif: TitikPenempatan? {
        guard let sesiDipilih else { return nil }
        guard !sesiDipilih.titikPenempatan.isEmpty else {
            return TitikPenempatan(
                id: sesiDipilih.strongPointId.isEmpty ? sesiDipilih.id : sesiDipilih.strongPointId,
                nama: sesiDipilih.strongPointNama,
                latitude: sesiDipilih.latitude,
                longitude: sesiDipilih.longitude,
                radiusM: sesiDipilih.radiusM
            )
        }
        guard let lat, let lng else { return nil }
        return sesiDipilih.titikPenempatan.min {
            jarakKe($0, lat: lat, lng: lng) < jarakKe($1, lat: lat, lng: lng)
        }
    }

    private func jarakKe(_ titik: TitikPenempatan, lat: Double, lng: Double) -> Double {
        GeoMath.jarakMeter(
            latitude1: lat,
            longitude1: lng,
            latitude2: titik.latitude,
            longitude2: titik.longitude
        )
    }

    var jarakMeter: Double? {
        guard let titikAktif, let lat, let lng else { return nil }
        return GeoMath.jarakMeter(
            latitude1: lat,
            longitude1: lng,
            latitude2: titikAktif.latitude,
            longitude2: titikAktif.longitude
        )
    }

    var dalamRadius: Bool {
        guard let jarakMeter, let titikAktif else { return false }
        return GeoMath.dalamRadius(
            jarakMeter: jarakMeter,
            akurasiMeter: akurasi ?? 0,
            radiusMeter: titikAktif.radiusM
        )
    }

    /// Nama titik aktual setelah GPS tersedia; sebelum itu label jadwal
    /// ("Sesuai penempatan" untuk jadwal sesuai penempatan).
    var namaTitik: String? {
        titikAktif?.nama ?? sesiDipilih?.strongPointNama
    }

    var labelRadius: String? {
        guard let sesiDipilih else { return nil }
        if let titikAktif {
            return "\(titikAktif.radiusM) meter"
        }
        if sesiDipilih.sesuaiPenempatan {
            return "Sesuai titik penempatan"
        }
        return "\(sesiDipilih.radiusM) meter"
    }

    var bolehLanjutLokasi: Bool {
        !mengambilLokasi
            && lat != nil
            && lng != nil
            && dalamRadius
            && aksiMasihValid
    }

    var bolehKirim: Bool {
        bolehLanjutLokasi && fotoBase64 != nil && !mengirim
    }

    var aksiMasihValid: Bool {
        guard let sesiDipilih else { return false }
        let status = status(untuk: sesiDipilih)
        return jenis == "masuk" ? status.bisaMasuk : status.bisaPulang
    }

    var judulAksi: String {
        jenis == "pulang" ? "Check-out" : "Check-in"
    }

    /// Pilihan lanjutan hanya untuk check-out strong point pagi.
    var bisaLanjut: Bool {
        guard jenis == "pulang", let sesi = sesiDipilih else { return false }
        return sesi.sesi == "pagi" || (sesi.sesi == nil && sesi.jamMulai < "12:00")
    }

    func pilihLanjut(_ nilai: String) {
        guard ["selesai", "dinas_kantor", "dinas_luar"].contains(nilai) else { return }
        lanjutStatus = nilai
    }

    var titikPeta: TitikDinas? {
        guard let titikAktif else { return nil }
        return TitikDinas(
            id: titikAktif.id,
            nama: titikAktif.nama,
            latitude: titikAktif.latitude,
            longitude: titikAktif.longitude,
            radiusM: titikAktif.radiusM
        )
    }

    // MARK: - Internal

    private func buatRequest(isOffline: Bool) -> AbsensiPhRequest? {
        guard let sesiDipilih, let lat, let lng else { return nil }
        return AbsensiPhRequest(
            clientUuid: UUID().uuidString,
            jadwalPhId: sesiDipilih.id,
            jenis: jenis,
            capturedAt: WaktuISO.string(from: sekarang()),
            latitude: lat,
            longitude: lng,
            akurasiM: akurasi,
            isMockSuspect: false,
            isOffline: isOffline,
            fotoBase64: fotoBase64,
            lanjutStatus: jenis == "pulang" && bisaLanjut && lanjutStatus != "selesai"
                ? lanjutStatus
                : nil,
            livenessPassed: liveness?.lulus,
            livenessChallenge: liveness?.tantangan,
            livenessSkor: liveness?.skor
        )
    }

    private func simpanKeAntrean(_ request: AbsensiPhRequest) async {
        await queue.tambah(request)
        pesanSukses = "Strong point disimpan di perangkat dan akan dikirim otomatis."
        halaman = .selesai
        antrean = await queue.daftar()
        onSelesai()
    }

    private func bersihkanPilihan() {
        sesiDipilih = nil
        jenis = "masuk"
        lanjutStatus = "selesai"
        lat = nil
        lng = nil
        akurasi = nil
        fotoBase64 = nil
        ukuranFotoKb = nil
        liveness = nil
        galat = nil
        galatLokasi = nil
        galatFoto = nil
    }

    private func waktuServer(_ item: AbsensiPh) -> Date {
        WaktuWITA.dateDariISO(item.capturedAt) ?? .distantPast
    }

    private func pesan(_ error: Error) -> String {
        if let api = error as? ApiError {
            return api.errorDescription ?? "Terjadi kesalahan"
        }
        return error.localizedDescription
    }

    private func adalahGangguanJaringan(_ error: Error) -> Bool {
        if let api = error as? ApiError, case .network = api {
            return true
        }
        return false
    }
}
