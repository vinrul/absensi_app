import AVFoundation
import Combine
import QuartzCore
import SwiftUI
import UIKit

@MainActor
final class SelfieCameraModel: ObservableObject {
    @Published var wajahTerdeteksi = false
    @Published var langkahLiveness = 0
    @Published var livenessLulus = false
    @Published var galat: String?
    @Published var memproses = false
    weak var controller: SelfieCameraController?
    var onHasil: ((HasilSelfie, HasilLiveness) -> Void)?

    func aturLiveness(ada: Bool, langkah: Int, lulus: Bool) {
        wajahTerdeteksi = ada
        langkahLiveness = langkah
        livenessLulus = lulus
    }

    func ambilFoto() {
        controller?.ambilFoto()
    }

    func proses(_ gambar: UIImage) {
        guard !memproses else { return }
        memproses = true
        Task.detached(priority: .userInitiated) {
            do {
                let hasil = try SelfieProcessor.proses(gambar)
                await MainActor.run {
                    self.memproses = false
                    let liveness: HasilLiveness = self.livenessLulus
                        ? .lulusKedipTengok
                        : .belum
                    self.onHasil?(hasil, liveness)
                }
            } catch {
                await MainActor.run {
                    self.memproses = false
                    self.galat = (error as? LocalizedError)?.errorDescription
                        ?? error.localizedDescription
                }
            }
        }
    }
}

