//! Wordbank —— 基于 Rust + CPUI 纯 CPU 矢量渲染开发的大学英语学习与智能背单词软件。
//! 所有用户数据严格存储于当前项目目录下的 `./data/` 中，绝不向 C 盘或系统目录写入文件。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod fonts;
mod fui;
mod lexicon;
mod lexicon_academic_ext;
mod lexicon_cet4_ext;
mod lexicon_cet6_ext;
mod lexicon_new_eng_u1;
mod lexicon_new_eng_u2;
mod lexicon_new_eng_u3;
mod lexicon_new_eng_u4;
mod lexicon_new_eng_u5;
mod lexicon_new_eng_u6;
mod lexicon_new_eng_u7;
mod lexicon_new_eng_u8;
mod models;
mod srs;
mod storage;
mod tts;
mod views;

use cpui::Options;

use crate::app::WordbankApp;

fn main() -> Result<(), cpui::Error> {
    // 确保本地项目目录下的 `./data/` 初始化就绪
    let _ = storage::data_dir();

    let app = WordbankApp::new();
    let (light, dark) = app.build_themes();
    let appearance = app.initial_appearance();

    let base = Options::new("Wordbank · 大学英语四六级背词与智学系统")
        .size(1180, 780)
        .min_size(1000, 640)
        .centered()
        .appearance(appearance)
        .themes(light, dark)
        .fonts(fonts::build_font_set())
        .icon(cpui::Bitmap::from_png(include_bytes!("../assets/icon.png")).expect("解析应用图标"));

    #[cfg(target_os = "macos")]
    let options = base.integrated_title_bar(true);
    #[cfg(not(target_os = "macos"))]
    let options = base.decorations(false);

    cpui::run(options, app)
}

#[cfg(test)]
mod tests {
    use cpui::{Context, Offscreen, Theme};

    use super::*;
    use crate::app::NavPage;
    use crate::models::StudyRating;

    fn write_snapshot(target: &Offscreen, path: &std::path::Path) {
        let snap = target.snapshot();
        let mut rgba = Vec::with_capacity(snap.pixels.len() * 4);
        for px in &snap.pixels {
            rgba.push((px >> 16) as u8);
            rgba.push((px >> 8) as u8);
            rgba.push(*px as u8);
            rgba.push((px >> 24) as u8);
        }
        let png = cpui_render::png::encode(snap.width, snap.height, &rgba);
        std::fs::write(path, png).expect("写入快照");
    }

    /// 测试结束后把 `data/user_state.json` 恢复原样，避免测试污染真实学习进度。
    struct StateRestore {
        path: std::path::PathBuf,
        original: Option<Vec<u8>>,
    }

    impl StateRestore {
        fn new() -> Self {
            let path = storage::user_state_path();
            let original = std::fs::read(&path).ok();
            Self { path, original }
        }
    }

    impl Drop for StateRestore {
        fn drop(&mut self) {
            if let Some(bytes) = &self.original {
                let _ = std::fs::write(&self.path, bytes);
            }
        }
    }

    #[test]
    fn test_lexicon_integrity_and_blanking() {
        let words = lexicon::builtin_words();
        assert!(words.len() >= 1110, "内置词库（含新工科大学英语 Unit1-Unit8）应足够充实（当前 {} 词）", words.len());
        for (deck, expected) in [
            (crate::models::DeckLevel::NewEngUnit1, 92usize),
            (crate::models::DeckLevel::NewEngUnit2, 113),
            (crate::models::DeckLevel::NewEngUnit3, 105),
            (crate::models::DeckLevel::NewEngUnit4, 90),
            (crate::models::DeckLevel::NewEngUnit5, 89),
            (crate::models::DeckLevel::NewEngUnit6, 91),
            (crate::models::DeckLevel::NewEngUnit7, 90),
            (crate::models::DeckLevel::NewEngUnit8, 75),
        ] {
            let cnt = words.iter().filter(|w| w.deck == deck).count();
            assert_eq!(cnt, expected, "{:?} 词数不匹配", deck);
        }
        let mut seen_ids = std::collections::HashSet::new();
        for w in &words {
            assert!(
                seen_ids.insert(w.id.clone()),
                "内置词库存在重复词条 id：`{}`",
                w.id
            );
            assert!(!w.word.is_empty());
            assert!(!w.phonetic.is_empty());
            assert!(!w.meaning_zh.is_empty());
            assert!(!w.morphology.is_empty());
            assert!(!w.collocations.is_empty());
            assert!(
                !w.meaning_zh.contains("(/"),
                "词条 `{}` 的中文释义不应内嵌音标：{}",
                w.word,
                w.meaning_zh
            );
            assert!(!w.example_en.is_empty());
            assert!(
                w.blanked_example().contains("______"),
                "词条 `{}` 的例句 `{}` 应能成功挖空目标词",
                w.word,
                w.example_en
            );
        }
    }

