#!/usr/bin/env bash
# 在 macOS 上构建原生 Wordbank-macOS.dmg 安装镜像（内含 Wordbank.app 与 Applications 拖拽快捷方式）
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [ -d "$HOME/.cargo/bin" ]; then
  export PATH="$HOME/.cargo/bin:$PATH"
fi

echo "==> [1/2] 构建 Wordbank.app..."
bash "$ROOT/scripts/build-macos-app.sh"

APP_DIR="$ROOT/dist/Wordbank.app"
STAGE_DIR="$ROOT/dist/dmg-stage"
DMG_PATH="$ROOT/dist/Wordbank-macOS.dmg"

echo "==> [2/2] 生成 macOS 安装镜像 Wordbank-macOS.dmg..."
rm -rf "$STAGE_DIR" "$DMG_PATH"
mkdir -p "$STAGE_DIR"
cp -R "$APP_DIR" "$STAGE_DIR/Wordbank.app"
ln -s /Applications "$STAGE_DIR/Applications"

# GitHub Actions macOS 节点上 hdiutil 偶发 Resource busy，最多重试 3 次
for attempt in 1 2 3; do
  if hdiutil create \
    -volname "Wordbank" \
    -srcfolder "$STAGE_DIR" \
    -ov \
    -format UDZO \
    "$DMG_PATH"; then
    break
  fi
  if [ "$attempt" -eq 3 ]; then
    echo "❌ hdiutil create 连续失败" >&2
    exit 1
  fi
  echo "⚠️  hdiutil 暂忙，3 秒后重试（第 ${attempt}/3 次）..."
  sleep 3
done

rm -rf "$STAGE_DIR"

echo "✅ macOS 安装镜像已生成：$DMG_PATH"
