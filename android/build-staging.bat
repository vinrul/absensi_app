@echo off
setlocal
cd /d "%~dp0"

if not exist "keystore.properties" (
    echo [GAGAL] android\keystore.properties tidak ditemukan.
    echo Salin keystore.properties.example menjadi keystore.properties lalu isi nilainya.
    exit /b 1
)

echo == Build APK release STAGING (signed) ==
echo    Server: https://absensi-staging.vinrul.my.id
call gradlew.bat clean :app:assembleStagingRelease
if errorlevel 1 (
    echo.
    echo [GAGAL] Build release staging. Periksa pesan Gradle di atas.
    exit /b 1
)

echo.
echo Selesai. Berkas hasil build:
echo   APK : app\build\outputs\apk\staging\release\app-staging-release.apk
