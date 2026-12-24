import Combine
import Foundation

/// Titik pusat dependensi aplikasi.
@MainActor
final class AppEnvironment: ObservableObject {
    let configuration: APIConfiguration
    let sessionStore: SessionStore
    let apiClient: ApiClient
    let authRepository: AuthRepository
    let absensiRepository: AbsensiRepository
    let absensiQueue: AbsensiQueueService
    let strongPointRepository: StrongPointRepository
    let strongPointQueue: StrongPointQueueService
    let serverClock: ServerClock
    let appSession: AppSession
    let statusPembaruan: StatusPembaruan

    init(configuration: APIConfiguration = .fromBundle()) {
        self.configuration = configuration

        let sessionStore = SessionStore()
        let konfigurasiURL = URLSessionConfiguration.ephemeral
        konfigurasiURL.timeoutIntervalForRequest = 60
        konfigurasiURL.timeoutIntervalForResource = 120

        let statusPembaruan = StatusPembaruan()
        let urlSession = URLSession(configuration: konfigurasiURL)
        let apiClient = ApiClient(
            baseURL: configuration.baseURL,
            session: sessionStore,
            urlSession: urlSession,
            onPerluPembaruan: { [weak statusPembaruan] info in
                Task { @MainActor in
                    statusPembaruan?.catat(info)
                }
            }
        )
        let authRepository = AuthRepository(api: apiClient, session: sessionStore)
        let absensiQueue = AbsensiQueueService(
            api: apiClient,
            session: sessionStore,
            store: AbsensiQueueStore()
        )
        let strongPointQueue = StrongPointQueueService(
            api: apiClient,
            store: StrongPointQueueStore()
        )

        self.sessionStore = sessionStore
        self.statusPembaruan = statusPembaruan
        self.apiClient = apiClient
        self.authRepository = authRepository
        self.absensiRepository = AbsensiRepository(api: apiClient)
        self.absensiQueue = absensiQueue
        self.strongPointRepository = StrongPointRepository(api: apiClient)
        self.strongPointQueue = strongPointQueue
        self.serverClock = ServerClock(api: apiClient)
        self.appSession = AppSession(
            authRepository: authRepository,
            sessionStore: sessionStore,
            absensiQueue: absensiQueue,
            strongPointQueue: strongPointQueue
        )
        PushNotificationManager.shared.konfigurasi(
            api: apiClient,
            sessionStore: sessionStore
        )
    }
}
