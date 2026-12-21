import Foundation

/// Lapisan autentikasi yang dipakai layar dan AppEnvironment.
actor AuthRepository {
    private let api: ApiClient
    private let session: SessionStore

    init(api: ApiClient, session: SessionStore) {
        self.api = api
        self.session = session
    }

    func login(nrp: String, password: String) async throws -> User {
        let deviceId = await session.deviceID()
        let body = try await api.encode(
            LoginRequest(
                nrp: nrp.trimmingCharacters(in: .whitespacesAndNewlines),
                password: password,
                deviceId: deviceId,
                client: "ios"
            )
        )
        let respons: LoginResponse = try await api.request(
            .login,
            body: body,
            authenticated: false
        )
        await session.simpanLogin(
            accessToken: respons.accessToken,
            refreshToken: respons.refreshToken,
            user: respons.user
        )
        return respons.user
    }

    func me() async throws -> User {
        let pengguna: User = try await api.request(.me)
        await session.simpanPengguna(pengguna)
        return pengguna
    }

    /// Logout selalu menghapus sesi lokal, termasuk bila server tidak terjangkau.
    func logout() async {
        try? await api.requestVoid(.logout)
        await session.clearSession()
    }

    /// Server mencabut seluruh refresh token setelah password berhasil diubah.
    func changePassword(oldPassword: String, newPassword: String) async throws {
        let body = try await api.encode(
            UbahPasswordRequest(oldPassword: oldPassword, newPassword: newPassword)
        )
        try await api.requestVoid(.changePassword, body: body)
        await session.clearSession()
    }

    func updateProfile(_ request: UbahProfilRequest) async throws -> User {
        let body = try await api.encode(request)
        let pengguna: User = try await api.request(.ubahProfil, body: body)
        await session.simpanPengguna(pengguna)
        return pengguna
    }

    func uploadFoto(
        data: Data,
        mimeType: String = "image/jpeg",
        fileName: String = "foto-profil.jpg"
    ) async throws -> User {
        let boundary = "SiapBali-\(UUID().uuidString)"
        var body = Data()
        body.append(Data("--\(boundary)\r\n".utf8))
        body.append(
            Data(
                "Content-Disposition: form-data; name=\"file\"; filename=\"\(fileName)\"\r\n".utf8
            )
        )
        body.append(Data("Content-Type: \(mimeType)\r\n\r\n".utf8))
        body.append(data)
        body.append(Data("\r\n--\(boundary)--\r\n".utf8))

        let pengguna: User = try await api.request(
            .unggahFoto,
            body: body,
            contentType: "multipart/form-data; boundary=\(boundary)"
        )
        await session.simpanPengguna(pengguna)
        return pengguna
    }

    func fotoData(personelId: String) async throws -> Data {
        try await api.rawData(.fotoProfil(id: personelId))
    }

    // ---------------------------------------------------------------- wajah

    func daftarFotoWajah() async throws -> [FotoWajah] {
        try await api.request(.fotoWajah)
    }

    func unggahFotoWajah(_ daftar: [BerkasFotoWajah]) async throws -> [FotoWajah] {
        let boundary = "SiapBali-\(UUID().uuidString)"
        var body = Data()
        for berkas in daftar {
            body.append(Data("--\(boundary)\r\n".utf8))
            body.append(
                Data(
                    "Content-Disposition: form-data; name=\"foto\"; filename=\"\(berkas.nama)\"\r\n".utf8
                )
            )
            body.append(Data("Content-Type: \(berkas.mime)\r\n\r\n".utf8))
            body.append(berkas.data)
            body.append(Data("\r\n".utf8))
        }
        body.append(Data("--\(boundary)--\r\n".utf8))

        return try await api.request(
            .unggahFotoWajah,
            body: body,
            contentType: "multipart/form-data; boundary=\(boundary)"
        )
    }

    func hapusFotoWajah(id: String) async throws {
        try await api.requestVoid(.hapusFotoWajah(id: id))
    }

    /// Mengambil berkas foto wajah dengan bearer token dari `foto_url` server.
    func fotoWajahData(fotoUrl: String) async throws -> Data {
        let path = fotoUrl
            .replacingOccurrences(of: "/api/v1/", with: "")
            .trimmingCharacters(in: CharacterSet(charactersIn: "/"))
        return try await api.rawData(.berkas(path: path))
    }

    func refreshSession() async -> Bool {
        await api.refreshTokens()
    }

    func currentUser() async -> User? {
        await session.pengguna()
    }

    func isLoggedIn() async -> Bool {
        await session.accessToken() != nil
    }

    func deviceID() async -> String {
        await session.deviceID()
    }
}
