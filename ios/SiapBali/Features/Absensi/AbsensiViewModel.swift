import Combine
import Foundation

struct OpsiStatusAbsensi: Identifiable, Equatable {
    let kode: String
    let label: String
    let keterangan: String
    let ikon: String

    var id: String { kode }
}

@MainActor
final class AbsensiViewModel: ObservableObject {
    enum Halaman: Equatable {
        case beranda
        case status
        case piket
        case scan
        case lokasi
        case selfie
        case selesai
    }

    static let daftarStatus: [OpsiStatusAbsensi] = [
        OpsiStatusAbsensi(
            kode: "dinas_kantor",
            label: "Dinas Kantor",
            keterangan: "Wajib di dalam radius kantor",
            ikon: "building.2.fill"
        ),
        OpsiStatusAbsensi(
            kode: "dinas_luar",
            label: "Dinas Luar",
            keterangan: "Wajib check-in dan check-out",
            ikon: "figure.walk"
        ),
        OpsiStatusAbsensi(
            kode: "piket",
            label: "Piket / Shift",
            keterangan: "8/12/24 jam, bebas, atau lepas dinas",
            ikon: "clock.fill"
        ),
        OpsiStatusAbsensi(
            kode: "pendidikan",
            label: "Pendidikan",
            keterangan: "Khusus personel pendidikan",
            ikon: "graduationcap.fill"
        ),
        OpsiStatusAbsensi(
            kode: "operasi",
            label: "Operasi / Pam",
            keterangan: "Boleh di luar radius kantor",
            ikon: "shield.fill"
        ),
        OpsiStatusAbsensi(
            kode: "cuti",
            label: "Cuti",
            keterangan: "Cukup satu catatan per hari",
            ikon: "calendar"
        ),
        OpsiStatusAbsensi(
            kode: "izin",
            label: "Izin",
            keterangan: "Cukup satu catatan per hari",
            ikon: "doc.text.fill"
        ),
        OpsiStatusAbsensi(
            kode: "sakit",
            label: "Sakit",
            keterangan: "Cukup satu catatan per hari",
            ikon: "cross.case.fill"
        )
    ]

    /// Pilihan sub-status setelah memilih Piket / Shift.
    static let daftarPiket: [OpsiStatusAbsensi] = [
        OpsiStatusAbsensi(
            kode: "delapan_jam",
            label: "Piket 8 Jam",
            keterangan: "Check-out maksimal 9 jam",
            ikon: "clock.fill"
        ),
        OpsiStatusAbsensi(
            kode: "dua_belas_jam",
            label: "Piket 12 Jam",
            keterangan: "Check-out maksimal 13 jam",
            ikon: "clock.fill"
        ),
        OpsiStatusAbsensi(
            kode: "dua_puluh_empat_jam",
            label: "Piket 24 Jam",
            keterangan: "Check-out maksimal 25 jam",
            ikon: "clock.fill"
        ),
        OpsiStatusAbsensi(
            kode: "bebas",
            label: "Piket Bebas",
            keterangan: "Cukup check-in, tanpa radius",
            ikon: "clock.badge.checkmark"
        ),
        OpsiStatusAbsensi(
            kode: "lepas_dinas",
            label: "Lepas Dinas",
            keterangan: "Cukup check-in dan selfie",
            ikon: "figure.walk"
        )
    ]

    private let absensi: any AbsensiProviding
    private let queue: AbsensiQueueService
    private let session: SessionStore
    private let onSelesai: () -> Void
    private let onBukaStrong: () -> Void

    let locationService = LocationService()

    @Published private(set) var halaman: Halaman = .beranda
    @Published private(set) var konteks: KonteksAbsensi?
    @Published private(set) var memuatKonteks = false
    @Published private(set) var status: String?
    @Published private(set) var piketJenis: String?
    @Published private(set) var checkoutLuar = false
    @Published private(set) var checkout = false
    @Published private(set) var jenis = "masuk"
    @Published private(set) var kodeQr: String?
    @Published private(set) var jenisQr: String?
    @Published private(set) var titikApel: TitikApel?
    @Published private(set) var apelOffline = false
    @Published private(set) var mencariApel = false
    @Published private(set) var lat: Double?
    @Published private(set) var lng: Double?
    @Published private(set) var akurasi: Double?
    @Published private(set) var titikTerdekat: TitikTerdekatResponse?
    @Published private(set) var mengambilLokasi = false
    @Published private(set) var offlineLokasi = false
    @Published private(set) var fotoBase64: String?
    @Published private(set) var ukuranFotoKb: Int?
    @Published private(set) var liveness: HasilLiveness?
    @Published private(set) var mengirim = false
    @Published private(set) var pesanSukses: String?

