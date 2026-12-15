//! 字体加载与回退链配置：
//! - 英文/拉丁界面字体：Fragments Sans（来自 `@usefragments/font`，内置可变字体 100–900，默认字重 450）
//! - 中文界面字体：Noto Sans SC（随项目分发可变字体，覆盖全部汉字与中文标点）
//! - 等宽字体（音标/词根公式/快捷键/统计数字）：JetBrains Mono（含 Regular/Medium/SemiBold/Bold/Italic 多字重，中文回退至 Noto Sans SC）

use cpui::{FontKind, FontSet, FontSpec, FontStack, FontWeight, FontWeights};

use crate::storage::assets_dir;

/// 编译期嵌入官方 Fragments Sans 可变字体（SIL OFL 1.1），确保即使独立分发单文件也可完美渲染
pub static FRAGMENTS_SANS_TTF: &[u8] = include_bytes!("../assets/fonts/FragmentsSans.ttf");

/// 独立字体栈索引（供需要显式指定单套字体的场景使用）
#[allow(dead_code)]
pub const STACK_FRAGMENTS_SANS: FontKind = FontKind::Custom(0);
#[allow(dead_code)]
pub const STACK_NOTO_SANS_SC: FontKind = FontKind::Custom(1);
#[allow(dead_code)]
pub const STACK_JETBRAINS_MONO: FontKind = FontKind::Custom(2);

/// 构建应用的完整三字体配置集
pub fn build_font_set() -> FontSet {
    let mut fonts = FontSet::default();

    let font_dir = assets_dir().join("fonts");
    let local_fragments_ttf = font_dir.join("FragmentsSans.ttf");
    let local_noto_sc = font_dir.join("NotoSansSC-VF.ttf");
    let local_jetbrains = font_dir.join("JetBrainsMono-Regular.ttf");

    // 1. 界面主字体链：英文/拉丁优先 Fragments Sans（同目录含 FragmentsSans-Italic.ttf），汉字无缝回退 Noto Sans SC
    if local_fragments_ttf.is_file() {
        fonts.ui.push(FontSpec::Path(local_fragments_ttf.clone()));
    }
    fonts.ui.push(FontSpec::Bytes(FRAGMENTS_SANS_TTF));

    if local_noto_sc.is_file() {
        fonts.ui.push(FontSpec::Path(local_noto_sc.clone()));
    }
    fonts.ui.push(FontSpec::Name("Noto Sans SC".into()));
    fonts.ui.push(FontSpec::Name("Noto Sans CJK SC".into()));

    // 2. 等宽字体链：JetBrains Mono（同目录已内置 Regular/Medium/SemiBold/Bold/Italic 全部字重），中文回退 Noto Sans SC
    if local_jetbrains.is_file() {
        fonts.mono.push(FontSpec::Path(local_jetbrains.clone()));
    }
    fonts.mono.push(FontSpec::Name("JetBrains Mono".into()));
    fonts.mono.push(FontSpec::Name("JetBrains Mono NL".into()));
    if local_noto_sc.is_file() {
        fonts.mono.push(FontSpec::Path(local_noto_sc.clone()));
    }
    fonts.mono.push(FontSpec::Name("Noto Sans SC".into()));

    // 3. 注册三套独立展示字体栈（Custom(0), Custom(1), Custom(2)）
    let mut frag_only = Vec::new();
    if local_fragments_ttf.is_file() {
        frag_only.push(FontSpec::Path(local_fragments_ttf));
    }
    frag_only.push(FontSpec::Bytes(FRAGMENTS_SANS_TTF));
    let _ = fonts.add(FontStack::proportional(frag_only).weight(FontWeight(450)));

    let mut noto_only = Vec::new();
    if local_noto_sc.is_file() {
        noto_only.push(FontSpec::Path(local_noto_sc));
    }
    noto_only.push(FontSpec::Name("Noto Sans SC".into()));
    let _ = fonts.add(FontStack::proportional(noto_only).weight(FontWeight(450)));

    let mut jb_only = Vec::new();
    if local_jetbrains.is_file() {
        jb_only.push(FontSpec::Path(local_jetbrains));
    }
    jb_only.push(FontSpec::Name("JetBrains Mono".into()));
    let _ = fonts.add(FontStack::monospaced(jb_only).weight(FontWeight(400)));

    // 对齐 `@usefragments/font` 的 `--fui-font-weight-normal: 450`
    fonts.weights = FontWeights::uniform(FontWeight(400));
    fonts.weights.ui = FontWeight(450);
    fonts.weights.mono = FontWeight(400);

    // 锁定简体中文汉字字形规范
    fonts.cjk_language = Some("zh-CN".into());

    fonts
}
