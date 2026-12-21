import Combine
import Foundation

struct StatusRiwayat: Identifiable, Equatable {
    let kode: String
    let label: String
    let viaApel: Bool
    let masuk: [String]
    let pulang: [String]

    var id: String { "\(kode)-\(viaApel)" }
}

struct SesiStrongRiwayat: Identifiable, Equatable {
    let jadwalId: String
    let sesi: String?
    let jam: String
    let titik: String
    let masuk: String?
    let pulang: String?
    let menitTelat: Int
    let menitPulangCepat: Int

    var id: String { jadwalId }
}

struct RiwayatHarian: Identifiable, Equatable {
    let tanggal: String
    let status: [StatusRiwayat]
    let strong: [SesiStrongRiwayat]

    var id: String { tanggal }
}

/// Menggabungkan absensi harian dan realisasi strong point per tanggal.
enum RiwayatBuilder {
    static func susun(
        absensi: [Absensi],
        jadwal: [JadwalPhSaya],
        absensiPh: [AbsensiPh]
    ) -> [RiwayatHarian] {
        let absensiPerTanggal = Dictionary(grouping: absensi, by: \.tanggal)

        var jadwalById: [String: JadwalPhSaya] = [:]
        for item in jadwal {
            jadwalById[item.id] = item
        }
        let jadwalUnik = Array(jadwalById.values)
        let jadwalPerTanggal = Dictionary(grouping: jadwalUnik, by: \.tanggal)

        var phById: [String: AbsensiPh] = [:]
        for item in absensiPh {
            phById[item.id] = item
        }
        let phPerJadwal = Dictionary(grouping: phById.values, by: \.jadwalPhId)

        var semuaTanggal = Set(absensiPerTanggal.keys)
        semuaTanggal.formUnion(jadwalPerTanggal.keys)
        for item in absensiPh {
            if let jadwal = jadwalById[item.jadwalPhId] {
                semuaTanggal.insert(jadwal.tanggal)
            }
        }

        return semuaTanggal.sorted(by: >).map { tanggal in
            let adaStrong = !(jadwalPerTanggal[tanggal] ?? []).isEmpty
            let harian = (absensiPerTanggal[tanggal] ?? [])
                .filter { !adaStrong || $0.statusKehadiran != "ph" }

            let kelompokStatus = Dictionary(grouping: harian) {
                "\($0.statusKehadiran)|\($0.piketJenis ?? "")|\($0.viaApel)"
            }
            let status = kelompokStatus.values.map { baris -> StatusRiwayat in
                let terurut = baris.sorted { $0.jam < $1.jam }
                let kode = terurut.first?.statusKehadiran ?? ""
                let piketJenis = terurut.first?.piketJenis
                let viaApel = terurut.contains { $0.viaApel }
                return StatusRiwayat(
                    kode: kode,
                    label: viaApel
                        ? "Dinas Kantor (Apel)"
                        : LabelAbsensi.status(kode, piketJenis: piketJenis),
                    viaApel: viaApel,
                    masuk: jamUnik(terurut, jenis: "masuk"),
                    pulang: jamUnik(terurut, jenis: "pulang")
                )
            }
            .sorted { ($0.masuk.first ?? "99:99") < ($1.masuk.first ?? "99:99") }

            let strong = (jadwalPerTanggal[tanggal] ?? [])
                .sorted {
                    if $0.jamMulai == $1.jamMulai {
                        return ($0.sesi ?? "") < ($1.sesi ?? "")
                    }
                    return $0.jamMulai < $1.jamMulai
                }
                .map { sesi -> SesiStrongRiwayat in
                    let realisasi = phPerJadwal[sesi.id] ?? []
                    let masuk = realisasi
                        .filter { $0.jenis == "masuk" }
                        .min { $0.jam < $1.jam }
                    let pulang = realisasi
                        .filter { $0.jenis == "pulang" }
                        .max { $0.jam < $1.jam }
                    let titikRealisasi = realisasi
                        .map(\.strongPointNama)
                        .first {
                            !$0.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
                        }
                    return SesiStrongRiwayat(
                        jadwalId: sesi.id,
                        sesi: sesi.sesi,
                        jam: "\(sesi.jamMulai)–\(sesi.jamSelesai)",
                        titik: titikRealisasi ?? sesi.strongPointNama,
                        masuk: masuk?.jam,
                        pulang: pulang?.jam,
                        menitTelat: masuk?.menitTelat ?? 0,
                        menitPulangCepat: pulang?.menitPulangCepat ?? 0
                    )
                }

            return RiwayatHarian(
                tanggal: tanggal,
                status: status,
                strong: strong
            )
        }
    }

    private static func jamUnik(_ baris: [Absensi], jenis: String) -> [String] {
        Array(Set(baris.filter { $0.jenis == jenis }.map(\.jam))).sorted()
    }
}

@MainActor
final class HistoryViewModel: ObservableObject {
    private let absensi: any AbsensiProviding
    private let strongPoint: any StrongPointProviding

    @Published private(set) var daftarAbsensi: [Absensi] = []
    @Published private(set) var jadwalPh: [JadwalPhSaya] = []
    @Published private(set) var absensiPh: [AbsensiPh] = []
    @Published private(set) var memuat = false
    @Published private(set) var offline = false

    @Published var galat: String?

    init(
        absensi: any AbsensiProviding,
        strongPoint: any StrongPointProviding
    ) {
        self.absensi = absensi
        self.strongPoint = strongPoint
    }

    var harian: [RiwayatHarian] {
        RiwayatBuilder.susun(
            absensi: daftarAbsensi,
            jadwal: jadwalPh,
            absensiPh: absensiPh
        )
    }

    func muat(dari: String, sampai: String) async {
        guard !memuat else { return }
        memuat = true
        galat = nil
        offline = false
        defer { memuat = false }

        do {
            daftarAbsensi = try await absensi.riwayat(dari: dari, sampai: sampai)
        } catch {
            galat = pesan(error)
            offline = offline || adalahGangguanJaringan(error)
        }

        do {
            jadwalPh = try await strongPoint.jadwalSaya(dari: dari, sampai: sampai)
        } catch {
            if galat == nil {
                galat = pesan(error)
            }
            offline = offline || adalahGangguanJaringan(error)
        }

        do {
            absensiPh = try await strongPoint.absensiSaya(dari: dari, sampai: sampai)
        } catch {
            if galat == nil {
                galat = pesan(error)
            }
            offline = offline || adalahGangguanJaringan(error)
        }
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
