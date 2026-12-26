#!/bin/bash
# Makes "My Fellows.app" for both kinds of Mac out of a release build. Runs on macOS only.
# Usage: kod/kedi-mac/bundle.sh <output folder>
set -euo pipefail
out="$(mkdir -p "$1" && cd "$1" && pwd)"
cd "$(dirname "$0")/.."
version="$(sed -n 's/^version = "\(.*\)"/\1/p' kedi-mac/Cargo.toml | head -1)"
export MACOSX_DEPLOYMENT_TARGET=11.0
for t in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release -p kedi-mac --target "$t"
done
app="$out/My Fellows.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create -output "$app/Contents/MacOS/my-fellows" target/{aarch64,x86_64}-apple-darwin/release/kedi-mac

icons="$(mktemp -d)/icon.iconset"
mkdir -p "$icons"
for s in 16 32 128 256 512; do
  sips -z $s $s kedi-win/ikon/ikon_onizleme.png --out "$icons/icon_${s}x${s}.png" >/dev/null
  sips -z $((s * 2)) $((s * 2)) kedi-win/ikon/ikon_onizleme.png --out "$icons/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/icon.icns"

# LSUIElement: a menu bar program, not in the Dock.
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>io.github.etiyar.my-fellows</string>
  <key>CFBundleName</key><string>My Fellows</string>
  <key>CFBundleExecutable</key><string>my-fellows</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
# Without an Apple membership there is only this signature: the first start needs "Open Anyway" in the system settings.
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" "$out/My-Fellows-mac.zip"
