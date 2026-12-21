import PhotosUI
import SwiftUI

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
    @ObservedObject var viewModel: ProfileViewModel

    @State private var pilihanFoto: PhotosPickerItem?
    @State private var pilihanFotoWajah: [PhotosPickerItem] = []
    @State private var tampilKameraWajah = false
    @State private var tampilGantiPassword = false
    @State private var konfirmasiKeluar = false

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
        .onChange(of: pilihanFoto) { item in
            guard let item else { return }
            Task {
                await unggah(item)
                pilihanFoto = nil
            }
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
        let mengunggah = viewModel.mengunggah
        return Kartu {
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

            HStack(spacing: 8) {
                PhotosPicker(selection: $pilihanFoto, matching: .images) {
                    HStack(spacing: 6) {
                        if mengunggah {
                            ProgressView()
                                .tint(Warna.brandTua)
                        } else {
                            Image(systemName: "photo")
                        }
                        Text(mengunggah ? "Mengunggah…" : "Ganti Foto")
                            .font(Tipografi.kecil)
                    }
                    .foregroundStyle(Warna.brandTua)
                }
                .disabled(mengunggah || viewModel.menyimpan)

                Spacer()
            }
            .padding(.top, 4)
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
                    "Ambil foto langsung dari kamera atau pilih dari galeri. Wajah dideteksi dan foto dipotong otomatis ke area wajah sebelum diunggah. Maks. 10 per unggahan dan total 20."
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

    private func unggah(_ item: PhotosPickerItem) async {
        do {
            guard let data = try await item.loadTransferable(type: Data.self) else {
                viewModel.galat = "Foto tidak dapat dibaca dari galeri."
                return
            }
            await viewModel.unggahFoto(data)
        } catch {
            viewModel.galat = (error as? LocalizedError)?.errorDescription
                ?? error.localizedDescription
        }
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
