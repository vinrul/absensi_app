import AVFoundation
import CoreLocation
import PhotosUI
import SwiftUI
import UIKit
import UserNotifications

struct ProfileView: View {
    @EnvironmentObject private var environment: AppEnvironment

    @State private var viewModel: ProfileViewModel?
    @State private var galatInisialisasi: String?

    var body: some View {
        Group {
            if let viewModel {
                ProfileContent(viewModel: viewModel)
            } else if let galatInisialisasi {
                VStack(spacing: 12) {
                    KotakPesan(galatInisialisasi, jenis: .galat)
                    TombolKedua(teks: "Muat Ulang") {
                        Task { await siapkan() }
                    }
                }
                .padding(16)
                .frame(maxWidth: .infinity, maxHeight: .infinity)
                .background(Warna.latar)
            } else {
                ProgressView("Memuat profil…")
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .background(Warna.latar)
            }
        }
        .navigationTitle("Profil")
        .task {
            if viewModel == nil {
                await siapkan()
            }
        }
    }

    private func siapkan() async {
        galatInisialisasi = nil
        var pengguna = environment.appSession.pengguna
        if pengguna == nil {
            do {
                pengguna = try await environment.authRepository.me()
            } catch {
                galatInisialisasi = (error as? LocalizedError)?.errorDescription
                    ?? error.localizedDescription
                return
            }
        }
        guard let pengguna else {
            galatInisialisasi = "Profil pengguna belum tersedia."
            return
        }
        let model = ProfileViewModel(
            auth: environment.authRepository,
            pengguna: pengguna,
            onPengguna: { environment.appSession.terapkanPengguna($0) }
        )
        viewModel = model
        await model.muat()
    }
}

private struct ProfileContent: View {
    @EnvironmentObject private var environment: AppEnvironment
    @Environment(\.scenePhase) private var scenePhase
    @ObservedObject var viewModel: ProfileViewModel

    @State private var pilihanFotoWajah: [PhotosPickerItem] = []
    @State private var tampilKameraWajah = false
    @State private var tampilGantiPassword = false
    @State private var tampilWizardIzin = false
    @State private var konfirmasiKeluar = false
    @State private var permintaanLokasi = LocationPermissionRequester()
    @State private var kamera: AVAuthorizationStatus = .notDetermined
    @State private var lokasi: CLAuthorizationStatus = .notDetermined
    @State private var notifikasi: UNAuthorizationStatus = .notDetermined

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                kartuIdentitas

                if let info = viewModel.info {
                    KotakPesan(info, jenis: .info)
                }
                if let galat = viewModel.galat {
                    KotakPesan(galat, jenis: .galat)
                }