    @Published var galat: String?
    @Published var galatQr: String?
    @Published var galatLokasi: String?
    @Published var galatFoto: String?

    init(
        absensi: any AbsensiProviding,
        queue: AbsensiQueueService,
        session: SessionStore,
        onSelesai: @escaping () -> Void,
        onBukaStrong: @escaping () -> Void
    ) {
        self.absensi = absensi
        self.queue = queue
        self.session = session
        self.onSelesai = onSelesai
        self.onBukaStrong = onBukaStrong
    }

    func muatKonteks() async {
        memuatKonteks = true
        galat = nil
        defer { memuatKonteks = false }
        do {
            konteks = try await absensi.konteks()
        } catch {
            konteks = nil
            galat = pesan(error)
        }
    }

    func mulai() async {
        galat = nil
        galatQr = nil
        galatLokasi = nil
        galatFoto = nil
        pesanSukses = nil
        kodeQr = nil
        jenisQr = nil
        titikApel = nil
        apelOffline = false
        mencariApel = false
        piketJenis = nil
        checkoutLuar = false
        fotoBase64 = nil
        liveness = nil
        ukuranFotoKb = nil
        lat = nil
        lng = nil
        akurasi = nil
        titikTerdekat = nil
        offlineLokasi = false

        if konteks == nil {
            await muatKonteks()
        }
        guard let konteks else {
            galat = "Konteks absensi belum tersedia. Periksa koneksi lalu coba lagi."
            return
        }
        if konteks.aksi == "selesai" {
            halaman = .beranda
            return
        }
        if konteks.aksi == "checkout" {
            guard let statusTerkunci = konteks.statusTerkunci else {
                halaman = .beranda
                galat = "Status check-out tidak tersedia. Muat ulang konteks absensi."
                return
            }
            checkout = true
            jenis = "pulang"
            status = statusTerkunci
            piketJenis = statusTerkunci == "piket" ? konteks.piketJenisTerkunci : nil
            if statusTerkunci == "ph" {
                halaman = .beranda
                galat = "Check-out PH dilakukan melalui menu Strong Point."
                return
            }
            if statusTerkunci == "dinas_kantor" {
                halaman = .scan
            } else {
                halaman = .lokasi
            }
            return
        }
        if konteks.strongTerbuka {
            halaman = .beranda
            galat = "Sesi strong point sedang berjalan. Selesaikan melalui menu Strong Point."
            return
        }

        checkout = false
        jenis = "masuk"
        status = nil
        piketJenis = nil
        halaman = .status
    }

    func pilihStatus(_ kode: String) {
        guard opsiAktif(kode) else { return }
        bersihkanPilihan()
        checkout = false
        jenis = "masuk"
        if kode == "piket" {
            status = nil
            halaman = .piket
            return
        }
        status = kode
        halaman = kode == "dinas_kantor"
            ? .scan
            : (["cuti", "izin", "sakit", "pendidikan", "lepas_dinas"].contains(kode)
                ? .selfie
                : .lokasi)
    }

    /// Pilih sub-status piket dari wizard (8/12/24 jam, bebas, atau lepas dinas).
    func pilihPiket(_ kode: String) {
        guard opsiAktif(kode == "lepas_dinas" ? "lepas_dinas" : "piket") else { return }
        bersihkanPilihan()
        checkout = false
        jenis = "masuk"
        if kode == "lepas_dinas" {
            status = "lepas_dinas"
            piketJenis = nil
            halaman = .selfie
        } else {
            guard AbsensiViewModel.daftarPiket.contains(where: { $0.kode == kode }) else {
                return
            }
            status = "piket"
            piketJenis = kode
            halaman = .lokasi
        }
    }

    private func bersihkanPilihan() {
        piketJenis = nil
        checkoutLuar = false
        kodeQr = nil
        jenisQr = nil
        titikApel = nil
        apelOffline = false
        galatQr = nil
        galatLokasi = nil
    }

