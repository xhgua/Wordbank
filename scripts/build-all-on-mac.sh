#!/usr/bin/env bash
# 在 macOS 上一键产出双端可执行文件：
# 1. dist/Wordbank.app                  (macOS 原生应用包)
# 2. dist/Wordbank-Windows-x64/         (Windows x64 可执行文件 + 内置字体，基于 cargo-xwin)
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "========================================"
echo "  1. 构建 macOS 原生应用包"
echo "========================================"
bash "$ROOT/scripts/build-macos-app.sh"

echo ""
echo "========================================"
echo "  2. 交叉编译 Windows x64 (cargo-xwin)"
echo "========================================"
if ! command -v cargo-xwin >/dev/null 2>&1; then
  echo "❌ 未检测到 cargo-xwin，请先在终端安装："
  echo "   brew install cargo-xwin llvm"
  echo "   rustup target add x86_64-pc-windows-msvc"
  exit 1
fi

# 让 build.rs 能找到 Homebrew 的 llvm-rc，以把 assets/icon.ico 嵌入 wordbank.exe
if [ -d "/opt/homebrew/opt/llvm/bin" ]; then
  export PATH="/opt/homebrew/opt/llvm/bin:$PATH"
elif [ -d "/usr/local/opt/llvm/bin" ]; then
  export PATH="/usr/local/opt/llvm/bin:$PATH"
fi

cargo xwin build --release --target x86_64-pc-windows-msvc

WIN_DIST="$ROOT/dist/Wordbank-Windows-x64"
rm -rf "$WIN_DIST"
mkdir -p "$WIN_DIST/assets"
cp "$ROOT/target/x86_64-pc-windows-msvc/release/wordbank.exe" "$WIN_DIST/wordbank.exe"
cp -R "$ROOT/assets/fonts" "$WIN_DIST/assets/fonts"

echo ""
echo "✅ 双端产物已全部就绪："
echo "   - macOS  : $ROOT/dist/Wordbank.app"
echo "   - Windows: $WIN_DIST/wordbank.exe"