                kartuIzin
                kartuFotoWajah
                kartuForm
                kartuAkun
            }
            .padding(16)
        }
        .background(Warna.latar)
        .scrollDismissesKeyboard(.interactively)
        .sheet(isPresented: $tampilGantiPassword) {
            NavigationStack {
                ProfileChangePasswordView()
            }
        }
        .fullScreenCover(isPresented: $tampilKameraWajah) {
            KameraFotoWajahView(
                onHasil: { data in
                    tampilKameraWajah = false
                    Task { await viewModel.unggahFotoWajahSiap([data]) }
                },
                onBatal: { tampilKameraWajah = false }
            )
        }
        .fullScreenCover(
            isPresented: $tampilWizardIzin,
            onDismiss: {
                Task { await segarkanStatusIzin() }
            }
        ) {
            PermissionWizardView(session: environment.appSession) {
                tampilWizardIzin = false
            }
        }
        .task {
            await segarkanStatusIzin()
        }
        .onChange(of: scenePhase) { fase in
            guard fase == .active else { return }
            Task { await segarkanStatusIzin() }
        }

        .onChange(of: pilihanFotoWajah) { items in
            guard !items.isEmpty else { return }
            Task {
                await unggahFotoWajah(items)
                pilihanFotoWajah = []
            }
        }
        .confirmationDialog(
            "Keluar dari akun?",
            isPresented: $konfirmasiKeluar,
            titleVisibility: .visible
        ) {
            Button("Keluar", role: .destructive) {
                Task {
                    await environment.appSession.logout()
                }
            }
            Button("Batal", role: .cancel) {}
        } message: {
            Text("Token dan seluruh antrean offline di perangkat ini akan dihapus.")
        }
    }

    private var kartuIdentitas: some View {
        Kartu {
            HStack(spacing: 14) {
                if viewModel.pengguna.fotoUrl != nil {
                    AuthenticatedImage(
                        personelId: viewModel.pengguna.id,
                        versi: viewModel.fotoVersi,
                        ukuran: 88
                    )
                } else {
                    ZStack {
                        Circle()
                            .fill(Warna.brand.opacity(0.12))
                        Image(systemName: "person.fill")
                            .font(.system(size: 34))
                            .foregroundStyle(Warna.brand)
                    }
                    .frame(width: 88, height: 88)
                }

                VStack(alignment: .leading, spacing: 4) {
                    Text(viewModel.pengguna.nama)
                        .font(Tipografi.judulKecil)
                        .foregroundStyle(Warna.tinta)
                    Text("\(viewModel.pengguna.pangkat) · \(viewModel.pengguna.jabatan)")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                    Text(viewModel.pengguna.satkerNama)
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                }
                Spacer(minLength: 0)
            }

            Text("Foto profil mengikuti foto wajah pertama yang diunggah.")
                .font(Tipografi.kecil)
                .foregroundStyle(Warna.tintaLembut)
                .padding(.top, 4)
        }
    }

    private var kartuIzin: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 12) {
                Text("Izin Aplikasi")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)

                Text("Kamera dipakai untuk selfie absensi, pemindai QR, dan foto wajah. Lokasi dipakai saat absensi. Notifikasi untuk pengingat Strong Point.")
                    .font(Tipografi.kecil)
                    .foregroundStyle(Warna.tintaLembut)

                barisIzin(
                    ikon: "camera.fill",
                    judul: "Kamera",
                    nilai: teksKamera,
                    warna: warnaKamera
                )
                Divider()
                barisIzin(
                    ikon: "location.fill",
                    judul: "Lokasi",
                    nilai: teksLokasi,
                    warna: warnaLokasi
                )
                Divider()
                barisIzin(
                    ikon: "bell.fill",
                    judul: "Notifikasi",
                    nilai: teksNotifikasi,
                    warna: warnaNotifikasi
                )

                if izinDitolak {
                    KotakPesan(
                        "Ada izin yang ditolak. Buka Pengaturan iOS lalu aktifkan izin yang diperlukan agar kamera, lokasi, dan notifikasi berfungsi.",
                        jenis: .galat
                    )
                } else if kamera != .authorized {
                    KotakPesan(
                        "Kamera belum diizinkan. Buka Pengaturan iOS untuk mengaktifkan kamera, atau buka penjelasan izin.",
                        jenis: .info
                    )
                }

                TombolKedua(teks: "Buka Pengaturan iOS") {
                    bukaPengaturan()
                }
                TombolKedua(teks: "Lihat Penjelasan Izin") {
                    tampilWizardIzin = true
                }
            }
        }
    }

    private func barisIzin(
        ikon: String,
        judul: String,
        nilai: String,
        warna: Color
    ) -> some View {
        HStack(spacing: 10) {
            Image(systemName: ikon)
                .font(.system(size: 15))
                .foregroundStyle(warna)
                .frame(width: 22)
            Text(judul)
                .font(Tipografi.label)
                .foregroundStyle(Warna.tinta)
            Spacer()
            Text(nilai)
                .font(Tipografi.kecil)
                .foregroundStyle(warna)
        }
    }

    private var kartuFotoWajah: some View {
        let memproses = viewModel.memprosesWajah
        return Kartu {
            VStack(alignment: .leading, spacing: 12) {
                HStack {
                    Text("Foto Wajah")
                        .font(Tipografi.judulKecil)
                        .foregroundStyle(Warna.tinta)
                    Spacer()
                    Text("\(viewModel.fotoWajah.count)/20")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                }

                Text(
                    "Ambil foto langsung dari kamera atau pilih dari galeri. Wajah dideteksi dan foto dipotong otomatis ke area wajah sebelum diunggah. Maks. 10 per unggahan dan total 20. Foto pertama yang diunggah dipakai sebagai foto profil/avatar."
                )
                .font(Tipografi.kecil)
                .foregroundStyle(Warna.tintaLembut)

                if viewModel.memuatFotoWajah && viewModel.fotoWajah.isEmpty {
                    ProgressView()
                        .tint(Warna.brand)
                } else if viewModel.fotoWajah.isEmpty {
                    Text("Belum ada foto wajah.")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                } else {
                    LazyVGrid(
                        columns: [GridItem(.adaptive(minimum: 88), spacing: 8)],
                        spacing: 8
                    ) {
                        ForEach(viewModel.fotoWajah) { foto in
                            VStack(spacing: 4) {
                                Group {
                                    if let gambar = foto.gambar {
                                        Image(uiImage: gambar)
                                            .resizable()
                                            .scaledToFill()
                                    } else {
                                        ZStack {
                                            Warna.latar
                                            Image(systemName: "person.crop.square")
                                                .foregroundStyle(Warna.tintaLembut)
                                        }
                                    }
                                }
                                .frame(width: 88, height: 88)
                                .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                                .overlay {
                                    RoundedRectangle(cornerRadius: 12, style: .continuous)
                                        .stroke(Warna.garis, lineWidth: 1)
                                }

                                Button(role: .destructive) {
                                    Task { await viewModel.hapusFotoWajah(foto.id) }
                                } label: {
                                    Text("Hapus")
                                        .font(Tipografi.kecil)
                                }
                                .disabled(memproses)
                            }
                        }
                    }
                }

                HStack(spacing: 10) {
                    Button {
                        tampilKameraWajah = true
                    } label: {
                        labelPilihanWajah(
                            memproses ? "Memproses…" : "Kamera",
                            ikon: "camera.fill",
                            aktif: !memproses && viewModel.fotoWajah.count < 20
                        )
                    }
                    .buttonStyle(.plain)
                    .disabled(memproses || viewModel.fotoWajah.count >= 20)

                    PhotosPicker(
                        selection: $pilihanFotoWajah,
                        maxSelectionCount: 10,
                        matching: .images
                    ) {
                        labelPilihanWajah(
                            memproses ? "Memproses…" : "Galeri",
                            ikon: "photo.on.rectangle",
                            aktif: !memproses && viewModel.fotoWajah.count < 20
                        )
                    }
                    .disabled(memproses || viewModel.fotoWajah.count >= 20)
                }
            }
        }
    }

    private var kartuForm: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 12) {
                Text("Data Personel")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)

                BarisInfo(label: "NRP", nilai: viewModel.pengguna.nrp ?? "-")
                BarisInfo(label: "Satker", nilai: viewModel.pengguna.satkerNama)
                BarisInfo(label: "Peran", nilai: viewModel.pengguna.peranUtama)

                Divider()

                InputTeks(label: "Nama", teks: $viewModel.nama)

                VStack(alignment: .leading, spacing: 6) {
                    Text("Pangkat")
                        .font(Tipografi.kecil)
                        .foregroundStyle(Warna.tintaLembut)
                    Picker("Pangkat", selection: $viewModel.pangkat) {
                        ForEach(viewModel.opsiPangkat, id: \.self) { pangkat in
                            Text(pangkat).tag(pangkat)
                        }
                    }
                    .pickerStyle(.menu)
                    .tint(Warna.brandTua)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding(12)
                    .background(Warna.latar)
                    .clipShape(RoundedRectangle(cornerRadius: 12, style: .continuous))
                }

                InputTeks(label: "Jabatan", teks: $viewModel.jabatan)
                InputTeks(
                    label: "Telepon",
                    teks: $viewModel.phone,
                    keyboard: .phonePad
                )
                InputTeks(
                    label: "Email",
                    teks: $viewModel.email,
                    keyboard: .emailAddress
                )

                TombolUtama(
                    teks: "Simpan Perubahan",
                    memuat: viewModel.menyimpan,
                    aktif: viewModel.bolehSimpan,
                    aksi: {
                        Task { await viewModel.simpan() }
                    }
                )
            }
        }
    }

    private var kartuAkun: some View {
        Kartu {
            VStack(alignment: .leading, spacing: 10) {
                Text("Akun")
                    .font(Tipografi.judulKecil)
                    .foregroundStyle(Warna.tinta)

                TombolKedua(teks: "Ganti Password") {
                    tampilGantiPassword = true
                }

                NavigationLink {
                    HistoryView()
                } label: {
                    barisNavigasi("Riwayat Absensi", ikon: "clock.arrow.circlepath")
                }
                .buttonStyle(.plain)

                NavigationLink {
                    OfflineQueueView()
                } label: {
                    barisNavigasi("Kelola Antrean Offline", ikon: "tray.full")
                }
                .buttonStyle(.plain)

                Button(role: .destructive) {
                    konfirmasiKeluar = true
                } label: {
                    Text("Keluar dari Akun")
                        .font(Tipografi.label)
                        .fontWeight(.medium)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 12)
                        .foregroundStyle(Warna.galat)
                        .background(Warna.kartu)
                        .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
                        .overlay {
                            RoundedRectangle(cornerRadius: 14, style: .continuous)
                                .stroke(Warna.garis, lineWidth: 1)
                        }
                }
                .buttonStyle(.plain)
            }
        }
    }

    private func barisNavigasi(_ teks: String, ikon: String) -> some View {
        HStack(spacing: 8) {
            Image(systemName: ikon)
                .foregroundStyle(Warna.brandTua)
            Text(teks)
                .font(Tipografi.label)
                .foregroundStyle(Warna.brandTua)
            Spacer()
            Image(systemName: "chevron.right")
                .font(Tipografi.kecil)
                .foregroundStyle(Warna.tintaLembut)
        }
        .padding(.vertical, 10)
    }

    private func labelPilihanWajah(_ teks: String, ikon: String, aktif: Bool) -> some View {
        HStack(spacing: 6) {
            Image(systemName: ikon)
            Text(teks)
                .font(Tipografi.kecil)
                .fontWeight(.medium)
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, 12)
        .foregroundStyle(aktif ? Warna.brandTua : Warna.tintaLembut)
        .background(Warna.kartu)
        .clipShape(RoundedRectangle(cornerRadius: 14, style: .continuous))
        .overlay {
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .stroke(Warna.garis, lineWidth: 1)
        }
    }


    private var izinDitolak: Bool {
        kamera == .denied || kamera == .restricted
            || lokasi == .denied || lokasi == .restricted
            || notifikasi == .denied
    }

    private var teksKamera: String {
        switch kamera {
        case .notDetermined:
            return "Belum diminta"
        case .restricted:
            return "Dibatasi"
        case .denied:
            return "Ditolak"
        case .authorized:
            return "Diizinkan"
        @unknown default:
            return "Tidak diketahui"
        }
    }

    private var teksLokasi: String {
        switch lokasi {
        case .notDetermined:
            return "Belum diminta"
        case .restricted:
            return "Dibatasi"
        case .denied:
            return "Ditolak"
        case .authorizedAlways:
            return "Diizinkan (selalu)"
        case .authorizedWhenInUse:
            return "Diizinkan saat dipakai"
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

    private var warnaKamera: Color {
        switch kamera {
        case .authorized:
            return Warna.sukses
        case .denied, .restricted:
            return Warna.galat
        default:
            return Warna.peringatan
        }
    }

    private var warnaLokasi: Color {
        switch lokasi {
        case .authorizedAlways, .authorizedWhenInUse:
            return Warna.sukses
        case .denied, .restricted:
            return Warna.galat
        default:
            return Warna.peringatan
        }
    }

    private var warnaNotifikasi: Color {
        switch notifikasi {
        case .authorized, .provisional:
            return Warna.sukses
        case .denied:
            return Warna.galat
        default:
            return Warna.peringatan
        }
    }

    private func segarkanStatusIzin() async {
        kamera = AVCaptureDevice.authorizationStatus(for: .video)
        lokasi = permintaanLokasi.status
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

    private func unggahFotoWajah(_ items: [PhotosPickerItem]) async {
        let sisa = 20 - viewModel.fotoWajah.count
        guard sisa > 0 else {
            viewModel.galat = "Maksimal 20 foto wajah per personel."
            return
        }
        let batas = min(10, sisa)
        guard items.count <= batas else {
            viewModel.galat = "Pilih maksimal \(batas) foto per unggahan."
            return
        }
        var daftar: [Data] = []
        for item in items {
            guard let data = try? await item.loadTransferable(type: Data.self) else {
                viewModel.galat = "Foto wajah tidak dapat dibaca dari galeri."
                return
            }
            daftar.append(data)
        }
        await viewModel.unggahFotoWajah(daftar)
    }
}