    #[test]
    fn test_local_data_dir_stays_inside_project() {
        let root = storage::project_root_dir();
        let data = storage::data_dir();
        assert!(
            data.starts_with(&root),
            "数据目录 {:?} 必须严格位于项目目录 {:?} 内部",
            data,
            root
        );
    }

    #[test]
    fn test_font_assets_are_bundled() {
        let fonts = fonts::build_font_set();
        assert!(
            fonts.ui.len() >= 3,
            "界面字体链应包含 Fragments Sans 与 Noto Sans SC"
        );
        assert!(fonts.mono.len() >= 2, "等宽字体链应包含 JetBrains Mono");
        assert_eq!(
            fonts.stacks.len(),
            3,
            "应注册 Fragments Sans / Noto Sans SC / JetBrains Mono 三套独立展示字体栈"
        );

        let font_dir = storage::project_root_dir().join("assets").join("fonts");
        for required_file in [
            "FragmentsSans.ttf",
            "FragmentsSans-Italic.ttf",
            "NotoSansSC-VF.ttf",
            "JetBrainsMono-Regular.ttf",
            "JetBrainsMono-Medium.ttf",
            "JetBrainsMono-SemiBold.ttf",
            "JetBrainsMono-Bold.ttf",
        ] {
            let p = font_dir.join(required_file);
            assert!(p.is_file(), "本地内置字体文件缺失：{}", p.display());
        }

        for spec in fonts.ui.iter().chain(fonts.mono.iter()) {
            if let cpui::FontSpec::Path(path) = spec {
                assert!(path.is_file(), "字体文件应存在：{}", path.display());
                spec.check().expect("本地 TTF/OTF 字体校验应通过");
            }
        }
    }

    #[test]
    fn test_fragments_ui_theme_defaults() {
        let app = WordbankApp::new();
        let (light, dark) = app.build_themes();
        assert_eq!(light.background, cpui::Color::hex(0xfffefd));
        assert_eq!(light.radius_lg, 12.0);
        assert_eq!(dark.background, cpui::Color::hex(0x181716));
        assert_eq!(dark.surface, cpui::Color::hex(0x211f1d));
        assert_eq!(dark.radius_lg, 12.0);
    }

