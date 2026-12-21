#!/usr/bin/env bash
# Archive + export IPA STAGING/TESTING SIAP Bali.
# Server: https://absensi-staging.vinrul.my.id
# Bundle ID staging: id.jagradewata.siapbali.staging (nama: SIAP Bali Staging).
# Catatan: untuk upload TestFlight staging, siapkan App ID dan app record terpisah
# di App Store Connect dengan bundle ID tersebut.
# Jalankan di macOS (butuh Xcode + XcodeGen): bash ios/build-staging.sh
set -euo pipefail
cd "$(dirname "$0")"

SKEMA="SiapBaliStaging"
KONFIGURASI="Staging"
HOST_DIHARAPKAN="absensi-staging.vinrul.my.id"
NAMA_TERPASANG_DIHARAPKAN="SIAP Bali Staging"
BUNDLE_DIHARAPKAN="id.jagradewata.siapbali.staging"
NAMA_ARSIP="SiapBali-staging.xcarchive"
FOLDER_EKSPOR="DerivedData/Export-staging"

for alat in xcodebuild xcodegen; do
  if ! command -v "$alat" >/dev/null 2>&1; then
    echo "[GAGAL] '$alat' tidak ditemukan. Jalankan skrip ini di macOS dengan Xcode dan XcodeGen terpasang."
    exit 1
  fi
done

echo "== Regenerasi project Xcode dari project.yml =="
xcodegen generate

echo "== Archive $SKEMA ($KONFIGURASI) -> server $HOST_DIHARAPKAN =="
mkdir -p DerivedData/Archives
rm -rf "DerivedData/Archives/$NAMA_ARSIP" "$FOLDER_EKSPOR"
xcodebuild -project SiapBali.xcodeproj \
  -scheme "$SKEMA" \
  -configuration "$KONFIGURASI" \
  -destination 'generic/platform=iOS' \
  -archivePath "DerivedData/Archives/$NAMA_ARSIP" \
  -allowProvisioningUpdates \
  archive

INFO_PLIST="DerivedData/Archives/$NAMA_ARSIP/Products/Applications/SiapBali.app/Info.plist"
HOST_TERPASANG="$(/usr/libexec/PlistBuddy -c 'Print :API_HOST' "$INFO_PLIST")"
BUNDLE_TERPASANG="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$INFO_PLIST")"
NAMA_TERPASANG="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleDisplayName' "$INFO_PLIST")"
if [ "$HOST_TERPASANG" != "$HOST_DIHARAPKAN" ] \
  || [ "$BUNDLE_TERPASANG" != "$BUNDLE_DIHARAPKAN" ] \
  || [ "$NAMA_TERPASANG" != "$NAMA_TERPASANG_DIHARAPKAN" ]; then
  echo "[GAGAL] Identitas arsip tidak sesuai:"
  echo "  API_HOST=$HOST_TERPASANG (harus $HOST_DIHARAPKAN)"
  echo "  BUNDLE=$BUNDLE_TERPASANG (harus $BUNDLE_DIHARAPKAN)"
  echo "  NAMA=$NAMA_TERPASANG (harus $NAMA_TERPASANG_DIHARAPKAN)"
  exit 1
fi
echo "Terverifikasi: API_HOST=$HOST_TERPASANG, bundle=$BUNDLE_TERPASANG, nama=$NAMA_TERPASANG"

echo "== Export IPA =="
xcodebuild -exportArchive \
  -archivePath "DerivedData/Archives/$NAMA_ARSIP" \
  -exportOptionsPlist ExportOptions.plist \
  -exportPath "$FOLDER_EKSPOR" \
  -allowProvisioningUpdates

echo
echo "Selesai: $FOLDER_EKSPOR/SiapBali.ipa"
echo "Server : https://$HOST_DIHARAPKAN/api/v1/"
