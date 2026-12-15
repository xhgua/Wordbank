//! Fragments UI (`usefragments.com` / `@usefragments/ui` v4.5) 设计令牌系统与原生 CPUI 复合组件集。
//!
//! 严格遵循 Fragments UI 视觉规范：
//! - 暖感纸墨基底（Light: `#fffefd` 象牙暖白 + `#f0eeeb` 暖石次级面 + `#1b1916` 炭墨文字；Dark: `#1a1918` 暖曜石黑 + `#222120` 次级面 + `#2b2926` 轨道面 + `#eee9e0` 羊皮纸白）
//! - 零阴影静态平面原则（`UIR-D145`）：页面内的 Card、Sidebar、Header、Aside 均处于同一基底平面，仅依靠 `1px` 实色细线（`--fui-border`）与 `12px` 圆角界定层次，绝不堆砌廉价投影
//! - 精确圆角梯度：Surface `12px` / Row `8px` / Control `5px` / Indicator Badge `3px`
//! - 高对比语义色阶（Accent / Success / Warning / Danger / Info 均具备专属柔和底色 Tint 与 AAA 级可读文字色）

use std::fmt::Display;
use std::hash::Hash;

use cpui::{Color, CursorIcon, FontWeight, IconName, Motion, Rect, Response, Sizing, Style, Theme, Ui};

/// 丝滑快响应微交互曲线（悬停、按钮、选项与窗口控制）
pub fn motion_snappy() -> Motion {
    Motion::new(0.15).cubic_bezier(0.22, 1.0, 0.36, 1.0)
}

/// 丝滑舒缓布局与数据过渡曲线（侧栏展开、进度条、标签下划线、词卡与图表）
pub fn motion_smooth() -> Motion {
    Motion::new(0.24).cubic_bezier(0.22, 1.0, 0.36, 1.0)
}

/// Fragments UI 品牌预设种子（对应 `@usefragments/ui` 主题种子与默认 Cobalt Indigo）
pub const FUI_BRAND_PRESETS: [(u32, u32, &str, &str); 6] = [
    // (Light accent, Dark accent_text, 名称, 色值说明)
    (
        0x3d5ae8,
        0x7aa4ff,
        "Fragments Indigo",
        "#3D5AE8 · 官方默认钴蓝",
    ),
    (0x1b1916, 0xeee9e0, "Mono Ink", "#1B1916 · 极简纯墨黑"),
    (0x0d9488, 0x42cc9c, "Emerald Sage", "#0D9488 · 翡翠青松"),
    (0x6d4aff, 0xa78bfa, "Iris Violet", "#6D4AFF · 鸢尾紫"),
    (0xd9480f, 0xff8c5a, "Terracotta", "#D9480F · 陶土暖橙"),
    (0x475569, 0x94a3b8, "Classic Slate", "#475569 · 岩板蓝灰"),
];

/// Fragments UI 语义色调（严格对应 `Badge.module.scss` 与 `tokens.css`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FuiTone {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

/// 当前帧解析后的 Fragments UI 完整令牌表（自动适配明/暗模式）
#[derive(Debug, Clone, Copy)]
pub struct FuiTokens {
    pub is_dark: bool,
    pub bg_primary: Color,
    pub bg_sidebar: Color,
    /// 主内容卡片底色（暗夜模式下略亮于画布，遵循前景色更亮的光学层级）
    pub bg_card: Color,
    /// 卡片内嵌子块底色
    pub bg_card_inner: Color,
    pub bg_secondary: Color,
    /// 图表空槽、进度条轨道与热力图底格色（确保明暗模式下均有清晰几何轮廓）
    pub bg_track: Color,
    pub bg_hover: Color,
    pub bg_active: Color,

    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_tertiary: Color,

    pub border: Color,
    pub border_strong: Color,

    pub accent: Color,
    pub accent_text: Color,
    pub accent_tint: Color,

    pub success: Color,
    pub success_text: Color,
    pub success_tint: Color,

    pub warning: Color,
    pub warning_text: Color,
    pub warning_tint: Color,

    pub danger: Color,
    pub danger_text: Color,
    pub danger_tint: Color,

    pub radius_surface: f32,
    pub radius_row: f32,
    pub radius_control: f32,
    pub radius_indicator: f32,
}

