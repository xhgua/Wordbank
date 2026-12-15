//! 本地项目目录存储模块：所有文件严格保存在当前项目目录下的 `./data/` 中，绝不写入 C 盘或系统目录。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Local;

use crate::models::{DeckLevel, SrsRecord, UserState, WordEntry};

/// 解析当前项目根目录（优先查找含 `Cargo.toml` 的当前目录或可执行文件上级目录，否则使用当前工作目录）
pub fn project_root_dir() -> PathBuf {
    if let Ok(cwd) = std::env::current_dir()
        && (cwd.join("Cargo.toml").exists() || cwd.join("data").exists())
    {
        return cwd;
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut ancestor = exe.parent();
        for _ in 0..4 {
            if let Some(dir) = ancestor {
                if dir.join("Cargo.toml").exists() {
                    return dir.to_path_buf();
                }
                ancestor = dir.parent();
            }
        }
        // macOS `.app` 包结构：Wordbank.app/Contents/MacOS/wordbank -> 数据存放在 .app 同级目录
        if let Some(macos_dir) = exe.parent()
            && macos_dir.file_name().is_some_and(|n| n == "MacOS")
            && let Some(contents_dir) = macos_dir.parent()
            && contents_dir.file_name().is_some_and(|n| n == "Contents")
            && let Some(app_bundle) = contents_dir.parent()
            && let Some(bundle_parent) = app_bundle.parent()
        {
            return bundle_parent.to_path_buf();
        }
        if let Some(exe_dir) = exe.parent() {
            return exe_dir.to_path_buf();
        }
    }
    PathBuf::from(".")
}

/// 返回静态资源目录（兼容 macOS `.app/Contents/Resources/assets` 与项目根目录 `./assets`）
pub fn assets_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(macos_dir) = exe.parent()
        && macos_dir.file_name().is_some_and(|n| n == "MacOS")
        && let Some(contents_dir) = macos_dir.parent()
    {
        let bundled = contents_dir.join("Resources").join("assets");
        if bundled.is_dir() {
            return bundled;
        }
    }
    project_root_dir().join("assets")
}

fn fallback_user_data_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("Wordbank")
                .join("data");
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local).join("Wordbank").join("data");
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            return PathBuf::from(xdg).join("wordbank").join("data");
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("wordbank")
                .join("data");
        }
    }
    project_root_dir().join("data")
}

fn ensure_writable_dir(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".wordbank_write_probe");
    if fs::write(&probe, b"").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

/// 返回本地 `./data` 数据目录并自动确保可写：
/// - 优先使用项目根目录或便携目录同级的 `./data/`；
/// - 若安装在系统只读目录（如 macOS `/Applications` 或 Windows `Program Files`），自动回退到用户应用数据目录。
pub fn data_dir() -> PathBuf {
    let root = project_root_dir();
    let is_system_apps = cfg!(target_os = "macos")
        && (root == Path::new("/Applications")
            || std::env::var("HOME")
                .ok()
                .is_some_and(|h| root == PathBuf::from(h).join("Applications")));

    if !is_system_apps {
        let local = root.join("data");
        if ensure_writable_dir(&local) {
            return local;
        }
    }

    let fallback = fallback_user_data_dir();
    let _ = fs::create_dir_all(&fallback);
    fallback
}

/// 返回项目内的 `./data/exports` 导出目录
pub fn exports_dir() -> PathBuf {
    let dir = data_dir().join("exports");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn user_state_path() -> PathBuf {
    data_dir().join("user_state.json")
}

pub fn custom_words_path() -> PathBuf {
    data_dir().join("custom_words.json")
}

/// 用于界面展示的相对友好路径
pub fn relative_display_path(path: &Path) -> String {
    let root = project_root_dir();
    if let Ok(rel) = path.strip_prefix(&root) {
        format!("./{}", rel.to_string_lossy().replace('\\', "/"))
    } else {
        path.to_string_lossy().to_string()
    }
}

pub fn load_user_state() -> UserState {
    let path = user_state_path();
    if let Ok(content) = fs::read_to_string(&path)
        && let Ok(mut state) = serde_json::from_str::<UserState>(&content)
    {
        // 旧版主题以 8px 作为默认圆角；首次升级到 Fragments UI 时迁移为 12px 表面圆角。
        if state.settings.theme_revision == 0 {
            if state.settings.radius == 8 {
                state.settings.radius = 12;
            }
            state.settings.theme_revision = 1;
            let _ = save_user_state(&state);
        }
        return state;
    }
    let default_state = UserState::default();
    let _ = save_user_state(&default_state);
    default_state
}

pub fn save_user_state(state: &UserState) -> Result<(), String> {
    let path = user_state_path();
    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())
}

pub fn load_custom_words() -> Vec<WordEntry> {
    let path = custom_words_path();
    if let Ok(content) = fs::read_to_string(&path)
        && let Ok(words) = serde_json::from_str::<Vec<WordEntry>>(&content)
    {
        return words;
    }
    Vec::new()
}

