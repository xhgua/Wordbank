# Wordbank · 大学英语四六级背词与智学系统

Wordbank 是一套用 Rust 与 CPUI 0.3.0 纯 CPU 矢量渲染框架开发的原生桌面英语学习软件。它以 SM-2 间隔重复背单词为核心，同时提供词库检索、拼写默写、真题语境、词根辨析、双语精读与写作练笔。全部配置和学习数据只保存在项目目录下的 `./data/` 中，不写入 C 盘或系统目录。

界面按照 [Fragments UI](https://www.usefragments.com/) 的静态平面设计语言重做：暖感纸墨基底、1px 发丝线、零投影、精确的 12 / 8 / 5 / 3 px 圆角梯度，以及语义化的 Accent / Success / Warning / Danger / Info 色阶。

![学习总览（明亮主题）](docs/screenshots/dashboard-light.png)

![智能背词（翻面状态）](docs/screenshots/flashcards-light.png)

## 界面与字体

| 用途 | 字体 | 说明 |
| :--- | :--- | :--- |
| 英文、拉丁字母与数字 | **Fragments Sans** | 来自 `@usefragments/font` 的官方可变字体（100–900，含 Italic，默认字重 450） |
| 简体中文与中文标点 | **Noto Sans SC** | 随项目分发的思源黑体可变字体（`NotoSansSC-VF.ttf`），无缝覆盖全部汉字 |
| 音标、词根公式、快捷键与统计数字 | **JetBrains Mono** | 内置 Regular / Medium / SemiBold / Bold / Italic 全字重等宽字体，中文自动回退到 Noto Sans SC |

字体文件位于 `assets/fonts/`，授权说明见 [FONT-LICENSES.md](assets/fonts/FONT-LICENSES.md)。界面通过 CPUI 的 `FontSet` 按“先 Fragments Sans、再 Noto Sans SC”的顺序组织字体回退链，因此同一个标签里中英文混排也不会出现字体跳变。

## 核心功能

1. **学习总览**：今日新学与待复习指标、连续打卡天数、词库掌握率、近 12 周学习热力图、近 14 天活跃柱状图与每日精选核心词。
2. **智能记忆背词**：SM-2 增强型间隔重复，底部常驻固定 `[1] 忘记 / [2] 模糊 / [3] 认识 / [4] 熟练` 四档自评栏并预览下次复习间隔（无需滚动）；提供英译中、中译英、真题语境猜词三种卡片模式；支持 `Space / Enter` 翻面、`1–4` 评分、`S` 收藏、`C` 复制。
3. **多维强化特训**：词义四选一（支持英选汉 / 汉选英，答题前严格隐藏音标与释义防剧透）、四六级拼写默写（支持拼错后原词重拼巩固）、真题语境完形选词；答错词条自动回到 SM-2 重点复习队列。
4. **词库与生词本**：内置 CET-4、CET-6 与学术高频词库，支持按词书、掌握阶段与关键词检索排序；支持新增单个词条、批量粘贴导入，以及导出 Markdown / CSV 到 `./data/exports/`。
5. **词根与易混辨析**：八大拉丁 / 希腊高频词根家族成串记忆，十组四六级必考易混词配秒记口诀与例句。
6. **真题精读与写作**：点词即查的双语短文精读、同源阅读理解随堂测，以及高分写作词汇升级与实时词数、高阶词命中检测。
7. **设置与本地数据**：每日新学目标与复习上限实时数值调节、可折叠 Fragments `AppShell` 侧边导航轨（`Ctrl+B`）、顶栏一键明暗切换与六款 Fragments 品牌强调色、三字体独立样张预览，以及 `./data/` 本地备份快照与学习进度重置。

## 编译与运行

在项目根目录执行：

```powershell
# 运行自动化测试（SM-2 算法、词库完整性、CPUI 全页面离屏渲染）
cargo test

# 启动桌面应用（release 模式获得最佳帧率与体积）
cargo run --release
```

界面快照回归（会输出全部页面的明暗两套 PNG 到 `target/snapshots/`）：

```powershell
cargo test dump_ui_snapshots -- --ignored --nocapture
```

## 项目结构

```text
D:\Gemini\Workbank\
├── Cargo.toml
├── README.md
├── assets/
│   ├── icon.png                  # 应用图标（双几何切片品牌图形）
│   └── fonts/                    # Fragments Sans / Noto Sans SC / JetBrains Mono 与授权说明
├── docs/
│   └── screenshots/              # 明亮 / 暗夜主题界面快照
├── data/                         # 运行后自动创建，所有用户数据仅保存在此目录
│   ├── user_state.json           # SM-2 记忆记录、打卡历史、设置与写作草稿
│   ├── custom_words.json         # 用户新增与批量导入的扩展词库
│   └── exports/                  # Markdown / CSV 词单与 JSON 备份快照
└── src/
    ├── main.rs                   # 程序入口、窗口配置与离屏渲染测试
    ├── app.rs                    # 应用状态、Fragments 侧栏 / 页眉布局与页面调度
    ├── fonts.rs                  # 三字体回退链配置
    ├── fui.rs                    # Fragments UI 设计令牌与复合组件
    ├── models.rs                 # 词条、SM-2 记录、设置与教学素材数据结构
    ├── lexicon.rs                # 内置词库、词根库、易混词库、精读短文与写作库
    ├── srs.rs                    # SM-2 算法、学习队列与统计引擎
    ├── storage.rs                # 严格限定于 ./data/ 的本地持久化与导入导出
    └── views/                    # 七个功能视图
        ├── dashboard.rs
        ├── flashcard.rs
        ├── practice.rs
        ├── lexicon_view.rs
        ├── morphology.rs
        ├── reading_writing.rs
        └── settings.rs
```

## 设计约束

- **纯 CPU 渲染**：不依赖 GPU，CPUI 直接光栅化文本、圆角、细线与 Canvas 图表。
- **零投影平面**：Card、Sidebar、Header、Aside 同处一个基底平面，只用 1px 实色细线界定层次。
- **圆角梯度**：Surface 12px、Row 8px、Control 5px、Indicator 3px；修改设置中的表面圆角时按比例联动。
- **本地优先**：所有学习记录、笔记、词条与导出文件都通过 `storage.rs` 落在 `./data/` 内，便于直接备份或迁移整个项目目录。
