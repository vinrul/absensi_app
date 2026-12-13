import Foundation

/// URLProtocol stub untuk menguji ApiClient tanpa jaringan.
final class StubURLProtocol: URLProtocol {
    struct Response {
        let statusCode: Int
        let headers: [String: String]
        let body: Data
    }

    typealias Handler = (URLRequest) throws -> Response

    private static let kunci = NSLock()
    private static var handler: Handler?
    private static var permintaan: [URLRequest] = []

    static func setHandler(_ handler: @escaping Handler) {
        kunci.lock()
        defer { kunci.unlock() }
        self.handler = handler
        permintaan = []
    }

    static func reset() {
        kunci.lock()
        defer { kunci.unlock() }
        handler = nil
        permintaan = []
    }

    static var requests: [URLRequest] {
        kunci.lock()
        defer { kunci.unlock() }
        return permintaan
    }

    override class func canInit(with request: URLRequest) -> Bool {
        true
    }

    override class func canonicalRequest(for request: URLRequest) -> URLRequest {
        request
    }

    override func startLoading() {
        Self.kunci.lock()
        Self.permintaan.append(request)
        let handler = Self.handler
        Self.kunci.unlock()

        guard let handler else {
            client?.urlProtocol(self, didFailWithError: URLError(.badServerResponse))
            return
        }

        do {
            let hasil = try handler(request)
            let response = HTTPURLResponse(
                url: request.url!,
                statusCode: hasil.statusCode,
                httpVersion: "HTTP/1.1",
                headerFields: hasil.headers
            )!
            client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
            client?.urlProtocol(self, didLoad: hasil.body)
            client?.urlProtocolDidFinishLoading(self)
        } catch {
            client?.urlProtocol(self, didFailWithError: error)
        }
    }

    override func stopLoading() {}
}
