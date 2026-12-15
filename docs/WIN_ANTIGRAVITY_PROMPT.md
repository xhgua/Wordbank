# Windows 端 Antigravity 双端协作同步提示词

直接复制下方提示词发给 Windows 端的 Antigravity 即可：

---

```text
我们现在启用 Wordbank 的 macOS + Windows 双端 Git 协作开发工作流，远程仓库地址为：
https://github.com/xhgua/Wordbank.git（默认分支 main）。

请按以下步骤在当前 Windows 工作区完成接轨与同步：

1. **检查并绑定 Git 远程仓库**
   - 检查当前项目目录是否已初始化 Git 仓库；
   - **重要**：先确保本地 `./data/` 目录（用户学习进度、生词与导出备份）完整保留，切勿删除或覆盖；
   - 如果尚未绑定远端，执行：
     - 若当前目录还不是 git 仓库：`git init -b main && git remote add origin https://github.com/xhgua/Wordbank.git`
     - `git fetch origin`
     - 若本地与远端均有文件，先核对差异（避免覆盖你在 Windows 端未同步的新改动），再对齐到 `origin/main`（例如 `git reset --mixed origin/main` 查看差异，或将本地新增改动保留后 `git pull --rebase`）。
   - 如果本身就是全新目录，直接 `git clone https://github.com/xhgua/Wordbank.git`。

2. **验证环境与测试**
   - 运行 `cargo test`，确认 Windows 端所有自动化测试全部通过。
   - 检查 `scripts/sync.ps1` 是否可执行（如遇 PowerShell 执行策略限制，使用 `powershell -ExecutionPolicy Bypass -File .\scripts\sync.ps1`）。

3. **后续双端开发强制工作流（请记住并遵守）**
   - **每次开始新任务前**：先运行 `.\scripts\sync.ps1 pull` 拉取 macOS 端最新代码（内置 `--rebase --autostash`）。
   - **每次完成开发/修复后**：运行 `.\scripts\sync.ps1 push "<清晰的提交说明>"`，脚本会自动：
     1. 运行 `cargo test` 验证通过；
     2. 提交本地改动；
     3. `git pull --rebase` 合并远端新提交；
     4. 推送到 `origin/main`。
   - **查看双端同步状态**：运行 `.\scripts\sync.ps1 status`。
   - **跨平台约束**：
     - 不要把 `./data/`、`/target`、`/dist` 提交到 Git（已在 `.gitignore` 中忽略）。
     - 保持 `.gitattributes` 规定的换行符规范（`.rs` / `.sh` / `.md` / `.toml` 等统一 LF，`.ps1` 为 CRLF），不要修改换行符引入无意义 diff。
     - 涉及平台特性（标题栏、窗口控制、TTS 朗读、`build.rs` 图标嵌入等）时，务必使用 `#[cfg(target_os = "windows")]` / `#[cfg(target_os = "macos")]` 条件编译，避免破坏 macOS 端构建。

现在请先执行第 1 步和第 2 步，完成后向我汇报当前 Git 状态、远端同步情况以及 `cargo test` 结果。
```
