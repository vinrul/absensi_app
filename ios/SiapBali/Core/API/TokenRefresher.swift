import Foundation

/// Penyelaras refresh token.
///
/// Actor ini memastikan hanya satu permintaan refresh yang berjalan. Pemanggil
/// lain menunggu hasil yang sama, sehingga refresh token tidak dipakai dua kali.
actor TokenRefresher {
    private let baseURL: URL
    private let session: any SessionProviding
    private let urlSession: URLSession
    private let encoder = JSONEncoder()
    private let decoder = JSONDecoder()
    private let onPerluPembaruan: (@Sendable (InfoPembaruanWajib) -> Void)?
    private var permintaanBerjalan: Task<Bool, Never>?
    private var pembaruanTerakhir: InfoPembaruanWajib?

    init(
        baseURL: URL,
        session: any SessionProviding,
        urlSession: URLSession,
        onPerluPembaruan: (@Sendable (InfoPembaruanWajib) -> Void)? = nil
    ) {
        self.baseURL = baseURL
        self.session = session
        self.urlSession = urlSession
        self.onPerluPembaruan = onPerluPembaruan
    }

    /// Payload 426 terakhir dari refresh (dibaca ApiClient untuk melempar error).
    func pembaruanWajib() -> InfoPembaruanWajib? {
        pembaruanTerakhir
    }

    /// Mengembalikan true bila token sudah segar.
    ///
    /// `oldAccessToken` dipakai untuk mendeteksi apakah permintaan lain sudah
    /// memperbarui token saat kita menunggu lock.
    func refresh(oldAccessToken: String? = nil) async -> Bool {
        if let permintaanBerjalan {
            return await permintaanBerjalan.value
        }

        let tugas = Task { [weak self] in
            guard let self else { return false }
            return await self.lakukanRefresh(oldAccessToken: oldAccessToken)
        }
        permintaanBerjalan = tugas
        let hasil = await tugas.value
        permintaanBerjalan = nil
        return hasil
    }

    private func lakukanRefresh(oldAccessToken: String?) async -> Bool {
        pembaruanTerakhir = nil
        let aksesSekarang = await session.accessToken()
        if let oldAccessToken, let aksesSekarang, aksesSekarang != oldAccessToken {
            return true
        }
        guard let segar = await session.refreshToken() else {
            return false
        }
        guard let body = try? encoder.encode(RefreshRequest(refreshToken: segar)) else {
            return false
        }

        var request = URLRequest(url: baseURL.appendingPathComponent(Endpoint.refresh.path))
        request.httpMethod = Endpoint.refresh.method
        request.timeoutInterval = 20
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        request.setValue("application/json; charset=utf-8", forHTTPHeaderField: "Content-Type")
        for (nama, nilai) in ApiHeader.headers {
            request.setValue(nilai, forHTTPHeaderField: nama)
        }
        request.httpBody = body

        do {
            let (data, response) = try await urlSession.data(for: request)
            guard let http = response as? HTTPURLResponse else {
                return false
            }
            if http.statusCode == 401 {
                await session.clearSession()
                return false
            }
            if http.statusCode == 426 {
                if let info = ApiError.infoPembaruan(dari: data) {
                    pembaruanTerakhir = info
                    onPerluPembaruan?(info)
                }
                return false
            }
            guard (200..<300).contains(http.statusCode) else {
                return false
            }
            let token = try decoder.decode(TokenResponse.self, from: data)
            await session.updateTokens(
                accessToken: token.accessToken,
                refreshToken: token.refreshToken
            )
            return true
        } catch {
            return false
        }
    }
}
