import AVFoundation
import CoreLocation
import SwiftUI
import UIKit
import UserNotifications

struct PermissionWizardView: View {
    @Environment(\.scenePhase) private var scenePhase
    @ObservedObject var session: AppSession
    var onSelesai: (() -> Void)?

    @State private var halaman = 0
    @State private var lokasi: CLAuthorizationStatus = .notDetermined
    @State private var kamera: AVAuthorizationStatus = .notDetermined
    @State private var notifikasi: UNAuthorizationStatus = .notDetermined
    @State private var permintaanLokasi = LocationPermissionRequester()
    @State private var memproses = false

    private let jumlahHalaman = 5

    init(session: AppSession, onSelesai: (() -> Void)? = nil) {
        _session = ObservedObject(wrappedValue: session)
        self.onSelesai = onSelesai
    }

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
                        .disabled(memproses)
                    }

                    TombolUtama(
                        teks: halaman == jumlahHalaman - 1
                            ? (onSelesai == nil ? "Mulai" : "Selesai")
                            : "Lanjut",
                        memuat: memproses,
                        aktif: !memproses
                    ) {
                        lanjut()
                    }
                }
            }
            .padding(16)
            .background(Warna.latar)
        }
        .background(Warna.latar)
        .task {
            await segarkanStatus()
        }
        .onChange(of: scenePhase) { fase in
            guard fase == .active else { return }
            Task { await segarkanStatus() }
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
                        KotakPesan(
                            "Tekan Lanjut, lalu iOS akan menampilkan pilihan izin lokasi. Anda dapat menolak dan tetap memakai fitur lain.",
                            jenis: .info
                        )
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
                keterangan: "Kamera dipakai untuk memindai QR titik dinas, mengambil selfie absensi, dan foto wajah."
            )

            Kartu {
                VStack(alignment: .leading, spacing: 10) {
                    Text("Status izin")
                        .font(Tipografi.judulKecil)
                        .foregroundStyle(Warna.tinta)
                    Text(teksKamera)
                        .font(Tipografi.badan)
                        .foregroundStyle(Warna.tintaLembut)

                    if kamera == .notDetermined {
                        KotakPesan(
                            "Tekan Lanjut, lalu iOS akan menampilkan pilihan izin kamera. Anda dapat menolak dan tetap memakai fitur lain.",
                            jenis: .info
                        )
                    } else if kamera == .denied || kamera == .restricted {
                        TombolKedua(teks: "Buka Pengaturan") {
                            bukaPengaturan()
                        }
                        KotakPesan(
                            "Izin kamera ditolak. Buka Pengaturan iOS lalu aktifkan Kamera untuk SIAP Bali agar selfie, pemindai QR, dan foto wajah dapat dipakai.",
                            jenis: .galat
                        )
                    } else {
                        KotakPesan("Izin kamera sudah diberikan.", jenis: .sukses)
                    }
                }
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

                    if notifikasi == .notDetermined {
                        KotakPesan(
                            "Tekan Lanjut, lalu iOS akan menampilkan pilihan izin notifikasi. Notifikasi bersifat opsional.",
                            jenis: .info
                        )
                    } else if notifikasi == .denied {
                        TombolKedua(teks: "Buka Pengaturan") {
                            bukaPengaturan()
                        }
                        KotakPesan(
                            "Notifikasi ditolak. Aktifkan di Pengaturan iOS bila ingin menerima pengingat jadwal strong point.",
                            jenis: .galat
                        )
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
                    BarisInfo(label: "Kamera", nilai: teksKamera)
                    BarisInfo(label: "Notifikasi", nilai: teksNotifikasi)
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

    private var teksKamera: String {
        switch kamera {
        case .notDetermined:
            return "Belum diminta"
        case .restricted:
            return "Dibatasi oleh perangkat"
        case .denied:
            return "Ditolak"
        case .authorized:
            return "Diizinkan"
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

    private func mintaKamera() async -> Bool {
        await withCheckedContinuation { continuation in
            AVCaptureDevice.requestAccess(for: .video) { diberikan in
                continuation.resume(returning: diberikan)
            }
        }
    }

    private func mintaNotifikasi() async {
        _ = try? await UNUserNotificationCenter.current()
            .requestAuthorization(options: [.alert, .badge, .sound])
        await segarkanStatus()
        if notifikasi == .authorized || notifikasi == .provisional {
            UIApplication.shared.registerForRemoteNotifications()
        }
    }

    private func segarkanStatus() async {
        lokasi = permintaanLokasi.status
        kamera = AVCaptureDevice.authorizationStatus(for: .video)
        notifikasi = await UNUserNotificationCenter.current()
            .notificationSettings()
            .authorizationStatus
    }

    private func bukaPengaturan() {
        guard let url = URL(string: UIApplication.openSettingsURLString) else {
            return
        }
        UIApplication.shared.open(url)
    }

    /// Tombol bawah berlabel netral "Lanjut" (bukan "Izinkan") agar sesuai App Store
    /// Guideline 5.1.1(iv). Dialog izin sistem baru diminta setelah tombol ini ditekan.
    private func lanjut() {
        guard !memproses else { return }
        Task {
            memproses = true
            defer { memproses = false }

            switch halaman {
            case 1:
                if lokasi == .notDetermined {
                    lokasi = await permintaanLokasi.mintaWhenInUse()
                }
            case 2:
                if kamera == .notDetermined {
                    _ = await mintaKamera()
                    kamera = AVCaptureDevice.authorizationStatus(for: .video)
                }
            case 3:
                if notifikasi == .notDetermined {
                    await mintaNotifikasi()
                }
            default:
                break
            }

            if halaman == jumlahHalaman - 1 {
                if let onSelesai {
                    onSelesai()
                } else {
                    session.selesaiWizard()
                }
            } else {
                withAnimation {
                    halaman += 1
                }
            }
        }
    }
}
