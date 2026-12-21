@echo off
setlocal
cd /d "%~dp0"

if not exist "keystore.properties" (
    echo [GAGAL] android\keystore.properties tidak ditemukan.
    echo Salin keystore.properties.example menjadi keystore.properties lalu isi nilainya.
    exit /b 1
)

echo == Build APK release PRODUKSI (signed) dan AAB ==
echo    Server: https://absensi.jagradewata.id
call gradlew.bat clean :app:assembleProduksiRelease :app:bundleProduksiRelease
if errorlevel 1 (
    echo.
    echo [GAGAL] Build release produksi. Periksa pesan Gradle di atas.
    exit /b 1
)

echo.
echo Selesai. Berkas hasil build:
echo   APK : app\build\outputs\apk\produksi\release\app-produksi-release.apk
echo   AAB : app\build\outputs\bundle\produksiRelease\app-produksi-release.aab