    #[test]
    fn test_batch_import_parser() {
        let raw = "resilience | /rɪˈzɪliəns/ | n. 韧性；恢复力 | She showed resilience. | 她展现了韧性。\n\
                   meticulous | adj. 一丝不苟的\n\
                   eloquent, adj. 雄辩的";
        let parsed = storage::parse_batch_import(raw);
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].word, "resilience");
        assert_eq!(parsed[0].deck, crate::models::DeckLevel::Custom);
        assert_eq!(parsed[1].meaning_zh, "adj. 一丝不苟的");
        assert_eq!(parsed[2].word, "eloquent");
    }

    #[test]
    fn test_offscreen_cpui_render_all_pages() {
        let _restore = StateRestore::new();
        let fonts = fonts::build_font_set();
        let mut target =
            Offscreen::with_fonts(1180.0, 780.0, 1.0, &fonts).expect("创建 CPUI 离屏渲染器");
        let mut ctx = Context::new(Theme::light());
        let mut app = WordbankApp::new();

        // 逐页驱动 CPUI 完整布局与纯 CPU 像素光栅化，验证无任何崩溃或 ID 冲突
        for page in [
            NavPage::Flashcards,
            NavPage::Practice,
            NavPage::Lexicon,
            NavPage::Dashboard,
            NavPage::Settings,
        ] {
            app.page = page;
            ctx.frame(&mut target, &mut app);
            let snap = target.snapshot();
            assert_eq!((snap.width, snap.height), (1180, 780));
        }

        // 测试背词翻面渲染、评分、撤销（Undo）与一键斩词流转
        app.page = NavPage::Flashcards;
        let first_before = app.flashcard_queue.first().copied();
        app.reveal_flashcard();
        ctx.frame(&mut target, &mut app);
        app.rate_current_flashcard(StudyRating::Good);
        ctx.frame(&mut target, &mut app);
        assert!(app.undo_last_flashcard(), "撤销上一词应成功");
        assert_eq!(app.flashcard_queue.first().copied(), first_before);
        ctx.frame(&mut target, &mut app);
        app.mark_current_flashcard_mastered();
        ctx.frame(&mut target, &mut app);

        // 测试快速复习两个子标签页及回合结算渲染
        app.page = NavPage::Practice;
        for tab in 0..2 {
            app.practice_tab = tab;
            ctx.frame(&mut target, &mut app);
        }
        app.practice_round_finished = true;
        ctx.frame(&mut target, &mut app);
        app.restart_practice_round();

        // 测试侧边栏折叠为紧凑图标轨渲染及跨页立即背诵跳转
        app.state.settings.sidebar_collapsed = true;
        app.jump_to_flashcard_word("prospect");
        assert_eq!(app.page, NavPage::Flashcards);
        ctx.frame(&mut target, &mut app);

        // 测试拼写默写重试流转
        app.page = NavPage::Practice;
        app.practice_tab = 1;
        app.ensure_practice_question();
        app.spelling_input = "wrong_spelling".to_string();
        app.check_spelling();
        assert_eq!(app.spelling_result, Some(false));
        ctx.frame(&mut target, &mut app);
        app.retry_current_spelling();
        assert!(app.spelling_result.is_none() && app.spelling_input.is_empty());
        ctx.frame(&mut target, &mut app);
    }

    #[test]
    fn test_macos_traffic_lights_layout_and_dynamic_avoidance() {
        // 无交通灯（Windows / Linux / macOS 全屏）保持标准 56px 折叠轨与 14px 左边距
        assert_eq!(app::collapsed_rail_width(0.0), 56.0);
        assert_eq!(app::top_bar_left_padding(0.0, 196.0), 14.0);
        assert_eq!(app::top_bar_left_padding(0.0, 56.0), 14.0);

        // macOS 一体标题栏下折叠侧栏完整容纳交通灯（避免纵向分界线切过绿灯）
        let mac_collapsed_w = app::collapsed_rail_width(78.0);
        assert!(mac_collapsed_w >= 78.0, "mac_collapsed_w={mac_collapsed_w}");

        // macOS 展开侧边栏（196px）：交通灯完全位于侧栏内，右侧顶栏保持 14px
        assert_eq!(app::top_bar_left_padding(78.0, 196.0), 14.0);

        // 若侧栏宽度小于交通灯右缘（如 56px），右侧顶栏动态避让至 29px（57 + 29 = 86px >= 78 + 8px）
        let collapsed_pl = app::top_bar_left_padding(78.0, 56.0);
        assert!((collapsed_pl - 29.0).abs() < 0.01, "collapsed_pl={collapsed_pl}");
        assert!(56.0 + 1.0 + collapsed_pl >= 78.0 + 8.0);

        // 模拟 macOS 一体标题栏离屏渲染（展开 & 折叠双态）
        let _restore = StateRestore::new();
        let fonts = fonts::build_font_set();
        let mut target =
            Offscreen::with_fonts(1180.0, 780.0, 1.0, &fonts).expect("创建 macOS 离屏渲染器");
        let mut ctx = Context::new(Theme::light());
        ctx.set_title_bar_insets(cpui::TitleBarInsets::new(78.0, 0.0, 28.0));
        let mut app = WordbankApp::new();
        app.state.settings.sidebar_collapsed = false;
        ctx.frame(&mut target, &mut app);
        app.state.settings.sidebar_collapsed = true;
        ctx.frame(&mut target, &mut app);
        let snap = target.snapshot();
        assert_eq!((snap.width, snap.height), (1180, 780));
    }

    /// 生成全部页面的离屏快照，供设计走查与回归比对使用：
    /// `cargo test dump_ui_snapshots -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn dump_ui_snapshots() {
        use std::fs;
        use std::path::PathBuf;

        let _restore = StateRestore::new();
        let out_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("snapshots");
        let docs_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("docs")
            .join("screenshots");
        fs::create_dir_all(&out_dir).expect("创建快照目录");
        fs::create_dir_all(&docs_dir).expect("创建文档截图目录");

        let fonts = fonts::build_font_set();
        let pages = [
            (NavPage::Dashboard, "dashboard"),
            (NavPage::Flashcards, "flashcards"),
            (NavPage::Practice, "practice"),
            (NavPage::Lexicon, "lexicon"),
            (NavPage::Settings, "settings"),
        ];

        for dark in [false, true] {
            let theme = if dark {
                cpui::Theme::dark()
            } else {
                cpui::Theme::light()
            };
            let mut target =
                Offscreen::with_fonts(1180.0, 780.0, 1.0, &fonts).expect("创建离屏渲染器");
            let mut ctx = Context::new(theme);
            let mut app = WordbankApp::new();
            let (light, dark_theme) = app.build_themes();
            ctx.set_themes(light, dark_theme);
            if dark {
                ctx.set_appearance(cpui::Appearance::Dark);
            }

            for (page, name) in pages {
                app.page = page;
                ctx.frame(&mut target, &mut app);
                let suffix = if dark { "dark" } else { "light" };
                let path = out_dir.join(format!("{name}_{suffix}.png"));
                write_snapshot(&target, &path);
                println!("snapshot: {}", path.display());
            }

            if !dark {
                // 额外状态：背词翻面、拼写默写
                app.page = NavPage::Flashcards;
                app.flashcard_revealed = true;
                ctx.frame(&mut target, &mut app);
                write_snapshot(&target, &out_dir.join("flashcards_revealed_light.png"));

                app.page = NavPage::Practice;
                app.practice_tab = 1;
                ctx.frame(&mut target, &mut app);
                write_snapshot(&target, &out_dir.join("practice_spelling_light.png"));

                // 同步更新 docs/screenshots/ 下的核心展示截图
                let _ = fs::copy(
                    out_dir.join("dashboard_light.png"),
                    docs_dir.join("dashboard-light.png"),
                );
                let _ = fs::copy(
                    out_dir.join("flashcards_revealed_light.png"),
                    docs_dir.join("flashcards-light.png"),
                );
                let _ = fs::copy(
                    out_dir.join("practice_light.png"),
                    docs_dir.join("practice-light.png"),
                );
                let _ = fs::copy(
                    out_dir.join("lexicon_light.png"),
                    docs_dir.join("lexicon-light.png"),
                );
                let _ = fs::copy(
                    out_dir.join("settings_light.png"),
                    docs_dir.join("settings-light.png"),
                );
            } else {
                let _ = fs::copy(
                    out_dir.join("dashboard_dark.png"),
                    docs_dir.join("dashboard-dark.png"),
                );
            }
        }

        // 高画布快照：检查背词翻面后的完整评分区与仪表盘下方内容
        let fonts = fonts::build_font_set();
        let mut tall =
            Offscreen::with_fonts(1180.0, 1320.0, 1.0, &fonts).expect("创建高画布渲染器");
        let mut ctx = Context::new(cpui::Theme::light());
        let mut app = WordbankApp::new();
        let (light, dark_theme) = app.build_themes();
        ctx.set_themes(light, dark_theme);
        app.page = NavPage::Flashcards;
        app.flashcard_revealed = true;
        ctx.frame(&mut tall, &mut app);
        write_snapshot(&tall, &out_dir.join("flashcards_revealed_tall_light.png"));
        app.page = NavPage::Dashboard;
        ctx.frame(&mut tall, &mut app);
        write_snapshot(&tall, &out_dir.join("dashboard_tall_light.png"));
        app.page = NavPage::Settings;
        ctx.frame(&mut tall, &mut app);
        write_snapshot(&tall, &out_dir.join("settings_tall_light.png"));

        // 最小窗口尺寸下的布局检查
        let mut small =
            Offscreen::with_fonts(1000.0, 640.0, 1.0, &fonts).expect("创建最小窗口渲染器");
        let mut small_ctx = Context::new(cpui::Theme::light());
        let mut small_app = WordbankApp::new();
        let (light, dark_theme) = small_app.build_themes();
        small_ctx.set_themes(light, dark_theme);
        for (page, name) in [
            (NavPage::Dashboard, "dashboard_min_light.png"),
            (NavPage::Flashcards, "flashcards_min_light.png"),
            (NavPage::Settings, "settings_min_light.png"),
        ] {
            small_app.page = page;
            small_ctx.frame(&mut small, &mut small_app);
            write_snapshot(&small, &out_dir.join(name));
        }
    }
}
