import CoreLocation
import SwiftUI
import UIKit
import UserNotifications

struct PermissionWizardView: View {
    @ObservedObject var session: AppSession

    @State private var halaman = 0
    @State private var lokasi: CLAuthorizationStatus = .notDetermined
    @State private var notifikasi: UNAuthorizationStatus = .notDetermined
    @State private var permintaanLokasi = LocationPermissionRequester()
    @State private var memintaNotifikasi = false

    private let jumlahHalaman = 5

    var body: some View {
        VStack(spacing: 0) {
            TabView(selection: $halaman) {
                halamanAwal.tag(0)
                halamanLokasi.tag(1)
                halamanKamera.tag(2)
                halamanNotifikasi.tag(3)
                halamanSelesai.tag(4)
            }
            .tabViewStyle(.page(indexDisplayMode: .never))

            VStack(spacing: 14) {
                HStack(spacing: 8) {
                    ForEach(0..<jumlahHalaman, id: \.self) { indeks in
                        Capsule()
                            .fill(
                                indeks == halaman
                                    ? Warna.brand
                                    : Warna.garis
                            )
                            .frame(width: indeks == halaman ? 22 : 8, height: 8)
                    }
                }

                HStack(spacing: 10) {
                    if halaman > 0 {
                        TombolKedua(teks: "Kembali") {
                            withAnimation {
                                halaman -= 1
                            }
                        }
                    }

                    TombolUtama(
                        teks: halaman == jumlahHalaman - 1 ? "Mulai" : "Lanjut",
                        aktif: halaman < jumlahHalaman - 1 || !memintaNotifikasi,
                        aksi: lanjut
                    )
                }
            }
            .padding(16)
            .background(Warna.latar)
        }
        .background(Warna.latar)
        .task {
            lokasi = permintaanLokasi.status
            notifikasi = await UNUserNotificationCenter.current()
                .notificationSettings()
                .authorizationStatus
        }
    }

    private var halamanAwal: some View {
        halamanPembuka(
            ikon: "sparkles",
            judul: "Selamat datang di SIAP Bali",
            keterangan: "Aplikasi ini dipakai untuk absensi dan strong point personel Polda Bali. Sebelum mulai, kami menjelaskan izin yang diperlukan."
        )
    }

    private var halamanLokasi: some View {
        VStack(spacing: 18) {
            halamanHeader(
                ikon: "location.fill",
                judul: "Izin Lokasi",
                keterangan: "Lokasi hanya diambil saat Anda menekan absen. Tidak ada pelacakan lokasi di latar belakang pada versi ini."
            )

            Kartu {
                VStack(alignment: .leading, spacing: 10) {
                    Text("Status izin")
                        .font(Tipografi.judulKecil)
                        .foregroundStyle(Warna.tinta)
                    Text(teksLokasi)
                        .font(Tipografi.badan)
                        .foregroundStyle(Warna.tintaLembut)

                    if lokasi == .notDetermined {
                        TombolUtama(teks: "Izinkan Lokasi") {
                            mintaLokasi()
                        }
                    } else if lokasi == .denied || lokasi == .restricted {
                        TombolKedua(teks: "Buka Pengaturan") {
                            bukaPengaturan()
                        }
                        KotakPesan(
                            "Izin lokasi diperlukan untuk absensi Dinas Kantor dan Piket. Anda tetap dapat melanjutkan, tetapi absensi berbasis radius tidak dapat dikirim.",
                            jenis: .galat
                        )
                    } else {
                        KotakPesan("Izin lokasi sudah diberikan.", jenis: .sukses)
                    }
                }
            }
        }
        .padding(16)
    }

    private var halamanKamera: some View {
        VStack(spacing: 18) {
            halamanHeader(
                ikon: "camera.fill",
                judul: "Kamera",
                keterangan: "Kamera dipakai untuk memindai QR titik dinas dan mengambil selfie absensi."
            )

            Kartu {
                KotakPesan(
                    "Izin kamera tidak diminta sekarang. Sistem akan meminta saat Anda pertama kali membuka pemindai QR atau mengambil selfie.",
                    jenis: .info
                )
            }
        }
        .padding(16)
    }