final class SelfieCameraController: UIViewController,
    AVCaptureVideoDataOutputSampleBufferDelegate,
    AVCapturePhotoCaptureDelegate {
    private let model: SelfieCameraModel
    private let session = AVCaptureSession()
    private let sesiQueue = DispatchQueue(label: "id.jagradewata.siapbali.selfie.session")
    private let videoQueue = DispatchQueue(label: "id.jagradewata.siapbali.selfie.video")
    private var previewLayer: AVCaptureVideoPreviewLayer?
    private var photoOutput: AVCapturePhotoOutput?
    private var videoOutput: AVCaptureVideoDataOutput?
    private var cekTerakhir: CFTimeInterval = 0
    private let pelacak = PelacakLiveness()

    init(model: SelfieCameraModel) {
        self.model = model
        super.init(nibName: nil, bundle: nil)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) tidak didukung")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .black
        Task { @MainActor in
            model.controller = self
        }
        konfigurasiSesi()
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        sesiQueue.async { [session] in
            if !session.isRunning {
                session.startRunning()
            }
        }
    }

    override func viewDidDisappear(_ animated: Bool) {
        super.viewDidDisappear(animated)
        sesiQueue.async { [session] in
            if session.isRunning {
                session.stopRunning()
            }
        }
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        previewLayer?.frame = view.bounds
    }

    private func konfigurasiSesi() {
        guard AVCaptureDevice.authorizationStatus(for: .video) == .authorized else {
            Task { @MainActor in
                model.galat = "Izin kamera ditolak atau belum diberikan. Buka Profil → Izin Aplikasi untuk mengaktifkan kamera."
            }
            return
        }
        guard let device = AVCaptureDevice.default(
            .builtInWideAngleCamera,
            for: .video,
            position: .front
        ),
        let input = try? AVCaptureDeviceInput(device: device) else {
            Task { @MainActor in
                model.galat = "Kamera depan tidak tersedia di perangkat ini."
            }
            return
        }

        session.beginConfiguration()
        session.sessionPreset = .high
        if session.canAddInput(input) {
            session.addInput(input)
        }

        let photo = AVCapturePhotoOutput()
        if session.canAddOutput(photo) {
            session.addOutput(photo)
            photoOutput = photo
        }

        let video = AVCaptureVideoDataOutput()
        video.alwaysDiscardsLateVideoFrames = true
        video.setSampleBufferDelegate(self, queue: videoQueue)
        if session.canAddOutput(video) {
            session.addOutput(video)
            videoOutput = video
        }

        session.commitConfiguration()

        if let connection = videoOutput?.connection(with: .video),
           connection.isVideoOrientationSupported {
            connection.videoOrientation = .portrait
        }

        let preview = AVCaptureVideoPreviewLayer(session: session)
        preview.videoGravity = .resizeAspectFill
        if let connection = preview.connection,
           connection.isVideoOrientationSupported {
            connection.videoOrientation = .portrait
        }
        view.layer.addSublayer(preview)
        previewLayer = preview
    }

    func ambilFoto() {
        guard model.livenessLulus else {
            model.galat = "Selesaikan tantangan liveness terlebih dahulu (kedip lalu tengok)."
            return
        }
        guard model.wajahTerdeteksi else {
            model.galat = "Wajah belum terdeteksi. Posisikan wajah di dalam layar."
            return
        }
        guard let photoOutput else {
            model.galat = "Kamera foto tidak siap."
            return
        }
        let pengaturan = AVCapturePhotoSettings()
        pengaturan.flashMode = .off
        photoOutput.capturePhoto(with: pengaturan, delegate: self)
    }

    func captureOutput(
        _ output: AVCaptureOutput,
        didOutput sampleBuffer: CMSampleBuffer,
        from connection: AVCaptureConnection
    ) {
        let sekarang = CACurrentMediaTime()
        guard sekarang - cekTerakhir >= 0.05 else { return }
        cekTerakhir = sekarang
        guard let pixelBuffer = CMSampleBufferGetImageBuffer(sampleBuffer) else {
            return
        }
        let sampel: SampelLiveness
        if pelacak.langkah == 0 {
            sampel = FaceDetector.analisisKedip(pada: pixelBuffer)
        } else {
            sampel = FaceDetector.analisisTengok(pada: pixelBuffer)
        }
        let ada = sampel.adaWajah && sampel.cukup
        if ada && !pelacak.selesai {
            pelacak.proses(sampel)
        }
        let langkah = pelacak.langkah
        let lulus = pelacak.selesai
        Task { @MainActor in
            model.aturLiveness(ada: ada, langkah: langkah, lulus: lulus)
        }
    }

    func photoOutput(
        _ output: AVCapturePhotoOutput,
        didFinishProcessingPhoto photo: AVCapturePhoto,
        error: Error?
    ) {
        if let error {
            Task { @MainActor in
                model.galat = "Gagal mengambil foto: \(error.localizedDescription)"
            }
            return
        }
        guard let data = photo.fileDataRepresentation(),
              let gambar = UIImage(data: data) else {
            Task { @MainActor in
                model.galat = "Foto tidak dapat dibaca."
            }
            return
        }
        Task { @MainActor in
            model.proses(gambar)
        }
    }
}

struct SelfiePreview: UIViewControllerRepresentable {
    let model: SelfieCameraModel

    func makeUIViewController(context: Context) -> SelfieCameraController {
        SelfieCameraController(model: model)
    }

    func updateUIViewController(_ uiViewController: SelfieCameraController, context: Context) {}
}

struct SelfieCameraView: View {
    @StateObject private var model = SelfieCameraModel()

    let onHasil: (HasilSelfie, HasilLiveness) -> Void
    let onBatal: () -> Void