impl FuiTokens {
    /// 从当前 CPUI 主题判别明暗并返回精确的 Fragments UI `tokens.css` 色板
    pub fn of(ui: &Ui<'_>) -> Self {
        let th = ui.theme();
        let dark = th.is_dark();
        let accent = th.accent;

        if !dark {
            Self {
                is_dark: false,
                bg_primary: Color::hex(0xfffefd),
                bg_sidebar: Color::hex(0xf7f6f3),
                bg_card: Color::hex(0xf7f6f3),
                bg_card_inner: Color::hex(0xfffefd),
                bg_secondary: Color::hex(0xf2f0ec),
                bg_track: Color::hex(0xe9e6e0),
                bg_hover: Color::hex(0x1b1916).alpha(0.05),
                bg_active: Color::hex(0x1b1916).alpha(0.085),

                text_primary: Color::hex(0x1b1916),
                text_secondary: Color::hex(0x4f4b45),
                text_tertiary: Color::hex(0x6e6961),

                border: Color::hex(0xeeece7),
                border_strong: Color::hex(0xdfdcd6),

                accent,
                accent_text: if accent == Color::hex(0x3d5ae8) {
                    Color::hex(0x334bb5)
                } else {
                    accent
                },
                accent_tint: Color::hex(0xfffefd).mix(accent, 0.11),

                success: Color::hex(0x2fbf8f),
                success_text: Color::hex(0x006e44),
                success_tint: Color::hex(0xeaf7f0),

                warning: Color::hex(0xf2a100),
                warning_text: Color::hex(0x824800),
                warning_tint: Color::hex(0xfeeedb),

                danger: Color::hex(0xd13d1f),
                danger_text: Color::hex(0xa80400),
                danger_tint: Color::hex(0xfdeae5),

                radius_surface: th.radius_lg,
                radius_row: (th.radius + 3.0).min(10.0),
                radius_control: th.radius,
                radius_indicator: th.radius_sm,
            }
        } else {
            Self {
                is_dark: true,
                bg_primary: Color::hex(0x181716),
                bg_sidebar: Color::hex(0x131211),
                bg_card: Color::hex(0x211f1d),
                bg_card_inner: Color::hex(0x292724),
                bg_secondary: Color::hex(0x262421),
                bg_track: Color::hex(0x2e2c29),
                bg_hover: Color::hex(0xeee9e0).alpha(0.06),
                bg_active: Color::hex(0xeee9e0).alpha(0.10),

                text_primary: Color::hex(0xeee9e0),
                text_secondary: Color::hex(0xb8b3aa),
                text_tertiary: Color::hex(0x948f86),

                border: Color::hex(0x2a2825),
                border_strong: Color::hex(0x3a3733),

                accent,
                accent_text: Color::hex(0xeee9e0).mix(accent, 0.58),
                accent_tint: Color::hex(0x1a1918).mix(accent, 0.22),

                success: Color::hex(0x2fbf8f),
                success_text: Color::hex(0x42cc9c),
                success_tint: Color::hex(0x24332b),

                warning: Color::hex(0xf2a100),
                warning_text: Color::hex(0xf5a40d),
                warning_tint: Color::hex(0x3b2f1f),

                danger: Color::hex(0xd13d1f),
                danger_text: Color::hex(0xff7b5c),
                danger_tint: Color::hex(0x3b231d),

                radius_surface: th.radius_lg,
                radius_row: (th.radius + 3.0).min(10.0),
                radius_control: th.radius,
                radius_indicator: th.radius_sm,
            }
        }
    }

    /// 返回对应 Tone 的 (底色 Tint, 文字色 Ink, 强调圆点色 Solid)
    pub fn tone_colors(&self, tone: FuiTone) -> (Color, Color, Color) {
        match tone {
            FuiTone::Neutral => (self.bg_secondary, self.text_secondary, self.text_tertiary),
            FuiTone::Accent => (self.accent_tint, self.accent_text, self.accent),
            FuiTone::Success => (self.success_tint, self.success_text, self.success),
            FuiTone::Warning => (self.warning_tint, self.warning_text, self.warning),
            FuiTone::Danger => (self.danger_tint, self.danger_text, self.danger),
        }
    }
}