    /// Check-out Dinas Kantor di luar kantor (tugas luar), tetap satu siklus DK.
    func checkoutDiLuarKantor() {
        guard bisaCheckoutLuar else { return }
        bersihkanPilihan()
        checkout = true
        jenis = "pulang"
        status = "dinas_kantor"
        piketJenis = nil
        checkoutLuar = true
        lat = nil
        lng = nil
        akurasi = nil
        titikTerdekat = nil
        offlineLokasi = false
        hapusSelfie()
        halaman = .lokasi
    }

    var bisaCheckoutLuar: Bool {
        checkout && status == "dinas_kantor" && !checkoutLuar
            && (konteks?.bisaCheckoutLuar == true || konteks?.bisaAlihDinasLuar == true)
    }

    func kembali() {
        galat = nil
        galatQr = nil
        galatLokasi = nil
        switch halaman {
        case .status:
            halaman = .beranda
        case .piket:
            halaman = .status
        case .scan:
            halaman = checkout ? .beranda : .status
        case .lokasi:
            if perluScan {
                halaman = .scan
            } else if checkout {
                halaman = .beranda
            } else {
                halaman = status == "piket" ? .piket : .status
            }
        case .selfie:
            if butuhLokasi {
                halaman = .lokasi
            } else if checkout {
                halaman = .beranda
            } else {
                halaman = status == "lepas_dinas" ? .piket : .status
            }
        case .beranda, .selesai:
            halaman = .beranda
        }
    }

    func lanjutKeLokasi() {
        galatQr = nil
        halaman = .lokasi
    }

    func lanjutKeSelfie() {
        galatLokasi = nil
        halaman = .selfie
    }

    func prosesQr(_ isi: String) async {
        guard let qr = QrParser.parse(isi) else {
            resetQr()
            galatQr = "QR tidak dikenali. Pindai QR resmi titik dinas atau titik apel SIAP Bali."
            return
        }
        await pasangQr(qr)
    }

    func gunakanKodeManual(_ kode: String, apel: Bool) async {
        jenisQr = apel ? "apel" : nil
        guard let qr = QrParser.manual(kode: kode, apel: apel) else {
            resetQr()
            galatQr = "Kode harus 12 karakter hex (0–9, A–F)."
            return
        }
        await pasangQr(qr)
    }