    private var halamanNotifikasi: some View {
        VStack(spacing: 18) {
            halamanHeader(
                ikon: "bell.fill",
                judul: "Notifikasi",
                keterangan: "Notifikasi opsional untuk pengingat jadwal strong point dan informasi absensi. Anda dapat melewatinya."
            )

            Kartu {
                VStack(alignment: .leading, spacing: 10) {
                    Text("Status notifikasi")
                        .font(Tipografi.judulKecil)
                        .foregroundStyle(Warna.tinta)
                    Text(teksNotifikasi)
                        .font(Tipografi.badan)
                        .foregroundStyle(Warna.tintaLembut)

                    if notifikasi == .notDetermined || notifikasi == .denied {
                        TombolKedua(teks: memintaNotifikasi ? "Meminta izin…" : "Aktifkan Notifikasi") {
                            mintaNotifikasi()
                        }
                        .disabled(memintaNotifikasi)
                    } else if notifikasi == .authorized || notifikasi == .provisional {
                        KotakPesan("Notifikasi diizinkan.", jenis: .sukses)
                    }
                }
            }
        }
        .padding(16)
    }

    private var halamanSelesai: some View {
        VStack(spacing: 18) {
            halamanHeader(
                ikon: "internaldrive.fill",
                judul: "Siap Digunakan",
                keterangan: "Absensi yang gagal terkirim karena jaringan akan disimpan di perangkat dan dikirim saat koneksi tersedia."
            )

            Kartu {
                VStack(alignment: .leading, spacing: 10) {
                    BarisInfo(label: "Lokasi", nilai: teksLokasi)
                    BarisInfo(label: "Notifikasi", nilai: teksNotifikasi)
                    BarisInfo(label: "Kamera", nilai: "Diminta saat diperlukan")
                }
            }

            KotakPesan(
                "Anda dapat mengubah izin kapan saja lewat Pengaturan iOS.",
                jenis: .info
            )
        }
        .padding(16)
    }

    private func halamanPembuka(
        ikon: String,
        judul: String,
        keterangan: String
    ) -> some View {
        VStack(spacing: 18) {
            halamanHeader(ikon: ikon, judul: judul, keterangan: keterangan)
            Kartu {
                Text("SIAP Bali")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.brandTua)
                Text("Sistem Informasi Absensi Parame Bali")
                    .font(Tipografi.kecil)
                    .foregroundStyle(Warna.tintaLembut)
                    .padding(.top, 4)
            }
        }
        .padding(16)
    }

    private func halamanHeader(
        ikon: String,
        judul: String,
        keterangan: String
    ) -> some View {
        VStack(spacing: 10) {
            Image(systemName: ikon)
                .font(.system(size: 46))
                .foregroundStyle(Warna.brand)
                .padding(.top, 30)

            Text(judul)
                .font(Tipografi.judul)
                .foregroundStyle(Warna.tinta)
                .multilineTextAlignment(.center)

            Text(keterangan)
                .font(Tipografi.badan)
                .foregroundStyle(Warna.tintaLembut)
                .multilineTextAlignment(.center)
        }
    }

    private var teksLokasi: String {
        switch lokasi {
        case .notDetermined:
            return "Belum diminta"
        case .restricted:
            return "Dibatasi oleh perangkat"
        case .denied:
            return "Ditolak"
        case .authorizedAlways:
            return "Diizinkan (selalu)"
        case .authorizedWhenInUse:
            return "Diizinkan saat aplikasi dipakai"
        @unknown default:
            return "Tidak diketahui"
        }
    }

    private var teksNotifikasi: String {
        switch notifikasi {
        case .notDetermined:
            return "Belum diminta"
        case .denied:
            return "Ditolak"
        case .authorized:
            return "Diizinkan"
        case .provisional:
            return "Diizinkan sementara"
        case .ephemeral:
            return "Sementara"
        @unknown default:
            return "Tidak diketahui"
        }
    }

    private func mintaLokasi() {
        Task {
            lokasi = await permintaanLokasi.mintaWhenInUse()
        }
    }

    private func mintaNotifikasi() {
        memintaNotifikasi = true
        Task {
            _ = try? await UNUserNotificationCenter.current()
                .requestAuthorization(options: [.alert, .badge, .sound])
            notifikasi = await UNUserNotificationCenter.current()
                .notificationSettings()
                .authorizationStatus
            memintaNotifikasi = false
        }
    }

    private func bukaPengaturan() {
        guard let url = URL(string: UIApplication.openSettingsURLString) else {
            return
        }
        UIApplication.shared.open(url)
    }

    private func lanjut() {
        if halaman == jumlahHalaman - 1 {
            session.selesaiWizard()
        } else {
            withAnimation {
                halaman += 1
            }
        }
    }
}
