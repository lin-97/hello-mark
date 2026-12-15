#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release --locked
out="../release/HelloMark-2.0-alpha.2"
app="$out/HelloMark Preview.app"
zip="$out/HelloMark-2.0.0-alpha.2-macos-$(uname -m).zip"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
install -m 755 target/release/hellomark-preview "$app/Contents/MacOS/HelloMark Preview"
cp ../src-tauri/icons/icon.icns "$app/Contents/Resources/HelloMark.icns"
cp ../LICENSE LICENSE-LUCIDE "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>app.hellomd.desktop.preview</string>
  <key>CFBundleDisplayName</key><string>HelloMark Preview</string>
  <key>CFBundleName</key><string>HelloMark Preview</string>
  <key>CFBundleExecutable</key><string>HelloMark Preview</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>2.0.0</string>
  <key>CFBundleVersion</key><string>2</string>
  <key>CFBundleIconFile</key><string>HelloMark.icns</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist"
codesign --force --sign - --timestamp=none "$app"
codesign --verify --deep --strict --verbose=2 "$app"
ditto -c -k --keepParent "$app" "$zip"
unzip -tq "$zip"
(cd "$out" && shasum -a 256 "$(basename "$zip")" > SHA256SUMS)
echo "$app"
