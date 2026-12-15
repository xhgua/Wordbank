# Wordbank · macOS 开发移交与双端构建指南

本移交包已完成 **macOS + Windows 双端原生适配**，包含全部源码、内置三字体（`Fragments Sans` / `Noto Sans SC` / `JetBrains Mono`）、当前学习进度 `./data/`，以及一键双端打包脚本与 GitHub Actions 配置。

---

## 1. 在 Mac 上初始化环境（仅首次）

```bash
# 1. 安装 Rust 工具链（若尚未安装）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. 若要在 Mac 上直接交叉编译 Windows .exe，安装 cargo-xwin 与 llvm（提供 llvm-rc 嵌入图标）
brew install cargo-xwin llvm
rustup target add x86_64-pc-windows-msvc
```

---

## 2. 日常开发与本地运行

解压移交包并进入目录：

```bash
# 运行自动化测试
cargo test

# 启动 macOS 原生窗口（已适配原生红黄绿三色一体标题栏与 macOS `say` 离线朗读）
cargo run --release
```

---

## 3. 一键产出双端可执行文件

```bash
chmod +x scripts/*.sh

# 仅打包 macOS 原生 Wordbank.app（含自动生成的 AppIcon.icns 与内置字体）
./scripts/build-macos-app.sh

# 一键同时产出 macOS (dist/Wordbank.app) + Windows (dist/Wordbank-Windows-x64/wordbank.exe)
./scripts/build-all-on-mac.sh
```

> **提示**：
> - `Wordbank.app` 运行时会自动从包内 `Contents/Resources/assets/` 读取字体，并把学习数据保存在 `Wordbank.app` 同级目录的 `./data/` 中，更新应用包不会丢失进度。
> - 若不希望在本地配 `cargo-xwin`，直接将仓库推到 GitHub 并在 Actions 中手动触发 `.github/workflows/release.yml`（或推送 `v*` 标签），即可云端原生编译并下载双端压缩包。
