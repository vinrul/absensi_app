import AVFoundation
import Observation
import QuartzCore
import SwiftUI
import UIKit

@MainActor
@Observable
final class SelfieCameraModel {
    var wajahTerdeteksi = false
    var galat: String?
    var memproses = false
    weak var controller: SelfieCameraController?
    var onHasil: ((HasilSelfie) -> Void)?

    func aturWajah(_ ada: Bool) {
        wajahTerdeteksi = ada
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
                    self.onHasil?(hasil)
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
                model.galat = "Izin kamera belum diberikan."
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
        session.sessionPreset = .photo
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
           connection.isVideoRotationAngleSupported(90) {
            connection.videoRotationAngle = 90
        }

        let preview = AVCaptureVideoPreviewLayer(session: session)
        preview.videoGravity = .resizeAspectFill
        if let connection = preview.connection,
           connection.isVideoRotationAngleSupported(90) {
            connection.videoRotationAngle = 90
        }
        view.layer.addSublayer(preview)
        previewLayer = preview
    }

    func ambilFoto() {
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
        guard sekarang - cekTerakhir >= 0.3 else { return }
        cekTerakhir = sekarang
        guard let pixelBuffer = CMSampleBufferGetImageBuffer(sampleBuffer) else {
            return
        }
        let ada = FaceDetector.adaWajah(pada: pixelBuffer)
        Task { @MainActor in
            model.aturWajah(ada)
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
    @State private var model = SelfieCameraModel()

    let onHasil: (HasilSelfie) -> Void
    let onBatal: () -> Void

    var body: some View {
        ZStack {
            Color.black.ignoresSafeArea()
            SelfiePreview(model: model)
                .ignoresSafeArea()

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

                Text(
                    model.wajahTerdeteksi
                        ? "Wajah terdeteksi — tekan tombol untuk foto"
                        : "Posisikan wajah di dalam layar"
                )
                .font(Tipografi.kecil)
                .foregroundStyle(.white)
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
        .onAppear {
            model.onHasil = onHasil
        }
    }
}