    var body: some View {
        GeometryReader { geo in
            ZStack {
                Color.black.ignoresSafeArea()
                SelfiePreview(model: model)
                    .ignoresSafeArea()

                Ellipse()
                    .stroke(warnaPanduanWajah, lineWidth: 3)
                    .frame(
                        width: geo.size.width * 0.62,
                        height: (geo.size.width * 0.62) / 0.78
                    )
                    .position(
                        x: geo.size.width / 2,
                        y: geo.size.height / 2 - 40
                    )
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)

                VStack(spacing: 16) {
                    HStack {
                        Button {
                            onBatal()
                        } label: {
                            Image(systemName: "xmark")
                                .font(.system(size: 16, weight: .bold))
                                .foregroundStyle(.white)
                                .padding(12)
                                .background(.black.opacity(0.45))
                                .clipShape(Circle())
                        }
                        Spacer()
                    }
                    .padding(.top, 16)
                    .padding(.horizontal, 16)

                    Spacer()

                    HStack(spacing: 6) {
                        ForEach(0..<3, id: \.self) { indeks in
                            Circle()
                                .fill(indeks < model.langkahLiveness ? Warna.brand : .white.opacity(0.3))
                                .frame(width: 8, height: 8)
                        }
                    }

                    Text(teksPetunjuk)
                        .font(Tipografi.kecil)
                        .foregroundStyle(.white)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 9)
                        .background(.black.opacity(0.45))
                        .clipShape(Capsule())

                    Button {
                        model.ambilFoto()
                    } label: {
                        ZStack {
                            Circle()
                                .stroke(.white, lineWidth: 4)
                                .frame(width: 78, height: 78)
                            Circle()
                                .fill(model.livenessLulus ? Warna.brand : .gray)
                                .frame(width: 62, height: 62)
                        }
                    }
                    .disabled(!model.livenessLulus || model.memproses)
                    .padding(.bottom, 26)
                }

                if model.memproses {
                    ProgressView("Memeriksa wajah…")
                        .padding(18)
                        .background(.regularMaterial)
                        .clipShape(RoundedRectangle(cornerRadius: 16))
                }

                if let galat = model.galat {
                    VStack {
                        Spacer()
                        KotakPesan(galat, jenis: .galat)
                            .padding(20)
                    }
                }
            }
        }
        .onAppear {
            model.onHasil = onHasil
        }
    }

    private var warnaPanduanWajah: Color {
        if model.livenessLulus {
            return Color(red: 126.0 / 255.0, green: 226.0 / 255.0, blue: 184.0 / 255.0)
        }
        if model.wajahTerdeteksi {
            return Color(red: 253.0 / 255.0, green: 230.0 / 255.0, blue: 138.0 / 255.0)
        }
        return .white.opacity(0.75)
    }

    private var teksPetunjuk: String {
        if model.livenessLulus {
            return "Liveness terverifikasi — tekan tombol untuk foto"
        }
        if !model.wajahTerdeteksi {
            return "Posisikan wajah di dalam layar"
        }
        switch model.langkahLiveness {
        case 0:
            return "Langkah 1/3: Kedipkan mata"
        case 1:
            return "Langkah 2/3: Tengok kepala ke samping"
        default:
            return "Langkah 3/3: Tengok ke arah sebaliknya"
        }
    }
}

@MainActor
final class FotoWajahCameraModel: ObservableObject {
    @Published var wajahTerdeteksi = false
    @Published var galat: String?
    @Published var memproses = false
    weak var controller: FotoWajahCameraController?
    var onHasil: ((Data) -> Void)?

    func ambilFoto() {
        controller?.ambilFoto()
    }

    func proses(_ gambar: UIImage) {
        guard !memproses else { return }
        memproses = true
        Task.detached(priority: .userInitiated) {
            let hasil = Result { try FotoWajahProcessor.proses(gambar) }
            await MainActor.run {
                self.memproses = false
                switch hasil {
                case .success(let data):
                    self.onHasil?(data)
                case .failure(let error):
                    self.galat = (error as? LocalizedError)?.errorDescription
                        ?? error.localizedDescription
                }
            }
        }
    }
}

