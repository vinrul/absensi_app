import Combine
import Foundation

/// Jam server WITA yang berdetak lokal.
///
/// Offset dihitung dari `GET /waktu` memakai titik tengah latensi request,
/// lalu jam diperbarui tiap detik. Resync dilakukan tiap 5 menit dan saat app aktif.
@MainActor
final class ServerClock: ObservableObject {
    private let api: ApiClient
    private var tugas: Task<Void, Never>?
    private var sedangSinkron = false

    @Published private(set) var offset: TimeInterval = 0
    @Published private(set) var tanggalServer = ""
    @Published private(set) var jamServer = ""
    @Published private(set) var zona = "Asia/Makassar"
    @Published private(set) var palsu = false
    @Published private(set) var sekarang = Date()
    @Published private(set) var tersinkron = false

    init(api: ApiClient) {
        self.api = api
    }

    func mulai() {
        guard tugas == nil else { return }
        tugas = Task { [weak self] in
            guard let self else { return }
            await self.sinkron()

            var detak = 0
            while !Task.isCancelled {
                try? await Task.sleep(nanoseconds: 1_000_000_000)
                if Task.isCancelled { return }
                self.sekarang = Date().addingTimeInterval(self.offset)
                detak += 1
                if detak >= 300 {
                    detak = 0
                    await self.sinkron()
                }
            }
        }
    }

    func hentikan() {
        tugas?.cancel()
        tugas = nil
    }

    func sinkron() async {
        guard !sedangSinkron else { return }
        sedangSinkron = true
        defer { sedangSinkron = false }

        let mulai = Date()
        do {
            let waktu: WaktuServer = try await api.request(.waktu, authenticated: false)
            guard waktu.epochMs > 0 else { return }

            let selesai = Date()
            let tengah = mulai.addingTimeInterval(
                selesai.timeIntervalSince(mulai) / 2
            )
            let waktuServer = Date(
                timeIntervalSince1970: Double(waktu.epochMs) / 1000
            )

            offset = waktuServer.timeIntervalSince(tengah)
            tanggalServer = waktu.tanggal
            jamServer = waktu.jam
            zona = waktu.zona
            palsu = waktu.palsu
            sekarang = Date().addingTimeInterval(offset)
            tersinkron = true
        } catch {
            // Offset lama dipertahankan; tampilan akan memakai waktu perangkat.
        }
    }

    var jamTampil: String {
        formatterJam.string(from: sekarang)
    }

    var tanggalTampil: String {
        formatterTanggal.string(from: sekarang)
    }

    var zonaTampil: String {
        zona == "Asia/Makassar" ? "WITA" : zona
    }

    private var formatterJam: DateFormatter {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "id_ID")
        formatter.timeZone = TimeZone(identifier: zona)
            ?? TimeZone(identifier: "Asia/Makassar")
        formatter.dateFormat = "HH:mm:ss"
        return formatter
    }

    private var formatterTanggal: DateFormatter {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "id_ID")
        formatter.timeZone = TimeZone(identifier: zona)
            ?? TimeZone(identifier: "Asia/Makassar")
        formatter.dateFormat = "EEEE, d MMMM yyyy"
        return formatter
    }
}
