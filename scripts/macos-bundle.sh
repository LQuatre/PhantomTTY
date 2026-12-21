#!/bin/bash
# Builds the release binary and wraps it as target/release/inalterm.app, ad-hoc signed (no notarization).
# A bare binary has no bundle identity on macOS: no Dock icon, no proper focus, no per-app permission prompts.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
app="target/release/inalterm.app"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

cargo build --release -p inalterm

version="$(sed -n '/^\[workspace.package\]/,/^\[/{s/^version *= *"\(.*\)"/\1/p;}' Cargo.toml | head -n1)"

# the icon: icon.svg drawn on a rounded square, then every size macOS wants
swiftc -O scripts/macos-icon.swift -o "$work/icon-tool"
"$work/icon-tool" crates/inalterm/assets/icon.svg "$work/icon.png"
set_dir="$work/inalterm.iconset"
mkdir "$set_dir"
for s in 16 32 128 256 512; do
    sips -z "$s" "$s" "$work/icon.png" --out "$set_dir/icon_${s}x${s}.png" >/dev/null
    sips -z "$((s * 2))" "$((s * 2))" "$work/icon.png" --out "$set_dir/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$set_dir" -o "$work/inalterm.icns"

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/release/inalterm "$app/Contents/MacOS/inalterm"
cp "$work/inalterm.icns" "$app/Contents/Resources/inalterm.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>inalterm</string>
    <key>CFBundleDisplayName</key><string>inalterm</string>
    <key>CFBundleIdentifier</key><string>com.gelenmedya.inalterm</string>
    <key>CFBundleExecutable</key><string>inalterm</string>
    <key>CFBundleIconFile</key><string>inalterm</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>${version}</string>
    <key>CFBundleVersion</key><string>${version}</string>
    <key>LSMinimumSystemVersion</key><string>13.0</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST

codesign --force --deep -s - "$app"
echo "built $app ($version)"