final class FotoWajahCameraController: UIViewController,
    AVCaptureVideoDataOutputSampleBufferDelegate,
    AVCapturePhotoCaptureDelegate {
    private let model: FotoWajahCameraModel
    private let session = AVCaptureSession()
    private let sesiQueue = DispatchQueue(label: "id.jagradewata.siapbali.fotowajah.session")
    private let videoQueue = DispatchQueue(label: "id.jagradewata.siapbali.fotowajah.video")
    private var previewLayer: AVCaptureVideoPreviewLayer?
    private var photoOutput: AVCapturePhotoOutput?
    private var videoOutput: AVCaptureVideoDataOutput?
    private var cekTerakhir: CFTimeInterval = 0
    private var positifBerturut = 0

    init(model: FotoWajahCameraModel) {
        self.model = model
        super.init(nibName: nil, bundle: nil)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) tidak didukung")
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .black
        Task { @MainActor in
            model.controller = self
        }
        konfigurasiSesi()
    }

    override func viewWillAppear(_ animated: Bool) {
        super.viewWillAppear(animated)
        sesiQueue.async { [session] in
            if !session.isRunning {
                session.startRunning()
            }
        }
    }

    override func viewDidDisappear(_ animated: Bool) {
        super.viewDidDisappear(animated)
        sesiQueue.async { [session] in
            if session.isRunning {
                session.stopRunning()
            }
        }
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        previewLayer?.frame = view.bounds
    }

    private func konfigurasiSesi() {
        guard AVCaptureDevice.authorizationStatus(for: .video) == .authorized else {
            Task { @MainActor in
                model.galat = "Izin kamera ditolak atau belum diberikan. Buka Profil → Izin Aplikasi untuk mengaktifkan kamera."
            }
            return
        }
        guard let device = AVCaptureDevice.default(
            .builtInWideAngleCamera,
            for: .video,
            position: .front
        ),
        let input = try? AVCaptureDeviceInput(device: device) else {
            Task { @MainActor in
                model.galat = "Kamera depan tidak tersedia di perangkat ini."
            }
            return
        }

        session.beginConfiguration()
        session.sessionPreset = .high
        if session.canAddInput(input) {
            session.addInput(input)
        }

        let photo = AVCapturePhotoOutput()
        if session.canAddOutput(photo) {
            session.addOutput(photo)
            photoOutput = photo
        }

        let video = AVCaptureVideoDataOutput()
        video.alwaysDiscardsLateVideoFrames = true
        video.setSampleBufferDelegate(self, queue: videoQueue)
        if session.canAddOutput(video) {
            session.addOutput(video)
            videoOutput = video
        }

        session.commitConfiguration()

        if let connection = videoOutput?.connection(with: .video),
           connection.isVideoOrientationSupported {
            connection.videoOrientation = .portrait
        }

        let preview = AVCaptureVideoPreviewLayer(session: session)
        preview.videoGravity = .resizeAspectFill
        if let connection = preview.connection,
           connection.isVideoOrientationSupported {
            connection.videoOrientation = .portrait
        }
        view.layer.addSublayer(preview)
        previewLayer = preview
    }

    func ambilFoto() {
        Task { @MainActor in
            model.galat = nil
        }
        guard model.wajahTerdeteksi else {
            Task { @MainActor in
                model.galat = "Wajah belum terdeteksi. Posisikan wajah di dalam layar."
            }
            return
        }
        guard let photoOutput else {
            Task { @MainActor in
                model.galat = "Kamera foto tidak siap."
            }
            return
        }
        let pengaturan = AVCapturePhotoSettings()
        pengaturan.flashMode = .off
        photoOutput.capturePhoto(with: pengaturan, delegate: self)
    }

    func captureOutput(
        _ output: AVCaptureOutput,
        didOutput sampleBuffer: CMSampleBuffer,
        from connection: AVCaptureConnection
    ) {
        let sekarang = CACurrentMediaTime()
        guard sekarang - cekTerakhir >= 0.12 else { return }
        cekTerakhir = sekarang
        guard let pixelBuffer = CMSampleBufferGetImageBuffer(sampleBuffer) else {
            return
        }
        let ada = FaceDetector.adaWajah(pada: pixelBuffer, ambang: 0.12)
        positifBerturut = ada ? positifBerturut + 1 : 0
        let terdeteksi = positifBerturut >= 2
        Task { @MainActor in
            if model.wajahTerdeteksi != terdeteksi {
                model.wajahTerdeteksi = terdeteksi
            }
        }
    }

    func photoOutput(
        _ output: AVCapturePhotoOutput,
        didFinishProcessingPhoto photo: AVCapturePhoto,
        error: Error?
    ) {
        if let error {
            Task { @MainActor in
                model.galat = "Gagal mengambil foto: \(error.localizedDescription)"
            }
            return
        }
        guard let data = photo.fileDataRepresentation(),
              let gambar = UIImage(data: data) else {
            Task { @MainActor in
                model.galat = "Foto tidak dapat dibaca."
            }
            return
        }
        Task { @MainActor in
            model.proses(gambar)
        }
    }
}