/// 生成注入给 CPUI 引擎的 (Light Theme, Dark Theme)，让所有原生输入框、表格、弹窗都对齐 Fragments UI 规范
pub fn build_cpui_themes(
    brand_index: usize,
    font_size: f32,
    surface_radius: f32,
    compact: bool,
) -> (Theme, Theme) {
    let &(light_brand_hex, dark_brand_hex, _, _) = FUI_BRAND_PRESETS
        .get(brand_index)
        .unwrap_or(&FUI_BRAND_PRESETS[0]);

    let light_accent = Color::hex(light_brand_hex);
    let dark_accent = if brand_index == 0 {
        Color::hex(0x5271ff)
    } else if brand_index == 1 {
        Color::hex(0xd6d1c7)
    } else {
        Color::hex(dark_brand_hex)
    };

    let control_radius = (surface_radius * 0.42).clamp(3.0, 8.0);
    let indicator_radius = (surface_radius * 0.25).clamp(2.0, 5.0);

    let mut light = Theme {
        background: Color::hex(0xfffefd),
        foreground: Color::hex(0x1b1916),
        surface: Color::hex(0xfffefd),
        muted: Color::hex(0xf3f1ee),
        muted_foreground: Color::hex(0x67625a),
        border: Color::hex(0xeeece8),
        border_strong: Color::hex(0xe0ddd7),
        accent: light_accent,
        accent_hover: light_accent.mix(Color::hex(0x000000), 0.12),
        accent_active: light_accent.mix(Color::hex(0x000000), 0.22),
        accent_foreground: Color::hex(0xffffff),
        secondary: Color::hex(0xf0eeeb),
        secondary_foreground: Color::hex(0x1b1916),
        danger: Color::hex(0xd13d1f),
        danger_hover: Color::hex(0xb4341b),
        danger_active: Color::hex(0x9f2e18),
        danger_foreground: Color::hex(0xffffff),
        success: Color::hex(0x2fbf8f),
        success_foreground: Color::hex(0x004d2f),
        warning: Color::hex(0xf2a100),
        warning_foreground: Color::hex(0x5c3200),
        ring: light_accent.alpha(0.32),
        // Fragments UI 的静态平面原则：卡片、侧栏、页眉一律零投影，仅用 1px 实线界定层次。
        shadow: Color::hex(0x1b1916).alpha(0.0),
        scrim: Color::hex(0x1b1916).alpha(0.36),
        tooltip: Color::hex(0x1b1916),
        tooltip_foreground: Color::hex(0xfffefd),
        selection: light_accent.alpha(0.18),
        ..Theme::light()
    }
    .with_font_size(font_size);

    light.radius_sm = indicator_radius;
    light.radius = control_radius;
    light.radius_lg = surface_radius;
    light.motion = 0.16;

    let mut dark = Theme {
        background: Color::hex(0x181716),
        foreground: Color::hex(0xeee9e0),
        surface: Color::hex(0x211f1d),
        muted: Color::hex(0x292724),
        muted_foreground: Color::hex(0x948f86),
        border: Color::hex(0x2a2825),
        border_strong: Color::hex(0x3a3733),
        accent: dark_accent,
        accent_hover: dark_accent.mix(Color::hex(0xffffff), 0.12),
        accent_active: dark_accent.mix(Color::hex(0x000000), 0.15),
        accent_foreground: if brand_index == 1 {
            Color::hex(0x1a1918)
        } else {
            Color::hex(0xffffff)
        },
        secondary: Color::hex(0x2a2826),
        secondary_foreground: Color::hex(0xeee9e0),
        danger: Color::hex(0xd13d1f),
        danger_hover: Color::hex(0xe04f31),
        danger_active: Color::hex(0xb4341b),
        danger_foreground: Color::hex(0xffffff),
        success: Color::hex(0x2fbf8f),
        success_foreground: Color::hex(0x052e16),
        warning: Color::hex(0xf2a100),
        warning_foreground: Color::hex(0x3b2100),
        ring: dark_accent.alpha(0.40),
        shadow: Color::hex(0x000000).alpha(0.0),
        scrim: Color::hex(0x000000).alpha(0.68),
        tooltip: Color::hex(0xeee9e0),
        tooltip_foreground: Color::hex(0x1a1918),
        selection: dark_accent.alpha(0.32),
        ..Theme::dark()
    }
    .with_font_size(font_size);

    dark.radius_sm = indicator_radius;
    dark.radius = control_radius;
    dark.radius_lg = surface_radius;
    dark.motion = 0.16;

    if compact {
        (light.compact(), dark.compact())
    } else {
        (light, dark)
    }
}

// ============================================================================
// Fragments UI 复合构建组件（Surface Plane / Divided Card / Badge / Tabs / Nav）
// ============================================================================

/// 居中阅读版心容器（大屏/最大化时限制内容最大宽度并自然留白）
pub fn centered_stage(ui: &mut Ui<'_>, max_w: f32, body: impl FnOnce(&mut Ui<'_>)) {
    ui.row()
        .w_fill()
        .justify_center()
        .children(|ui| {
            ui.container(Style::column().w_fill().max_w(max_w))
                .children(body);
        });
}

/// 居中阅读版心（撑满高度版，供背词页等固定底栏视图使用）
pub fn centered_stage_fill(ui: &mut Ui<'_>, max_w: f32, body: impl FnOnce(&mut Ui<'_>)) {
    ui.row()
        .fill()
        .justify_center()
        .children(|ui| {
            ui.container(Style::column().fill().max_w(max_w))
                .children(body);
        });
}