pub fn save_custom_words(words: &[WordEntry]) -> Result<(), String> {
    let path = custom_words_path();
    let json = serde_json::to_string_pretty(words).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())
}

/// 解析批量导入文本（每行支持 `单词 | 音标 | 中文释义 | 英文例句 | 例句翻译`，也兼容 `单词 | 中文释义` 或 Tab 分隔）
pub fn parse_batch_import(raw: &str) -> Vec<WordEntry> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        let parts: Vec<&str> = if trimmed.contains('|') {
            trimmed.split('|').map(str::trim).collect()
        } else if trimmed.contains('\t') {
            trimmed.split('\t').map(str::trim).collect()
        } else if let Some((w, rest)) = trimmed.split_once(" - ") {
            vec![w.trim(), rest.trim()]
        } else if trimmed.contains(',') {
            trimmed.splitn(5, ',').map(str::trim).collect()
        } else {
            continue;
        };

        if parts.len() < 2 {
            continue;
        }
        let word = parts[0].trim();
        if word.is_empty() {
            continue;
        }
        let id = word.to_lowercase();
        let (phonetic, meaning_zh, example_en, example_zh) = match parts.len() {
            2 => (
                "/自定义/".to_string(),
                parts[1].to_string(),
                String::new(),
                String::new(),
            ),
            3 => (
                if parts[1].starts_with('/') || parts[1].starts_with('[') {
                    parts[1].to_string()
                } else {
                    "/自定义/".to_string()
                },
                if parts[1].starts_with('/') || parts[1].starts_with('[') {
                    parts[2].to_string()
                } else {
                    format!("{}；{}", parts[1], parts[2])
                },
                String::new(),
                String::new(),
            ),
            4 => (
                parts[1].to_string(),
                parts[2].to_string(),
                parts[3].to_string(),
                String::new(),
            ),
            _ => (
                parts[1].to_string(),
                parts[2].to_string(),
                parts[3].to_string(),
                parts[4].to_string(),
            ),
        };

        out.push(WordEntry {
            id,
            word: word.to_string(),
            phonetic,
            meaning_zh,
            meaning_en: "Custom vocabulary entry added by learner.".to_string(),
            morphology: "自定义录入词条（可在卡片背面补充个人助记笔记）".to_string(),
            collocations: String::new(),
            example_en: if example_en.is_empty() {
                format!("Try making your own sentence with \"{word}\".")
            } else {
                example_en
            },
            example_zh: if example_zh.is_empty() {
                "可结合真题阅读语境补充例句译文。".to_string()
            } else {
                example_zh
            },
            confusables: String::new(),
            deck: DeckLevel::Custom,
            topic: "个人扩展".to_string(),
        });
    }
    out
}

/// 导出词表为 CSV 到 `./data/exports/`
pub fn export_words_csv(
    stem: &str,
    words: &[&WordEntry],
    records: &BTreeMap<String, SrsRecord>,
) -> Result<PathBuf, String> {
    let ts = Local::now().format("%Y%m%d_%H%M%S");
    let path = exports_dir().join(format!("{stem}_{ts}.csv"));
    let mut csv = String::from(
        "\u{FEFF}单词,音标,词书,中文释义,词根助记,高频搭配,英文例句,掌握状态,复习次数,错误次数,收藏,个人笔记\n",
    );

    let esc = |s: &str| format!("\"{}\"", s.replace('"', "\"\"").replace('\n', " "));

    for w in words {
        let rec = records.get(&w.id).cloned().unwrap_or_default();
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{}\n",
            esc(&w.word),
            esc(&w.phonetic),
            esc(w.deck.short_label()),
            esc(&w.meaning_zh),
            esc(&w.morphology),
            esc(&w.collocations),
            esc(&w.example_en),
            esc(rec.stage().label()),
            rec.total_reviews,
            rec.lapses,
            if rec.starred { "是" } else { "否" },
            esc(&rec.user_note),
        ));
    }

    fs::write(&path, csv).map_err(|e| e.to_string())?;
    Ok(path)
}

/// 在 `./data/exports/` 下生成学习进度快照备份
pub fn export_backup_snapshot(
    state: &UserState,
    custom_words: &[WordEntry],
) -> Result<PathBuf, String> {
    #[derive(serde::Serialize)]
    struct Snapshot<'a> {
        exported_at: String,
        user_state: &'a UserState,
        custom_words: &'a [WordEntry],
    }

    let ts = Local::now().format("%Y%m%d_%H%M%S");
    let path = exports_dir().join(format!("lexipulse_backup_{ts}.json"));
    let snap = Snapshot {
        exported_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        user_state: state,
        custom_words,
    };
    let json = serde_json::to_string_pretty(&snap).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())?;
    Ok(path)
}
