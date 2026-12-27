#!/usr/bin/env bash
# Sign, notarize and staple a macOS app. Runs in desktop-release.yml once the
# secrets in docs/signing.md are set.
#
#   tools/sign-mac.sh "Faultline 2030.app"
set -euo pipefail

app=$1
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
keychain=$work/sign.keychain-db
trap 'security delete-keychain "$keychain" 2>/dev/null || true; rm -rf "$work"' EXIT

printf %s "$MAC_CERT_P12" | base64 --decode > "$work/cert.p12"
printf %s "$NOTARY_KEY_P8" | base64 --decode > "$work/notary.p8"

pass=$(uuidgen)
security create-keychain -p "$pass" "$keychain"
security set-keychain-settings -lut 3600 "$keychain"
security unlock-keychain -p "$pass" "$keychain"
security import "$work/cert.p12" -k "$keychain" -P "$MAC_CERT_PASSWORD" -T /usr/bin/codesign
security set-key-partition-list -S apple-tool:,apple: -s -k "$pass" "$keychain" > /dev/null
# codesign only finds identities in keychains on the search list.
security list-keychains -d user -s "$keychain" login.keychain-db

identity=$(security find-identity -v -p codesigning "$keychain" | awk '/Developer ID Application/ { print $2; exit }')
[ -n "$identity" ] || { echo "The certificate is not a Developer ID Application certificate." >&2; exit 1; }

codesign --force --timestamp --options runtime \
  --entitlements "$here/../rust/desktop/macos.entitlements" --sign "$identity" "$app"
codesign --verify --strict --verbose=2 "$app"

ditto -c -k --keepParent "$app" "$work/app.zip"
xcrun notarytool submit "$work/app.zip" --wait --timeout 20m \
  --key "$work/notary.p8" --key-id "$NOTARY_KEY_ID" --issuer "$NOTARY_ISSUER_ID" | tee "$work/notary.txt"
grep -q 'status: Accepted' "$work/notary.txt" || { echo "Apple did not accept the build." >&2; exit 1; }
xcrun stapler staple "$app"
spctl --assess --type execute --verbose=2 "$app"
