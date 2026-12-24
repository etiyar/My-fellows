#!/usr/bin/env bash
# Signs an APK with the private key, rotated from the public hobby key, so it still installs over older versions.
# usage: sign-rotated.sh app.apk        (signs in place)
# env:   ANDROID_KEYSTORE_BASE64, ANDROID_KEYSTORE_PASSWORD   the private PKCS12 key, never stored in the repository
#        APKSIGNER (default: apksigner)
set -euo pipefail
apk="$1"
here="$(cd "$(dirname "$0")" && pwd)"
apksigner="${APKSIGNER:-apksigner}"
pinned="$here/new-cert.sha256"

if [ -z "${ANDROID_KEYSTORE_BASE64:-}" ]; then
  # Once a release went out with the private key, an old-key build could not install over it.
  if [ -f "$pinned" ]; then
    echo "new-cert.sha256 exists but the signing secrets are missing: refusing to ship an old-key APK." >&2
    exit 1
  fi
  echo "No private signing key: the APK keeps the hobby key signature."
  exit 0
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
printf '%s' "$ANDROID_KEYSTORE_BASE64" | tr -d '\r\n ' | base64 -d > "$tmp/new.p12"

old=(--ks "$here/kedi-imza.jks" --ks-pass pass:kedikedi)
new=(--ks "$tmp/new.p12" --ks-type pkcs12 --ks-pass env:ANDROID_KEYSTORE_PASSWORD)

"$apksigner" rotate --out "$tmp/lineage" --old-signer "${old[@]}" --new-signer "${new[@]}"

# Newer apksigner versions rotate only from Android 13 unless told otherwise; rotation works from Android 9 (28).
rotate_from=()
if "$apksigner" sign --help 2>&1 | grep -q -- --rotation-min-sdk-version; then
  rotate_from=(--rotation-min-sdk-version 28)
fi
"$apksigner" sign --min-sdk-version 26 "${rotate_from[@]}" "${old[@]}" --next-signer "${new[@]}" \
  --lineage "$tmp/lineage" --out "$tmp/signed.apk" "$apk"

# The certificate that Android 9 and newer will see must be the pinned one.
seen="$("$apksigner" verify --min-sdk-version 28 --print-certs "$tmp/signed.apk" | grep -m1 -i 'SHA-256 digest' | awk '{print tolower($NF)}')"
if [ -f "$pinned" ] && [ "$seen" != "$(tr -d '\r\n :' < "$pinned" | tr 'A-F' 'a-f')" ]; then
  echo "The APK is signed with a different key than new-cert.sha256." >&2
  exit 1
fi
cp "$tmp/signed.apk" "$apk"
echo "Signed with the private key. Certificate SHA-256: $seen"
