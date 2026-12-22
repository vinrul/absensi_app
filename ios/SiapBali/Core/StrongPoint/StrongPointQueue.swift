import Foundation

/// Entri antrean strong point offline.
struct AbsensiPhAntrean: Codable, Identifiable, Sendable, Equatable {
    let clientUuid: String
    let jadwalPhId: String
    let jenis: String
    let capturedAt: String
    let latitude: Double?
    let longitude: Double?
    let akurasiM: Double?
    let isMockSuspect: Bool
    let fotoBase64: String?
    let lanjutStatus: String?
    let livenessPassed: Bool?
    let livenessChallenge: String?
    let livenessSkor: Double?
    let dibuatPada: Int64

    var id: String { clientUuid }

    init(
        clientUuid: String,
        jadwalPhId: String,
        jenis: String,
        capturedAt: String,
        latitude: Double?,
        longitude: Double?,
        akurasiM: Double?,
        isMockSuspect: Bool,
        fotoBase64: String?,
        lanjutStatus: String? = nil,
        livenessPassed: Bool? = nil,
        livenessChallenge: String? = nil,
        livenessSkor: Double? = nil,
        dibuatPada: Int64 = Int64(Date().timeIntervalSince1970 * 1000)
    ) {
        self.clientUuid = clientUuid
        self.jadwalPhId = jadwalPhId
        self.jenis = jenis
        self.capturedAt = capturedAt
        self.latitude = latitude
        self.longitude = longitude
        self.akurasiM = akurasiM
        self.isMockSuspect = isMockSuspect
        self.fotoBase64 = fotoBase64
        self.lanjutStatus = lanjutStatus
        self.livenessPassed = livenessPassed
        self.livenessChallenge = livenessChallenge
        self.livenessSkor = livenessSkor
        self.dibuatPada = dibuatPada
    }

    init(request: AbsensiPhRequest) {
        self.init(
            clientUuid: request.clientUuid,
            jadwalPhId: request.jadwalPhId,
            jenis: request.jenis,
            capturedAt: request.capturedAt,
            latitude: request.latitude,
            longitude: request.longitude,
            akurasiM: request.akurasiM,
            isMockSuspect: request.isMockSuspect,
            fotoBase64: request.fotoBase64,
            lanjutStatus: request.lanjutStatus,
            livenessPassed: request.livenessPassed,
            livenessChallenge: request.livenessChallenge,
            livenessSkor: request.livenessSkor
        )
    }

    func request() -> AbsensiPhRequest {
        AbsensiPhRequest(
            clientUuid: clientUuid,
            jadwalPhId: jadwalPhId,
            jenis: jenis,
            capturedAt: capturedAt,
            latitude: latitude,
            longitude: longitude,
            akurasiM: akurasiM,
            isMockSuspect: isMockSuspect,
            isOffline: true,
            fotoBase64: fotoBase64,
            lanjutStatus: lanjutStatus,
            livenessPassed: livenessPassed,
            livenessChallenge: livenessChallenge,
            livenessSkor: livenessSkor
        )
    }
}

/// Penyimpanan antrean strong point di Application Support.
actor StrongPointQueueStore {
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
                .appendingPathComponent("antrean-strong-point.json")
        }
    }

    func daftar() -> [AbsensiPhAntrean] {
        guard let data = try? Data(contentsOf: fileURL) else {
            return []
        }
        return (try? decoder.decode([AbsensiPhAntrean].self, from: data)) ?? []
    }

    func jumlah() -> Int {
        daftar().count
    }

    func tambah(_ item: AbsensiPhAntrean) {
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

    private func simpan(_ daftar: [AbsensiPhAntrean]) {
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

protocol StrongPointQueueProviding: Sendable {
    func tambah(_ request: AbsensiPhRequest) async
    func hapus(_ clientUuid: String) async
    func daftar() async -> [AbsensiPhAntrean]
    func jumlah() async -> Int
    func kosongkan() async
    func sinkronkan() async -> HasilSinkron
}

/// Mengirim antrean strong point secara berurutan.
actor StrongPointQueueService: StrongPointQueueProviding {
    private let api: ApiClient
    private let store: StrongPointQueueStore
    private var sedangSinkron = false

    init(api: ApiClient, store: StrongPointQueueStore) {
        self.api = api
        self.store = store
    }

    func tambah(_ request: AbsensiPhRequest) async {
        await store.tambah(AbsensiPhAntrean(request: request))
    }

    func hapus(_ clientUuid: String) async {
        await store.hapus(clientUuid)
    }

    func daftar() async -> [AbsensiPhAntrean] {
        await store.daftar()
    }

    func jumlah() async -> Int {
        await store.jumlah()
    }

    func kosongkan() async {
        await store.kosongkan()
    }

    func sinkronkan() async -> HasilSinkron {
        guard !sedangSinkron else {
            return HasilSinkron(berhasil: 0, ditolak: 0)
        }
        sedangSinkron = true
        defer { sedangSinkron = false }

        var berhasil = 0
        var ditolak = 0

        for item in await store.daftar() {
            do {
                let body = try await api.encode(item.request())
                let _: AbsensiPh = try await api.request(.phAbsensi, body: body)
                await store.hapus(item.clientUuid)
                berhasil += 1
            } catch let error as ApiError {
                // 4xx selain 401 berarti data tidak akan pernah diterima;
                // hapus agar tidak menghantui antrean. 401/5xx/network dipertahankan.
                if let status = error.statusCode,
                   (400..<500).contains(status),
                   status != 401 {
                    await store.hapus(item.clientUuid)
                    ditolak += 1
                }
            } catch {
                // Gangguan jaringan/IO: antrean tetap disimpan.
            }
        }

        return HasilSinkron(berhasil: berhasil, ditolak: ditolak)
    }
}
