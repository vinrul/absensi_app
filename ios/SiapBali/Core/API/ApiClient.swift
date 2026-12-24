import Foundation

/// Klien HTTP untuk seluruh endpoint `/api/v1`.
///
/// Tanggung jawab:
/// - menyusun URL dan header bearer;
/// - mendekode error envelope `{ "error": { ... } }`;
/// - memperbarui access token sekali saat menerima 401.
actor ApiClient {
    nonisolated let baseURL: URL
    private let session: any SessionProviding
    private let urlSession: URLSession
    private let refresher: TokenRefresher
    private let encoder = JSONEncoder()
    private let decoder = JSONDecoder()
    private let onPerluPembaruan: (@Sendable (InfoPembaruanWajib) -> Void)?

    init(
        baseURL: URL,
        session: any SessionProviding,
        urlSession: URLSession = .shared,
        onPerluPembaruan: (@Sendable (InfoPembaruanWajib) -> Void)? = nil
    ) {
        self.baseURL = baseURL
        self.session = session
        self.urlSession = urlSession
        self.onPerluPembaruan = onPerluPembaruan
        self.refresher = TokenRefresher(
            baseURL: baseURL,
            session: session,
            urlSession: urlSession,
            onPerluPembaruan: onPerluPembaruan
        )
        encoder.outputFormatting = [.sortedKeys]
    }

    /// Mengubah DTO request menjadi JSON. Dipisah agar test dapat memeriksa body.
    func encode<T: Encodable>(_ nilai: T) throws -> Data {
        do {
            return try encoder.encode(nilai)
        } catch {
            throw ApiError.decoding(error.localizedDescription)
        }
    }

    /// Memaksa refresh; dipakai AuthRepository bila perlu.
    func refreshTokens() async -> Bool {
        await refresher.refresh()
    }

    func request<T: Decodable>(
        _ endpoint: Endpoint,
        body: Data? = nil,
        contentType: String? = nil,
        authenticated: Bool = true
    ) async throws -> T {
        let data = try await eksekusi(
            endpoint,
            body: body,
            contentType: contentType,
            authenticated: authenticated
        )
        do {
            return try decoder.decode(T.self, from: data)
        } catch {
            throw ApiError.decoding(error.localizedDescription)
        }
    }

    func requestVoid(
        _ endpoint: Endpoint,
        body: Data? = nil,
        contentType: String? = nil,
        authenticated: Bool = true
    ) async throws {
        _ = try await eksekusi(
            endpoint,
            body: body,
            contentType: contentType,
            authenticated: authenticated
        )
    }

    /// Mengambil respons mentah (mis. foto) dengan bearer token.
    func rawData(
        _ endpoint: Endpoint,
        authenticated: Bool = true
    ) async throws -> Data {
        try await eksekusi(
            endpoint,
            body: nil,
            contentType: nil,
            authenticated: authenticated,
            cachePolicy: .reloadIgnoringLocalCacheData
        )
    }

    private func eksekusi(
        _ endpoint: Endpoint,
        body: Data?,
        contentType: String?,
        authenticated: Bool,
        cachePolicy: URLRequest.CachePolicy = .useProtocolCachePolicy
    ) async throws -> Data {
        var token: String?
        if authenticated {
            token = await session.accessToken()
            guard token != nil else {
                throw ApiError.unauthorized
            }
        }

        var (data, response) = try await kirim(
            endpoint,
            body: body,
            contentType: contentType,
            token: token,
            cachePolicy: cachePolicy
        )

        if response.statusCode == 401 && authenticated {
            let segar = await refresher.refresh(oldAccessToken: token)
            if segar {
                token = await session.accessToken()
                (data, response) = try await kirim(
                    endpoint,
                    body: body,
                    contentType: contentType,
                    token: token,
                    cachePolicy: cachePolicy
                )
            } else if let info = await refresher.pembaruanWajib() {
                throw ApiError.perluPembaruan(info)
            }
        }

        if response.statusCode == 426 {
            let galat = kesalahanDari(data: data, status: 426)
            if case .perluPembaruan(let info) = galat {
                onPerluPembaruan?(info)
            }
            throw galat
        }

        guard (200..<300).contains(response.statusCode) else {
            throw kesalahanDari(data: data, status: response.statusCode)
        }
        return data
    }

    private func kirim(
        _ endpoint: Endpoint,
        body: Data?,
        contentType: String?,
        token: String?,
        cachePolicy: URLRequest.CachePolicy
    ) async throws -> (Data, HTTPURLResponse) {
        var komponen = URLComponents(
            url: baseURL.appendingPathComponent(endpoint.path),
            resolvingAgainstBaseURL: false
        )
        if !endpoint.queryItems.isEmpty {
            komponen?.queryItems = endpoint.queryItems
        }
        guard let url = komponen?.url else {
            throw ApiError.invalidResponse
        }

        var request = URLRequest(url: url)
        request.httpMethod = endpoint.method
        request.timeoutInterval = 60
        request.cachePolicy = cachePolicy
        request.setValue("application/json", forHTTPHeaderField: "Accept")
        for (nama, nilai) in ApiHeader.headers {
            request.setValue(nilai, forHTTPHeaderField: nama)
        }

        if let body {
            request.httpBody = body
            request.setValue(
                contentType ?? "application/json; charset=utf-8",
                forHTTPHeaderField: "Content-Type"
            )
        }
        if let token {
            request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        }

        do {
            let (data, response) = try await urlSession.data(for: request)
            guard let http = response as? HTTPURLResponse else {
                throw ApiError.invalidResponse
            }
            return (data, http)
        } catch let error as ApiError {
            throw error
        } catch {
            throw ApiError.network(
                "Tidak dapat terhubung ke server. Periksa jaringan atau alamat server."
            )
        }
    }

    private func kesalahanDari(data: Data, status: Int) -> ApiError {
        if status == 426, let info = ApiError.infoPembaruan(dari: data) {
            return .perluPembaruan(info)
        }
        if let body = try? decoder.decode(ApiErrorBody.self, from: data),
           let pesan = body.error.message?.trimmingCharacters(in: .whitespacesAndNewlines),
           !pesan.isEmpty {
            return .http(status: status, code: body.error.code, message: pesan)
        }

        let pesan: String
        switch status {
        case 401:
            pesan = "Sesi berakhir, silakan login kembali"
        case 403:
            pesan = "Anda tidak memiliki akses"
        case 404:
            pesan = "Data tidak ditemukan"
        default:
            pesan = "Permintaan gagal (\(status))"
        }
        return .http(status: status, code: nil, message: pesan)
    }
}
