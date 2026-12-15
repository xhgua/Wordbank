#!/usr/bin/env bash
# 在 macOS 上构建原生 Wordbank.app 应用包（含自动生成的 .icns 图标与内置三字体）
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "==> [1/3] 编译 macOS Release 二进制..."
cargo build --release

APP_DIR="$ROOT/dist/Wordbank.app"
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources/assets"

cp "$ROOT/target/release/wordbank" "$APP_DIR/Contents/MacOS/wordbank"
chmod +x "$APP_DIR/Contents/MacOS/wordbank"
cp -R "$ROOT/assets/fonts" "$APP_DIR/Contents/Resources/assets/fonts"
cp "$ROOT/assets/icon.png" "$APP_DIR/Contents/Resources/assets/icon.png"

echo "==> [2/3] 从 assets/icon.png 生成 macOS AppIcon.icns..."
ICONSET="$ROOT/dist/AppIcon.iconset"
rm -rf "$ICONSET"
mkdir -p "$ICONSET"
for sz in 16 32 128 256; do
  sips -z "$sz" "$sz" "$ROOT/assets/icon.png" --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null
  dbl=$((sz * 2))
  if [ "$dbl" -le 256 ]; then
    sips -z "$dbl" "$dbl" "$ROOT/assets/icon.png" --out "$ICONSET/icon_${sz}x${sz}@2x.png" >/dev/null
  fi
done
iconutil -c icns "$ICONSET" -o "$APP_DIR/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET"

echo "==> [3/3] 写入 Info.plist..."
cat > "$APP_DIR/Contents/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>Wordbank</string>
  <key>CFBundleDisplayName</key>
  <string>Wordbank</string>
  <key>CFBundleIdentifier</key>
  <string>com.wordbank.app</string>
  <key>CFBundleVersion</key>
  <string>0.3.0</string>
  <key>CFBundleShortVersionString</key>
  <string>0.3.0</string>
  <key>CFBundleExecutable</key>
  <string>wordbank</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
EOF

echo "✅ macOS 应用包已生成：$APP_DIR"
