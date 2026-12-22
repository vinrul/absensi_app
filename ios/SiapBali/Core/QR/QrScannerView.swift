import AVFoundation
import Combine
import SwiftUI
import UIKit

@MainActor
final class QrScannerModel: ObservableObject {
    @Published var galat: String?
    var kodeTerbaca = false
    weak var controller: QrScannerController?
    var onHasil: ((String) -> Void)?

    func terima(_ kode: String) {
        guard !kodeTerbaca else { return }
        kodeTerbaca = true
        onHasil?(kode)
    }
}

final class QrScannerController: UIViewController, AVCaptureMetadataOutputObjectsDelegate {
    private let model: QrScannerModel
    private let session = AVCaptureSession()
    private let sesiQueue = DispatchQueue(label: "id.jagradewata.siapbali.qr")
    private var previewLayer: AVCaptureVideoPreviewLayer?

    init(model: QrScannerModel) {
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
                model.galat = "Izin kamera belum diberikan. Buka Profil → Izin Aplikasi untuk mengaktifkan kamera."
            }
            return
        }
        guard let device = AVCaptureDevice.default(
            .builtInWideAngleCamera,
            for: .video,
            position: .back
        ),
        let input = try? AVCaptureDeviceInput(device: device) else {
            Task { @MainActor in
                model.galat = "Kamera belakang tidak tersedia."
            }
            return
        }

        session.beginConfiguration()
        if session.canAddInput(input) {
            session.addInput(input)
        }

        let output = AVCaptureMetadataOutput()
        if session.canAddOutput(output) {
            session.addOutput(output)
            output.setMetadataObjectsDelegate(self, queue: DispatchQueue.main)
            output.metadataObjectTypes = [.qr]
        }
        session.commitConfiguration()

        let preview = AVCaptureVideoPreviewLayer(session: session)
        preview.videoGravity = .resizeAspectFill
        view.layer.addSublayer(preview)
        previewLayer = preview
    }

    func metadataOutput(
        _ output: AVCaptureMetadataOutput,
        didOutput metadataObjects: [AVMetadataObject],
        from connection: AVCaptureConnection
    ) {
        guard let objek = metadataObjects.first as? AVMetadataMachineReadableCodeObject,
              let isi = objek.stringValue else {
            return
        }
        sesiQueue.async { [session] in
            if session.isRunning {
                session.stopRunning()
            }
        }
        Task { @MainActor in
            model.terima(isi)
        }
    }
}

struct QrPreview: UIViewControllerRepresentable {
    let model: QrScannerModel

    func makeUIViewController(context: Context) -> QrScannerController {
        QrScannerController(model: model)
    }

    func updateUIViewController(_ uiViewController: QrScannerController, context: Context) {}
}

struct QrScannerView: View {
    @StateObject private var model = QrScannerModel()

    let onHasil: (String) -> Void
    let onBatal: () -> Void

    var body: some View {
        ZStack {
            Color.black.ignoresSafeArea()
            QrPreview(model: model)
                .ignoresSafeArea()

            VStack(spacing: 18) {
                HStack {
                    Spacer()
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
                }
                .padding(.top, 16)
                .padding(.horizontal, 16)

                Spacer()

                RoundedRectangle(cornerRadius: 20, style: .continuous)
                    .stroke(.white, lineWidth: 3)
                    .frame(width: 250, height: 250)

                Text("Arahkan kamera ke QR resmi SIAP Bali")
                    .font(Tipografi.kecil)
                    .foregroundStyle(.white)
                    .padding(.horizontal, 14)
                    .padding(.vertical, 9)
                    .background(.black.opacity(0.45))
                    .clipShape(Capsule())

                Spacer()

                Button("Tutup") {
                    onBatal()
                }
                .font(Tipografi.label)
                .foregroundStyle(.white)
                .padding(.bottom, 30)
            }

            if let galat = model.galat {
                KotakPesan(galat, jenis: .galat)
                    .padding(24)
            }
        }
        .onAppear {
            model.onHasil = onHasil
        }
    }
}