struct FotoWajahCameraPreview: UIViewControllerRepresentable {
    let model: FotoWajahCameraModel

    func makeUIViewController(context: Context) -> FotoWajahCameraController {
        FotoWajahCameraController(model: model)
    }

    func updateUIViewController(_ uiViewController: FotoWajahCameraController, context: Context) {}
}

struct KameraFotoWajahView: View {
    @StateObject private var model = FotoWajahCameraModel()

    let onHasil: (Data) -> Void
    let onBatal: () -> Void

    var body: some View {
        GeometryReader { geo in
            ZStack {
                Color.black.ignoresSafeArea()
                FotoWajahCameraPreview(model: model)
                    .ignoresSafeArea()

                Ellipse()
                    .stroke(
                        model.wajahTerdeteksi ? Color.green : Color.white.opacity(0.75),
                        lineWidth: 3
                    )
                    .frame(
                        width: min(geo.size.width * 0.64, 240),
                        height: min(geo.size.height * 0.46, 330)
                    )
                    .position(x: geo.size.width / 2, y: geo.size.height / 2 - 40)
                    .allowsHitTesting(false)

                VStack(spacing: 16) {
                    HStack {
                        Button {
                            onBatal()
                        } label: {
                            Image(systemName: "xmark")
                                .font(.system(size: 16, weight: .bold))
                                .foregroundStyle(.white)
                                .padding(12)
                                .background(.black.opacity(0.45))
                                .clipShape(Circle())
                        }
                        Spacer()
                        Text("Ambil Foto Wajah")
                            .font(Tipografi.judulKecil)
                            .foregroundStyle(.white)
                        Spacer()
                        Color.clear.frame(width: 42, height: 42)
                    }
                    .padding(.top, 16)
                    .padding(.horizontal, 16)

                    Spacer()

                    Text(teksPetunjuk)
                        .font(Tipografi.kecil)
                        .foregroundStyle(.white)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 9)
                        .background(.black.opacity(0.45))
                        .clipShape(Capsule())

                    Button {
                        model.ambilFoto()
                    } label: {
                        ZStack {
                            Circle()
                                .stroke(.white, lineWidth: 4)
                                .frame(width: 78, height: 78)
                            Circle()
                                .fill(model.wajahTerdeteksi ? Warna.brand : .gray)
                                .frame(width: 62, height: 62)
                        }
                    }
                    .disabled(!model.wajahTerdeteksi || model.memproses)
                    .padding(.bottom, 26)
                }

                if model.memproses {
                    ProgressView("Memeriksa & memotong wajah…")
                        .padding(18)
                        .background(.regularMaterial)
                        .clipShape(RoundedRectangle(cornerRadius: 16))
                }

                if let galat = model.galat {
                    VStack {
                        Spacer()
                        KotakPesan(galat, jenis: .galat)
                            .padding(20)
                    }
                }
            }
        }
        .onAppear {
            model.onHasil = onHasil
        }
    }

    private var teksPetunjuk: String {
        if model.wajahTerdeteksi {
            return "Wajah terdeteksi — tekan tombol untuk mengambil foto"
        }
        return "Posisikan wajah di tengah kamera"
    }
}