/// 精简页面顶部工具条（顶栏已展示页面名称，页内不再重复渲染冗余大标题）
#[allow(dead_code)]
pub fn page_header(
    ui: &mut Ui<'_>,
    _code: &str,
    title: &str,
    subtitle: &str,
    right: impl FnOnce(&mut Ui<'_>),
) {
    let f = FuiTokens::of(ui);
    ui.row()
        .w_fill()
        .justify_between()
        .items_center()
        .flex_wrap()
        .gap(12)
        .children(|ui| {
            if !title.is_empty() || !subtitle.is_empty() {
                ui.column().gap(2).children(|ui| {
                    if !title.is_empty() {
                        ui.text(title)
                            .text_size(18)
                            .font_weight(FontWeight(620))
                            .text_color(f.text_primary);
                    }
                    if !subtitle.is_empty() {
                        ui.text(subtitle).text_size(12).text_color(f.text_tertiary);
                    }
                });
            }
            ui.row().gap(8).items_center().flex_wrap().children(right);
        });
}

/// 1px 精细水平分割线（`--fui-border`）
pub fn hairline_h(ui: &mut Ui<'_>) {
    let border = FuiTokens::of(ui).border;
    ui.container(Style::default().w_fill().h(1).bg(border));
}

/// 1px 精细垂直分割线（`--fui-border`）
pub fn hairline_v(ui: &mut Ui<'_>) {
    let border = FuiTokens::of(ui).border;
    ui.container(Style::default().w(1).h_fill().bg(border));
}

/// 光学基线对齐的「单词 + 音标 + 朗读图标」组合行：
/// 音标文字严格贴合大号英文词头基线，24×24 朗读按钮与音标字高光学居中。
pub fn word_head_row(
    ui: &mut Ui<'_>,
    speak_key: impl Hash + Copy,
    word: &str,
    word_size: f32,
    phonetic: &str,
    on_speak: impl FnOnce(),
) {
    let f = FuiTokens::of(ui);
    let sub_pb = if word_size >= 34.0 { 4.0 } else { 2.0 };
    let mut clicked = false;

    ui.row()
        .w_fill()
        .gap(10)
        .items_end()
        .flex_wrap()
        .children(|ui| {
            ui.text(word)
                .text_size(word_size)
                .font_weight(FontWeight(650))
                .text_color(f.text_primary)
                .selectable();

            ui.row()
                .gap(4)
                .pb(sub_pb)
                .items_center()
                .children(|ui| {
                    ui.text(phonetic)
                        .text_size(14)
                        .mono()
                        .text_color(f.text_tertiary)
                        .selectable();

                    let was_hov = ui.local(("spk_btn", speak_key), || false);
                    let hov_t = ui.animate_with(
                        ("spk_btn_t", speak_key),
                        if was_hov { 1.0 } else { 0.0 },
                        motion_snappy(),
                    );
                    let bg = f.bg_hover.alpha(f.bg_hover.a * hov_t);
                    let fg = f.text_tertiary.mix(f.text_primary, hov_t);
                    let (_, resp) = ui
                        .container(
                            Style::row()
                                .size(24, 24)
                                .items_center()
                                .justify_center()
                                .rounded(f.radius_control)
                                .bg(bg),
                        )
                        .children_with_response(|ui| {
                            ui.icon(IconName::VolumeHigh).size(14).text_color(fg);
                        });
                    let now_hov = resp.hovered();
                    if now_hov != was_hov {
                        ui.local_mut(("spk_btn", speak_key), || false, |h| *h = now_hov);
                        ui.request_repaint();
                    }
                    if now_hov {
                        ui.set_cursor(CursorIcon::Pointer);
                    }
                    ui.tooltip(&resp, "朗读发音 (V)");
                    if resp.clicked() {
                        clicked = true;
                    }
                });
        });

    if clicked {
        on_speak();
    }
}

/// Fragments UI 顶栏/工具条无边框精巧图标按钮（28×28 轨道，丝滑缓动悬停态，带 Tooltip）
pub fn icon_action_btn(
    ui: &mut Ui<'_>,
    key: impl Hash + Copy,
    icon: IconName,
    tooltip: &str,
    active: bool,
) -> bool {
    let f = FuiTokens::of(ui);
    let was_hov = ui.local(("icon_btn", key), || false);
    let hov_t = ui.animate_with(
        ("icon_btn_t", key),
        if active || was_hov { 1.0 } else { 0.0 },
        motion_snappy(),
    );
    let target_bg = if active { f.bg_active } else { f.bg_hover };
    let bg = target_bg.alpha(target_bg.a * hov_t);
    let fg = f.text_secondary.mix(f.text_primary, hov_t);

    let (_, resp) = ui
        .container(
            Style::row()
                .size(28, 28)
                .items_center()
                .justify_center()
                .rounded(f.radius_control)
                .bg(bg),
        )
        .children_with_response(|ui| {
            ui.icon(icon).size(15).text_color(fg);
        });

    let now_hov = resp.hovered();
    if now_hov != was_hov {
        ui.local_mut(("icon_btn", key), || false, |h| *h = now_hov);
        ui.request_repaint();
    }
    if now_hov {
        ui.set_cursor(CursorIcon::Pointer);
    }
    ui.tooltip(&resp, tooltip);
    resp.clicked()
}

/// 无边框窗口标题栏控制按钮类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowControlKind {
    Minimize,
    Maximize,
    Restore,
    Close,
}

/// Fragments UI 风格自定义窗口控制按钮（42×44 全高热区，丝滑缓动悬停与语义红关闭态）
pub fn window_control_btn(
    ui: &mut Ui<'_>,
    kind: WindowControlKind,
    tooltip: &str,
    dimmed: bool,
) -> bool {
    let f = FuiTokens::of(ui);
    let was_hov = ui.local(("win_ctrl", kind), || false);
    let hov_t = ui.animate_with(
        ("win_ctrl_t", kind),
        if was_hov { 1.0 } else { 0.0 },
        motion_snappy(),
    );
    let is_close = kind == WindowControlKind::Close;

    let target_bg = if is_close { f.danger } else { f.bg_hover };
    let bg = target_bg.alpha(target_bg.a * hov_t);
    let base_fg = if dimmed {
        f.text_tertiary
    } else {
        f.text_secondary
    };
    let hover_fg = if is_close {
        Color::hex(0xffffff)
    } else {
        f.text_primary
    };
    let fg = base_fg.mix(hover_fg, hov_t);

    let resp = ui.canvas(42, 44).paint(move |p| {
        let (w, h) = p.size();
        if bg.a > 0.0 {
            p.rect(Rect::new(0.0, 0.0, w, h), bg);
        }
        let cx = w * 0.5;
        let cy = h * 0.5;
        let stroke = 1.25;
        match kind {
            WindowControlKind::Minimize => {
                p.line((cx - 5.0, cy + 0.5), (cx + 5.0, cy + 0.5), stroke, fg);
            }
            WindowControlKind::Maximize => {
                let (l, t, r, b) = (cx - 4.5, cy - 4.5, cx + 4.5, cy + 4.5);
                p.line((l, t), (r, t), stroke, fg);
                p.line((r, t), (r, b), stroke, fg);
                p.line((r, b), (l, b), stroke, fg);
                p.line((l, b), (l, t), stroke, fg);
            }
            WindowControlKind::Restore => {
                // 后方重叠窗口边框
                p.line((cx - 2.5, cy - 4.5), (cx + 4.5, cy - 4.5), stroke, fg);
                p.line((cx + 4.5, cy - 4.5), (cx + 4.5, cy + 2.5), stroke, fg);
                // 前方窗口框
                let (l, t, r, b) = (cx - 4.5, cy - 2.5, cx + 2.5, cy + 4.5);
                p.line((l, t), (r, t), stroke, fg);
                p.line((r, t), (r, b), stroke, fg);
                p.line((r, b), (l, b), stroke, fg);
                p.line((l, b), (l, t), stroke, fg);
            }
            WindowControlKind::Close => {
                p.line((cx - 4.5, cy - 4.5), (cx + 4.5, cy + 4.5), stroke, fg);
                p.line((cx + 4.5, cy - 4.5), (cx - 4.5, cy + 4.5), stroke, fg);
            }
        }
    });

    let now_hov = resp.hovered();
    if now_hov != was_hov {
        ui.local_mut(("win_ctrl", kind), || false, |h| *h = now_hov);
        ui.request_repaint();
    }
    if now_hov {
        ui.set_cursor(CursorIcon::Pointer);
    }
    ui.tooltip(&resp, tooltip);
    resp.clicked()
}