    func ambilLokasi() async {
        guard !mengambilLokasi else { return }
        mengambilLokasi = true
        galatLokasi = nil
        offlineLokasi = false
        defer { mengambilLokasi = false }

        do {
            let lokasi = try await locationService.ambilLokasi()
            lat = lokasi.coordinate.latitude
            lng = lokasi.coordinate.longitude
            akurasi = max(0, lokasi.horizontalAccuracy)

            guard let lat, let lng, let akurasi else { return }
            do {
                titikTerdekat = try await absensi.titikTerdekat(
                    latitude: lat,
                    longitude: lng,
                    akurasi: akurasi
                )
            } catch let error as ApiError {
                if case .network = error {
                    offlineLokasi = true
                    titikTerdekat = nil
                } else {
                    galatLokasi = error.errorDescription
                }
            } catch {
                galatLokasi = error.localizedDescription
            }
        } catch {
            galatLokasi = (error as? LocalizedError)?.errorDescription
                ?? error.localizedDescription
        }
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
        guard bolehKirim,
              let request = await buatRequest(isOffline: false) else {
            return
        }
        mengirim = true
        galat = nil
        defer { mengirim = false }

        do {
            let respons = try await absensi.kirim(request)
            if checkoutLuar {
                pesanSukses = "Check-out di luar kantor tercatat. Terima kasih telah melaksanakan tugas hari ini."
            } else if respons.aksi == "checkout" {
                pesanSukses = "Terima kasih telah melaksanakan tugas hari ini."
            } else {
                pesanSukses = "Selamat bertugas"
            }
            halaman = .selesai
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

    func selesai() {
        onSelesai()
    }

    func bukaStrongPoint() {
        onBukaStrong()
    }

    func reset() {
        halaman = .beranda
        status = nil
        piketJenis = nil
        checkoutLuar = false
        checkout = false
        jenis = "masuk"
        kodeQr = nil
        jenisQr = nil
        titikApel = nil
        apelOffline = false
        mencariApel = false
        lat = nil
        lng = nil
        akurasi = nil
        titikTerdekat = nil
        offlineLokasi = false
        fotoBase64 = nil
        liveness = nil
        ukuranFotoKb = nil
        pesanSukses = nil
        galat = nil
        galatQr = nil
        galatLokasi = nil
        galatFoto = nil
    }

    // MARK: - Aturan status

    var perluScan: Bool {
        status == "dinas_kantor" && !checkoutLuar
    }

    var butuhLokasi: Bool {
        guard let status else { return true }
        return !["cuti", "izin", "sakit", "pendidikan", "lepas_dinas"].contains(status)
    }

    var butuhRadius: Bool {
        (status == "dinas_kantor" && !checkoutLuar)
            || (status == "piket" && piketJenis != "bebas")
    }

    var wajibSelfie: Bool {
        guard let status else { return false }
        return !["cuti", "izin", "sakit"].contains(status)
    }

    func opsiAktif(_ kode: String) -> Bool {
        guard let konteks else {
            return kode != "ph" && kode != "pendidikan"
        }
        if konteks.aksi == "selesai" {
            return false
        }
        switch kode {
        case "dinas_kantor":
            return !konteks.adaJadwalStrongPagi
                && !konteks.strongTerbuka
                && dalamJamKantor(konteks)
        case "pendidikan":
            return konteks.bolehPendidikan
        case "ph", "libur_nasional", "tanpa_keterangan":
            return false
        default:
            return true
        }
    }

    func alasanTidakAktif(_ kode: String) -> String? {
        guard let konteks else {
            return "Konteks absensi belum tersedia"
        }
        if konteks.aksi == "selesai" {
            return "Absensi hari ini sudah lengkap"
        }
        switch kode {
        case "dinas_kantor":
            if konteks.adaJadwalStrongPagi {
                return "Hari ini wajib strong point pagi"
            }
            if konteks.strongTerbuka {
                return "Sesi strong point sedang berjalan"
            }
            if !dalamJamKantor(konteks) {
                return "Di luar jam \(konteks.bukaKantor)–\(konteks.tutupKantor)"
            }
            return nil
        case "ph":
            return "Gunakan menu Strong Point"
        case "pendidikan":
            return konteks.bolehPendidikan
                ? nil
                : "Hanya untuk personel yang ditandai sedang pendidikan"
        case "libur_nasional", "tanpa_keterangan":
            return "Tidak dapat dipilih dari aplikasi"
        default:
            return nil
        }
    }

    private func dalamJamKantor(_ konteks: KonteksAbsensi) -> Bool {
        konteks.jam >= konteks.bukaKantor && konteks.jam <= konteks.tutupKantor
    }

    // MARK: - QR dan radius

    var daftarKodeQr: [TitikDinas] {
        (titikTerdekat?.titik ?? []).filter { !($0.kode ?? "").isEmpty }
    }

    var titikQrCocok: TitikDinas? {
        guard jenisQr == "titik", let kodeQr else { return nil }
        let daftar = daftarKodeQr
        guard !daftar.isEmpty else { return nil }
        if let id = titikTerdekat?.terdekat.titikId,
           let terdekat = daftar.first(where: { $0.id == id }) {
            return terdekat.kode?.caseInsensitiveCompare(kodeQr) == .orderedSame
                ? terdekat
                : nil
        }
        return daftar.first {
            $0.kode?.caseInsensitiveCompare(kodeQr) == .orderedSame
        }
    }

    var qrValid: Bool {
        guard kodeQr != nil else { return false }
        if jenisQr == "apel" {
            return titikApel != nil || apelOffline
        }
        if daftarKodeQr.isEmpty {
            return true
        }
        return titikQrCocok != nil
    }

    var jarakKantor: Double? {
        titikTerdekat?.terdekat.jarakM
    }

    var dalamRadiusKantor: Bool {
        titikTerdekat?.terdekat.dalamRadius == true
    }

    var jarakApel: Double? {
        guard let lat, let lng, let titikApel else { return nil }
        return GeoMath.jarakMeter(
            latitude1: lat,
            longitude1: lng,
            latitude2: titikApel.latitude,
            longitude2: titikApel.longitude
        )
    }

    var dalamRadiusApel: Bool {
        guard let jarakApel, let titikApel else { return false }
        return jarakApel <= Double(titikApel.radiusM)
    }

    var dalamRadius: Bool {
        if jenisQr == "apel", titikApel != nil {
            return dalamRadiusApel
        }
        return dalamRadiusKantor
    }

    var jarakTampil: Double? {
        if jenisQr == "apel", titikApel != nil {
            return jarakApel
        }
        return jarakKantor
    }

    var radiusTampil: Int? {
        if jenisQr == "apel", let titikApel {
            return titikApel.radiusM
        }
        return titikTerdekat?.terdekat.radiusM
    }

    var namaTitik: String? {
        if jenisQr == "apel", let titikApel {
            return titikApel.nama
        }
        return titikTerdekat?.terdekat.titikNama
    }

    var titikPeta: TitikDinas? {
        if jenisQr == "apel", let titikApel {
            return titikApel.sebagaiTitikDinas
        }
        if let id = titikTerdekat?.terdekat.titikId,
           let titik = titikTerdekat?.titik.first(where: { $0.id == id }) {
            return titik
        }
        return titikTerdekat?.titik.min {
            ($0.jarakM ?? .greatestFiniteMagnitude)
                < ($1.jarakM ?? .greatestFiniteMagnitude)
        }
    }

    var bolehLanjutLokasi: Bool {
        !mengambilLokasi
            && (lat != nil || !butuhLokasi)
            && (!butuhRadius || dalamRadius || offlineLokasi)
            && (!perluScan || qrValid)
    }

    var bolehKirim: Bool {
        status != nil
            && (lat != nil || !butuhLokasi)
            && (!butuhRadius || dalamRadius || offlineLokasi)
            && (!perluScan || qrValid)
            && (!wajibSelfie || fotoBase64 != nil)
            && !mengirim
    }

    var judulAksi: String {
        checkout ? "Check-out" : "Check-in"
    }

    var perluArahStrong: Bool {
        guard let konteks else { return false }
        return konteks.strongTerbuka
            || (konteks.aksi == "checkout" && konteks.statusTerkunci == "ph")
    }

    // MARK: - Internal

    private func pasangQr(_ qr: QrAbsensi) async {
        if qr.apel && checkout {
            resetQr()
            galatQr = "QR titik apel hanya untuk check-in. Check-out dilakukan di titik dinas."
            return
        }

        kodeQr = qr.kode
        jenisQr = qr.apel ? "apel" : "titik"
        titikApel = nil
        apelOffline = false
        galatQr = nil

        if qr.apel {
            await cariTitikApel(qr.kode)
        }
    }

    private func cariTitikApel(_ kode: String) async {
        mencariApel = true
        defer { mencariApel = false }
        do {
            titikApel = try await absensi.titikApelKode(kode)
        } catch let error as ApiError {
            if case .network = error {
                apelOffline = true
            } else {
                resetQr()
                galatQr = error.errorDescription ?? "QR titik apel tidak dapat diverifikasi."
            }
        } catch {
            resetQr()
            galatQr = error.localizedDescription
        }
    }

    private func resetQr() {
        kodeQr = nil
        jenisQr = nil
        titikApel = nil
        apelOffline = false
    }

    private func buatRequest(isOffline: Bool) async -> AbsensiRequest? {
        guard let status else { return nil }
        let deviceId = await session.deviceID()
        return AbsensiRequest(
            clientUuid: UUID().uuidString,
            jenis: checkout ? "pulang" : "masuk",
            statusKehadiran: status,
            capturedAt: WaktuISO.string(from: Date()),
            latitude: lat,
            longitude: lng,
            akurasiM: akurasi,
            isMockSuspect: false,
            isOffline: isOffline,
            deviceId: deviceId,
            fotoBase64: fotoBase64,
            kodeTitik: (jenisQr == "apel" || checkoutLuar) ? nil : kodeQr,
            kodeApel: (jenisQr == "apel" && !checkoutLuar) ? kodeQr : nil,
            checkoutLuar: checkoutLuar ? true : nil,
            piketJenis: status == "piket" ? piketJenis : nil,
            livenessPassed: liveness?.lulus,
            livenessChallenge: liveness?.tantangan,
            livenessSkor: liveness?.skor
        )
    }

    private func simpanKeAntrean(_ request: AbsensiRequest) async {
        await queue.tambah(request)
        pesanSukses = checkoutLuar
            ? "Check-out di luar kantor disimpan di perangkat dan akan dikirim otomatis."
            : "Absensi disimpan di perangkat dan akan dikirim otomatis."
        halaman = .selesai
    }

    private func pesan(_ error: Error) -> String {
        if let api = error as? ApiError {
            return api.errorDescription ?? "Terjadi kesalahan"
        }
        return error.localizedDescription
    }
}
