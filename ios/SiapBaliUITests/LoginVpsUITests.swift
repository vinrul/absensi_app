import XCTest

/// Smoke test manual ke VPS. Tidak dijalankan oleh scheme utama.
///
/// Kredensial dibaca dari environment agar password tidak tersimpan di repo:
/// `SIAP_VPS_NRP` (default `99999991`) dan `SIAP_VPS_PASSWORD` (wajib).
/// Test berhenti di layar Ganti Password karena akun uji memiliki
/// `must_change_password=true`.
final class LoginVpsUITests: XCTestCase {
    func testLoginAkunUjiMembukaGantiPassword() throws {
        let env = ProcessInfo.processInfo.environment
        let nrpUji = env["SIAP_VPS_NRP"] ?? "99999991"
        guard let passwordUji = env["SIAP_VPS_PASSWORD"], !passwordUji.isEmpty else {
            throw XCTSkip("Set SIAP_VPS_PASSWORD untuk menjalankan smoke test VPS.")
        }

        let app = XCUIApplication()
        app.launch()

        let nrp = app.textFields["login_nrp"]
        if !nrp.waitForExistence(timeout: 15) {
            // Sesi dari run sebelumnya tersimpan di Keychain. Keluar dulu agar
            // test tetap menguji jalur login, bukan hanya memulihkan sesi.
            let keluar = app.buttons["Keluar dari akun"]
            XCTAssertTrue(
                keluar.waitForExistence(timeout: 10),
                "Layar awal bukan Login atau Ganti Password"
            )
            keluar.tap()
            XCTAssertTrue(
                nrp.waitForExistence(timeout: 15),
                "Setelah keluar, layar Login seharusnya tampil"
            )
        }

        nrp.tap()
        nrp.typeText(nrpUji)

        let password = app.secureTextFields["login_password"]
        XCTAssertTrue(password.waitForExistence(timeout: 5))
        password.tap()
        password.typeText(passwordUji)

        let selesai = app.buttons["Selesai"]
        if selesai.waitForExistence(timeout: 2) {
            selesai.tap()
        }

        let masuk = app.buttons["Masuk"]
        XCTAssertTrue(masuk.waitForExistence(timeout: 5))
        masuk.tap()

        XCTAssertTrue(
            app.staticTexts["Ganti Password"].waitForExistence(timeout: 30),
            "Login VPS seharusnya mengarah ke layar Ganti Password"
        )

        let lampiran = XCTAttachment(screenshot: app.screenshot())
        lampiran.name = "01-ganti-password"
        lampiran.lifetime = .keepAlways
        add(lampiran)
    }
}