/// Fragments UI 标志性的双几何切片品牌图标（Canvas 实时矢量绘制）
pub fn brand_glyph(ui: &mut Ui<'_>) {
    let f = FuiTokens::of(ui);
    ui.canvas(22, 22).paint(move |p| {
        p.rounded(Rect::new(1.0, 2.0, 12.0, 12.0), 3.0, f.accent);
        p.rounded(
            Rect::new(9.0, 8.0, 12.0, 12.0),
            3.0,
            f.text_primary.alpha(0.88),
        );
        p.rounded(Rect::new(9.0, 8.0, 5.0, 6.0), 1.5, f.bg_primary);
    });
}

/// Fragments UI 标准紧凑徽章（20px 轨道高、`3px` indicator 圆角、11px 550 字重）
pub fn badge(ui: &mut Ui<'_>, text: impl Display, tone: FuiTone) {
    let f = FuiTokens::of(ui);
    let (bg, ink, _) = f.tone_colors(tone);
    let st = Style::row()
        .h(20)
        .pl(8)
        .pr(9)
        .items_center()
        .rounded(f.radius_indicator)
        .bg(bg);
    ui.container(st).children(|ui| {
        ui.text(text)
            .text_size(11)
            .font_weight(FontWeight(550))
            .text_color(ink);
    });
}

/// 带 6px 状态圆点的 Fragments UI 状态徽章
pub fn dot_badge(ui: &mut Ui<'_>, text: impl Display, tone: FuiTone) {
    let f = FuiTokens::of(ui);
    let (bg, ink, dot) = f.tone_colors(tone);
    let st = Style::row()
        .h(20)
        .pl(7)
        .pr(9)
        .gap(5)
        .items_center()
        .rounded(f.radius_indicator)
        .bg(bg);
    ui.container(st).children(|ui| {
        ui.container(Style::default().size(6, 6).rounded(99).bg(dot));
        ui.text(text)
            .text_size(11)
            .font_weight(FontWeight(550))
            .text_color(ink);
    });
}

/// JetBrains Mono 键盘按键微章（`20px` 高、`1px` 细框、`--fui-bg-secondary` 底色）
pub fn kbd_tag(ui: &mut Ui<'_>, key_label: impl Display) {
    let f = FuiTokens::of(ui);
    let st = Style::row()
        .h(20)
        .px(6)
        .items_center()
        .justify_center()
        .rounded(f.radius_indicator)
        .bg(f.bg_secondary)
        .border(1, f.border_strong);
    ui.container(st).children(|ui| {
        ui.text(key_label)
            .text_size(10.5)
            .mono()
            .font_weight(FontWeight(500))
            .text_color(f.text_secondary);
    });
}

