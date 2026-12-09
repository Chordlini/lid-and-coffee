#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=13.0
cargo build --release --locked
app="dist/Lid & Coffee.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
iconset="target/AppIcon.iconset"
rm -rf "$iconset"; mkdir -p "$iconset"
for px in 16 32 128 256 512; do
  /usr/bin/sips -z $px $px assets/icon.png --out "$iconset/icon_${px}x${px}.png" >/dev/null
  /usr/bin/sips -z $((px*2)) $((px*2)) assets/icon.png --out "$iconset/icon_${px}x${px}@2x.png" >/dev/null
done
/usr/bin/iconutil -c icns "$iconset" -o "$app/Contents/Resources/AppIcon.icns"
cp target/release/lid-and-coffee "$app/Contents/MacOS/LidAndCoffee"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>LidAndCoffee</string>
  <key>CFBundleIdentifier</key><string>io.github.chordlini.lid-and-coffee</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundleName</key><string>Lid &amp; Coffee</string>
  <key>CFBundleDisplayName</key><string>Lid &amp; Coffee</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
/usr/bin/plutil -lint "$app/Contents/Info.plist"
/usr/bin/codesign --force --sign - "$app"
printf '\nBuilt: %s/%s\n' "$PWD" "$app"
