import Foundation

/// Entri antrean absensi offline.
struct AbsensiAntrean: Codable, Identifiable, Sendable, Equatable {
    let clientUuid: String
    let jenis: String
    let statusKehadiran: String
    let piketJenis: String?
    let capturedAt: String
    let latitude: Double?
    let longitude: Double?
    let akurasiM: Double?
    let isMockSuspect: Bool
    let fotoBase64: String?
    let kodeTitik: String?
    let kodeApel: String?
    let checkoutLuar: Bool?
    let livenessPassed: Bool?
    let livenessChallenge: String?
    let livenessSkor: Double?
    let dibuatPada: Int64

    var id: String { clientUuid }

    init(
        clientUuid: String,
        jenis: String,
        statusKehadiran: String,
        piketJenis: String? = nil,
        capturedAt: String,
        latitude: Double?,
        longitude: Double?,
        akurasiM: Double?,
        isMockSuspect: Bool,
        fotoBase64: String?,
        kodeTitik: String?,
        kodeApel: String?,
        checkoutLuar: Bool? = nil,
        livenessPassed: Bool? = nil,
        livenessChallenge: String? = nil,
        livenessSkor: Double? = nil,
        dibuatPada: Int64 = Int64(Date().timeIntervalSince1970 * 1000)
    ) {
        self.clientUuid = clientUuid
        self.jenis = jenis
        self.statusKehadiran = statusKehadiran
        self.piketJenis = piketJenis
        self.capturedAt = capturedAt
        self.latitude = latitude
        self.longitude = longitude
        self.akurasiM = akurasiM
        self.isMockSuspect = isMockSuspect
        self.fotoBase64 = fotoBase64
        self.kodeTitik = kodeTitik
        self.kodeApel = kodeApel
        self.checkoutLuar = checkoutLuar
        self.livenessPassed = livenessPassed
        self.livenessChallenge = livenessChallenge
        self.livenessSkor = livenessSkor
        self.dibuatPada = dibuatPada
    }

    init(request: AbsensiRequest) {
        self.init(
            clientUuid: request.clientUuid,
            jenis: request.jenis,
            statusKehadiran: request.statusKehadiran,
            piketJenis: request.piketJenis,
            capturedAt: request.capturedAt,
            latitude: request.latitude,
            longitude: request.longitude,
            akurasiM: request.akurasiM,
            isMockSuspect: request.isMockSuspect,
            fotoBase64: request.fotoBase64,
            kodeTitik: request.kodeTitik,
            kodeApel: request.kodeApel,
            checkoutLuar: request.checkoutLuar,
            livenessPassed: request.livenessPassed,
            livenessChallenge: request.livenessChallenge,
            livenessSkor: request.livenessSkor
        )
    }

    func request(deviceId: String?) -> AbsensiRequest {
        AbsensiRequest(
            clientUuid: clientUuid,
            jenis: jenis,
            statusKehadiran: statusKehadiran,
            capturedAt: capturedAt,
            latitude: latitude,
            longitude: longitude,
            akurasiM: akurasiM,
            isMockSuspect: isMockSuspect,
            isOffline: true,
            deviceId: deviceId,
            fotoBase64: fotoBase64,
            kodeTitik: kodeTitik,
            kodeApel: kodeApel,
            checkoutLuar: checkoutLuar,
            piketJenis: piketJenis,
            livenessPassed: livenessPassed,
            livenessChallenge: livenessChallenge,
            livenessSkor: livenessSkor
        )
    }
}

/// Penyimpanan antrean absensi di Application Support.
actor AbsensiQueueStore {
    private let fileURL: URL
    private let encoder = JSONEncoder()
    private let decoder = JSONDecoder()

    init(fileURL: URL? = nil) {
        if let fileURL {
            self.fileURL = fileURL
        } else {
            let folder = FileManager.default.urls(
                for: .applicationSupportDirectory,
                in: .userDomainMask
            ).first ?? FileManager.default.temporaryDirectory
            self.fileURL = folder
                .appendingPathComponent("SiapBali", isDirectory: true)
                .appendingPathComponent("antrean-absensi.json")
        }
    }

    func daftar() -> [AbsensiAntrean] {
        guard let data = try? Data(contentsOf: fileURL) else {
            return []
        }
        return (try? decoder.decode([AbsensiAntrean].self, from: data)) ?? []
    }

    func jumlah() -> Int {
        daftar().count
    }

    func tambah(_ item: AbsensiAntrean) {
        var daftar = daftar()
        daftar.removeAll { $0.clientUuid == item.clientUuid }
        daftar.append(item)
        simpan(daftar)
    }

    func hapus(_ clientUuid: String) {
        simpan(daftar().filter { $0.clientUuid != clientUuid })
    }

    func kosongkan() {
        simpan([])
    }

    private func simpan(_ daftar: [AbsensiAntrean]) {
        guard let data = try? encoder.encode(daftar) else {
            return
        }
        let folder = fileURL.deletingLastPathComponent()
        try? FileManager.default.createDirectory(
            at: folder,
            withIntermediateDirectories: true
        )
        try? data.write(to: fileURL, options: .atomic)
        try? FileManager.default.setAttributes(
            [.protectionKey: FileProtectionType.completeUntilFirstUserAuthentication],
            ofItemAtPath: fileURL.path
        )
        var values = URLResourceValues()
        values.isExcludedFromBackup = true
        var url = fileURL
        try? url.setResourceValues(values)
    }
}

struct HasilSinkron: Sendable, Equatable {
    let berhasil: Int
    let ditolak: Int
}

/// Mengirim antrean absensi offline secara berurutan.
actor AbsensiQueueService {
    private let api: ApiClient
    private let session: SessionStore
    private let store: AbsensiQueueStore

    init(api: ApiClient, session: SessionStore, store: AbsensiQueueStore) {
        self.api = api
        self.session = session
        self.store = store
    }

    func tambah(_ request: AbsensiRequest) async {
        await store.tambah(AbsensiAntrean(request: request))
    }

    func hapus(_ clientUuid: String) async {
        await store.hapus(clientUuid)
    }

    func daftar() async -> [AbsensiAntrean] {
        await store.daftar()
    }

    func jumlah() async -> Int {
        await store.jumlah()
    }

    func kosongkan() async {
        await store.kosongkan()
    }

    func sinkronkan() async -> HasilSinkron {
        var berhasil = 0
        var ditolak = 0
        let deviceId = await session.deviceID()

        for item in await store.daftar() {
            let request = item.request(deviceId: deviceId)
            do {
                let body = try await api.encode(request)
                let _: AbsensiResponse = try await api.request(.absensi, body: body)
                await store.hapus(item.clientUuid)
                berhasil += 1
            } catch let error as ApiError {
                let pesan = error.errorDescription?.lowercased() ?? ""
                let ditolakMock = error.statusCode == 422
                    && (pesan.contains("tiruan") || pesan.contains("mock"))
                if ditolakMock {
                    await store.hapus(item.clientUuid)
                    ditolak += 1
                }
                // Gangguan lain dipertahankan untuk dicoba lagi.
            } catch {
                // Gangguan jaringan/IO: antrean tetap disimpan.
            }
        }

        return HasilSinkron(berhasil: berhasil, ditolak: ditolak)
    }
}