/// 清爽柔和卡片（浅色调微面，暗夜模式略亮于画布形成自然层级）
pub fn divided_card(
    ui: &mut Ui<'_>,
    title: impl Display,
    description: Option<&str>,
    header_right: impl FnOnce(&mut Ui<'_>),
    body: impl FnOnce(&mut Ui<'_>),
) {
    let f = FuiTokens::of(ui);
    let outer = Style::column()
        .w_fill()
        .bg(f.bg_card)
        .rounded(f.radius_surface);

    ui.container(outer).children(|ui| {
        ui.row()
            .w_fill()
            .px(20)
            .pt(16)
            .pb(6)
            .gap(12)
            .justify_between()
            .items_center()
            .children(|ui| {
                ui.column().gap(2).children(|ui| {
                    ui.text(title)
                        .text_size(14.5)
                        .font_weight(FontWeight(600))
                        .text_color(f.text_primary);
                    if let Some(desc) = description
                        && !desc.is_empty()
                    {
                        ui.text(desc).text_size(12).text_color(f.text_tertiary);
                    }
                });
                header_right(ui);
            });

        ui.column().w_fill().px(20).pt(8).pb(18).gap(14).children(body);
    });
}

/// Fragments UI 次级暖石底色内嵌面（`--fui-bg-secondary` + 8px 圆角）
pub fn wash_panel(ui: &mut Ui<'_>, padding: f32, body: impl FnOnce(&mut Ui<'_>)) {
    let f = FuiTokens::of(ui);
    let st = Style::column()
        .w_fill()
        .p(padding)
        .gap(5)
        .rounded(f.radius_row)
        .bg(f.bg_secondary);
    ui.container(st).children(body);
}

/// Fragments UI 语义提示横幅（替代厚重弹窗感 Alert，采用柔和 Tint 底色与高对比 Ink）
pub fn callout(ui: &mut Ui<'_>, title: &str, content: impl Display, tone: FuiTone) {
    let f = FuiTokens::of(ui);
    let (bg, ink, dot) = f.tone_colors(tone);
    let st = Style::row()
        .w_fill()
        .p(11)
        .gap(10)
        .items_start()
        .rounded(f.radius_row)
        .bg(bg)
        .border(1, dot.alpha(0.24));
    ui.container(st).children(|ui| {
        ui.container(Style::default().w(3).h(18).rounded(2).bg(dot));
        ui.column().w_fill().gap(2).children(|ui| {
            if !title.is_empty() {
                ui.text(title)
                    .text_size(12)
                    .font_weight(FontWeight(600))
                    .text_color(ink);
            }
            ui.text(content).text_size(12.5).text_color(f.text_primary);
        });
    });
}

/// Fragments UI 精细极窄进度条（`4px` 轨道高，自带丝滑缓动推进）
pub fn slim_progress(ui: &mut Ui<'_>, ratio: f32, tone: FuiTone) {
    let f = FuiTokens::of(ui);
    let (_, _, fill) = if tone == FuiTone::Neutral {
        (f.bg_track, f.text_primary, f.accent)
    } else {
        f.tone_colors(tone)
    };
    let clamped = ratio.clamp(0.0, 1.0);
    let anim = ui.animate_with("slim_prog", clamped, motion_smooth());
    ui.canvas(Sizing::FILL, 4).paint(move |p| {
        let (w, h) = p.size();
        p.rounded(Rect::new(0.0, 0.0, w, h), 2.0, f.bg_track);
        if anim > 0.005 {
            p.rounded(Rect::new(0.0, 0.0, (w * anim).max(4.0), h), 2.0, fill);
        }
    });
}

/// Fragments UI 指标数据卡（Tabular 数字 + 语义圆点 + 等宽副标）
pub fn metric_card(
    ui: &mut Ui<'_>,
    eyebrow_code: &str,
    label: &str,
    value: impl Display,
    sub_meta: impl Display,
    tone: FuiTone,
) {
    let f = FuiTokens::of(ui);
    let (_, _, dot) = f.tone_colors(tone);
    let st = Style::column()
        .w_fill()
        .p(16)
        .gap(7)
        .bg(f.bg_card)
        .rounded(f.radius_surface);

    ui.container(st).tabular_nums(true).children(|ui| {
        ui.row()
            .w_fill()
            .justify_between()
            .items_center()
            .children(|ui| {
                ui.text(label)
                    .text_size(12)
                    .font_weight(FontWeight(500))
                    .text_color(f.text_secondary);
                ui.text(eyebrow_code)
                    .text_size(10.5)
                    .mono()
                    .text_color(f.text_tertiary);
            });

        ui.text(value)
            .text_size(27)
            .font_weight(FontWeight(650))
            .text_color(f.text_primary);

        ui.row().gap(6).items_center().children(|ui| {
            ui.container(Style::default().size(6, 6).rounded(99).bg(dot));
            ui.text(sub_meta).text_size(11.5).text_color(f.text_tertiary);
        });
    });
}

/// Fragments UI `Tabs` Ghost 下划线式标签栏（`Tabs.module.scss` `data-variant="ghost"`）
pub fn ghost_tabs(
    ui: &mut Ui<'_>,
    current: &mut usize,
    tabs: &[(usize, &str)],
    trailing: impl FnOnce(&mut Ui<'_>),
) -> bool {
    let f = FuiTokens::of(ui);
    let mut changed = false;

    ui.column().w_fill().children(|ui| {
        ui.row()
            .w_fill()
            .justify_between()
            .items_center()
            .children(|ui| {
                ui.row().gap(22).items_center().children(|ui| {
                    for &(val, label) in tabs {
                        let active = *current == val;
                        let act_t = ui.animate_with(
                            ("ghost_tab_t", val),
                            if active { 1.0 } else { 0.0 },
                            motion_smooth(),
                        );
                        let (_, resp) = ui.column().gap(8).pt(4).children_with_response(|ui| {
                            ui.text(label)
                                .text_size(13.5)
                                .font_weight(if active {
                                    FontWeight(600)
                                } else {
                                    FontWeight(450)
                                })
                                .text_color(f.text_secondary.mix(f.text_primary, act_t));
                            ui.canvas(Sizing::FILL, 2).paint(move |p| {
                                if act_t > 0.01 {
                                    let (w, h) = p.size();
                                    let seg = w * act_t;
                                    let x = (w - seg) * 0.5;
                                    p.rounded(Rect::new(x, 0.0, seg, h), 1.0, f.accent.alpha(act_t));
                                }
                            });
                        });

                        if resp.hovered() {
                            ui.set_cursor(CursorIcon::Pointer);
                        }
                        if resp.clicked() && !active {
                            *current = val;
                            changed = true;
                        }
                    }
                });

                ui.row().gap(8).items_center().children(trailing);
            });
        hairline_h(ui);
    });

    changed
}

/// Fragments UI 侧边栏导航项（`34px` 轨道高，支持外部滑动激活胶囊背景）
pub fn sidebar_nav_item(
    ui: &mut Ui<'_>,
    active: bool,
    collapsed: bool,
    icon: IconName,
    label: &str,
    count_badge: Option<usize>,
) -> Response {
    sidebar_nav_item_inner(ui, active, collapsed, false, icon, label, count_badge)
}

/// 配合侧栏滑动胶囊使用的导航项（激活背景与指示条由底层 `ui.stack()` 滑动层统一绘制）
pub fn sidebar_nav_item_sliding(
    ui: &mut Ui<'_>,
    active: bool,
    collapsed: bool,
    icon: IconName,
    label: &str,
    count_badge: Option<usize>,
) -> Response {
    sidebar_nav_item_inner(ui, active, collapsed, true, icon, label, count_badge)
}

fn sidebar_nav_item_inner(
    ui: &mut Ui<'_>,
    active: bool,
    collapsed: bool,
    sliding_bg: bool,
    icon: IconName,
    label: &str,
    count_badge: Option<usize>,
) -> Response {
    let f = FuiTokens::of(ui);

    let id_seed = label;
    let hovered = ui.local(id_seed, || false);
    let act_t = ui.animate_with(
        ("nav_act", id_seed),
        if active { 1.0 } else { 0.0 },
        motion_smooth(),
    );
    let hov_t = ui.animate_with(
        ("nav_hov", id_seed),
        if hovered && !active { 1.0 } else { 0.0 },
        motion_snappy(),
    );

    let bg = if sliding_bg {
        f.bg_hover.alpha(f.bg_hover.a * hov_t)
    } else if act_t >= hov_t {
        f.bg_active.alpha(f.bg_active.a * act_t)
    } else {
        f.bg_hover.alpha(f.bg_hover.a * hov_t)
    };

    let icon_color = f.text_tertiary.mix(f.accent, act_t);
    let text_color = f
        .text_secondary
        .mix(f.text_primary, act_t.max(hov_t * 0.65));

    let row_style = if collapsed {
        Style::row()
            .w_fill()
            .h(34)
            .justify_center()
            .items_center()
            .rounded(f.radius_control)
            .bg(bg)
    } else {
        Style::row()
            .w_fill()
            .h(34)
            .px(8)
            .gap(9)
            .items_center()
            .rounded(f.radius_control)
            .bg(bg)
    };

    let (_, resp) = ui.container(row_style).children_with_response(|ui| {
        if collapsed {
            ui.icon(icon).size(16).text_color(icon_color);
        } else {
            if sliding_bg {
                // 预留 2px 占位槽，与底层滑动强调色指示条精确对齐
                ui.container(Style::default().w(2).h(16));
            } else {
                ui.canvas(2, 16).paint(move |p| {
                    if act_t > 0.02 {
                        let h = 14.0 * act_t;
                        let y = (16.0 - h) * 0.5;
                        p.rounded(Rect::new(0.0, y, 2.0, h), 1.0, f.accent.alpha(act_t));
                    }
                });
            }
            ui.icon(icon).size(15).text_color(icon_color);
            ui.text(label)
                .text_size(13.5)
                .font_weight(if active {
                    FontWeight(580)
                } else {
                    FontWeight(450)
                })
                .text_color(text_color)
                .w_fill()
                .truncate();

            if let Some(cnt) = count_badge
                && cnt > 0
            {
                let pill_bg = if active {
                    f.accent_tint
                } else {
                    f.bg_secondary
                };
                let pill_ink = if active {
                    f.accent_text
                } else {
                    f.text_tertiary
                };
                ui.container(
                    Style::row()
                        .h(18)
                        .px(5)
                        .items_center()
                        .rounded(f.radius_indicator)
                        .bg(pill_bg),
                )
                .children(|ui| {
                    ui.text(cnt)
                        .text_size(10.5)
                        .mono()
                        .font_weight(FontWeight(550))
                        .text_color(pill_ink);
                });
            }
        }
    });

    let now_hov = resp.hovered();
    if now_hov != hovered {
        ui.local_mut(id_seed, || false, |h| *h = now_hov);
        ui.request_repaint();
    }
    if now_hov {
        ui.set_cursor(CursorIcon::Pointer);
    }
    if collapsed {
        if let Some(cnt) = count_badge
            && cnt > 0
        {
            ui.tooltip(&resp, format_args!("{label} ({cnt})"));
        } else {
            ui.tooltip(&resp, label);
        }
    }
    resp
}

/// Fragments UI 互动选项卡片行（用于四选一快测、语境完形与阅读理解题）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChoiceVisualState {
    Idle,
    Correct,
    Wrong,
    Dimmed,
}

pub fn choice_option_row(
    ui: &mut Ui<'_>,
    key_hint: &str,
    primary_text: impl Display,
    secondary_meta: Option<&str>,
    state: ChoiceVisualState,
) -> bool {
    let f = FuiTokens::of(ui);
    let hover_key = ("choice_hov", key_hint);
    let was_hov = ui.local(hover_key, || false);
    let hov_t = ui.animate_with(
        ("choice_hov_t", key_hint),
        if was_hov && state == ChoiceVisualState::Idle {
            1.0
        } else {
            0.0
        },
        motion_snappy(),
    );

    // 严格在两个 100% 不透明色之间插值，彻底杜绝半透明 alpha 混色导致的悬停移出灰闪
    let hover_surface = if f.is_dark {
        Color::hex(0x32302c)
    } else {
        Color::hex(0xf4f2ee)
    };
    let (bg, border_col, key_bg, key_ink, text_col) = match state {
        ChoiceVisualState::Idle => (
            f.bg_card_inner.mix(hover_surface, hov_t),
            f.border.mix(f.border_strong, hov_t),
            f.bg_secondary.mix(f.bg_track, hov_t),
            f.text_secondary.mix(f.text_primary, hov_t),
            f.text_primary,
        ),
        ChoiceVisualState::Correct => (
            f.success_tint,
            f.success,
            f.success,
            Color::hex(0xffffff),
            f.text_primary,
        ),
        ChoiceVisualState::Wrong => (
            f.danger_tint,
            f.danger,
            f.danger,
            Color::hex(0xffffff),
            f.text_primary,
        ),
        ChoiceVisualState::Dimmed => (
            f.bg_primary,
            f.border.alpha(0.55),
            f.bg_secondary,
            f.text_tertiary,
            f.text_tertiary,
        ),
    };

    let row_st = Style::row()
        .w_fill()
        .px(14)
        .py(11)
        .gap(12)
        .items_center()
        .rounded(f.radius_row)
        .bg(bg)
        .border(1, border_col);

    let (_, resp) = ui.container(row_st).children_with_response(|ui| {
        ui.container(
            Style::row()
                .size(22, 22)
                .items_center()
                .justify_center()
                .rounded(f.radius_indicator)
                .bg(key_bg),
        )
        .children(|ui| {
            ui.text(key_hint)
                .text_size(11.5)
                .mono()
                .font_weight(FontWeight(600))
                .text_color(key_ink);
        });

        ui.text(primary_text)
            .text_size(14)
            .font_weight(FontWeight(500))
            .text_color(text_col)
            .w_fill();

        if let Some(meta) = secondary_meta
            && !meta.is_empty()
        {
            ui.text(meta)
                .text_size(12)
                .mono()
                .text_color(f.text_tertiary);
        }
    });

    let now_hov = resp.hovered() && state == ChoiceVisualState::Idle;
    if now_hov != was_hov {
        ui.local_mut(hover_key, || false, |h| *h = now_hov);
        ui.request_repaint();
    }
    if now_hov {
        ui.set_cursor(CursorIcon::Pointer);
    }

    resp.clicked()
}

/// SM-2 背词四档记忆评分卡（Fragments Choice-Card 风格：顶行快捷键与动作，底行等宽复习间隔）
pub fn rating_card_button(
    ui: &mut Ui<'_>,
    key_num: &str,
    title: &str,
    interval_text: &str,
    tone: FuiTone,
) -> bool {
    let f = FuiTokens::of(ui);
    let hover_key = ("rate_hov", key_num);
    let was_hov = ui.local(hover_key, || false);
    let hov_t = ui.animate_with(
        ("rate_hov_t", key_num),
        if was_hov { 1.0 } else { 0.0 },
        motion_snappy(),
    );
    let (tint, ink, solid) = f.tone_colors(tone);

    let bg = f.bg_card_inner.mix(tint, hov_t);
    let border_col = f.border.mix(solid, hov_t * 0.65);

    let st = Style::column()
        .w_fill()
        .px(12)
        .py(8)
        .gap(4)
        .rounded(f.radius_row)
        .bg(bg)
        .border(1, border_col);

    let (_, resp) = ui.container(st).children_with_response(|ui| {
        ui.row()
            .w_fill()
            .justify_between()
            .items_center()
            .children(|ui| {
                ui.row().gap(6).items_center().children(|ui| {
                    ui.container(Style::default().size(6, 6).rounded(99).bg(solid));
                    ui.text(title)
                        .text_size(13.5)
                        .font_weight(FontWeight(600))
                        .text_color(f.text_primary.mix(ink, hov_t));
                });
                ui.container(
                    Style::row()
                        .size(18, 18)
                        .items_center()
                        .justify_center()
                        .rounded(f.radius_indicator)
                        .bg(f.bg_secondary.mix(tint, hov_t)),
                )
                .children(|ui| {
                    ui.text(key_num)
                        .text_size(10.5)
                        .mono()
                        .font_weight(FontWeight(600))
                        .text_color(ink);
                });
            });
        ui.text(interval_text)
            .text_size(11)
            .mono()
            .text_color(f.text_tertiary.mix(ink, hov_t));
    });

    let now_hov = resp.hovered();
    if now_hov != was_hov {
        ui.local_mut(hover_key, || false, |h| *h = now_hov);
        ui.request_repaint();
    }
    if now_hov {
        ui.set_cursor(CursorIcon::Pointer);
    }

    resp.clicked()
}
