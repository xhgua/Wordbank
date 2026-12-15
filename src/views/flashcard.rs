//! 核心背单词模块（Flashcards）：
//! 居中阅读版心 + 离线朗读 + 撤销/斩词 + 翻面防误触冷却 + 等高双栏与可折叠笔记 + 底部常驻 SM-2 评分坞。

use cpui::{Align, FontWeight, IconName, Key, Shortcut, Style, Ui};

use crate::app::{NavPage, WordbankApp};
use crate::fui::{self, FuiTokens, FuiTone};
use crate::models::{CardPromptMode, StudyRating};
use crate::srs::preview_next_intervals;
use crate::tts;
use crate::views::DECK_FILTER_OPTIONS;

#[cfg(target_os = "macos")]
const UNDO_KEY_LABEL: &str = "⌘Z";
#[cfg(not(target_os = "macos"))]
const UNDO_KEY_LABEL: &str = "Ctrl+Z";

pub fn show(app: &mut WordbankApp, ui: &mut Ui<'_>) {
    let f = FuiTokens::of(ui);

    // 全局撤销快捷键（Ctrl+Z / Backspace）
    if (ui.shortcut_pressed(Shortcut::command('z')) || ui.key_pressed(Key::Backspace))
        && app.undo_last_flashcard()
    {
        ui.toast("已撤销上一词评分");
        return;
    }

    let mut trigger_flip = false;
    let mut trigger_rating: Option<StudyRating> = None;
    let mut trigger_star = false;
    let mut trigger_copy = false;
    let mut trigger_speak = false;
    let mut trigger_master = false;

    if !app.flashcard_queue.is_empty() {
        if !app.flashcard_revealed {
            if ui.key_pressed(Key::Space)
                || ui.key_pressed(Key::Enter)
                || ui.shortcut_pressed(Shortcut::new(' '))
            {
                trigger_flip = true;
            }
        } else if ui.shortcut_pressed(Shortcut::new('1')) {
            trigger_rating = Some(StudyRating::Again);
        } else if ui.shortcut_pressed(Shortcut::new('2')) {
            trigger_rating = Some(StudyRating::Hard);
        } else if ui.shortcut_pressed(Shortcut::new('3'))
            || ((ui.key_pressed(Key::Space) || ui.key_pressed(Key::Enter))
                && app.can_space_rate_flashcard())
        {
            trigger_rating = Some(StudyRating::Good);
        } else if ui.shortcut_pressed(Shortcut::new('4')) {
            trigger_rating = Some(StudyRating::Easy);
        }

        if ui.shortcut_pressed(Shortcut::new('s')) {
            trigger_star = true;
        }
        if ui.shortcut_pressed(Shortcut::new('c')) {
            trigger_copy = true;
        }
        if ui.shortcut_pressed(Shortcut::new('v')) {
            trigger_speak = true;
        }
        if ui.shortcut_pressed(Shortcut::new('d')) {
            trigger_master = true;
        }
    }

    if trigger_flip {
        app.reveal_flashcard();
    }

    ui.column().fill().px(28).py(16).children(|ui| {
        fui::centered_stage_fill(ui, 860.0, |ui| {
            ui.column().fill().gap(14).children(|ui| {
                // 1. 统一材质的轻量顶部控制条（顶栏已有「背单词」，此处不重复大标题）
                ui.row()
                    .w_fill()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap(10)
                    .children(|ui| {
                        ui.row().gap(8).items_center().flex_wrap().children(|ui| {
                            let mut deck_filter = app.state.settings.active_deck_filter;
                            if ui
                                .select(&mut deck_filter, &DECK_FILTER_OPTIONS)
                                .w(152)
                                .changed()
                            {
                                app.state.settings.active_deck_filter = deck_filter;
                                app.rebuild_flashcard_queue();
                                app.save_state_quiet();
                            }
                            let mut mode_idx = match app.state.settings.card_mode {
                                CardPromptMode::EnToZh => 0usize,
                                CardPromptMode::ZhToEn => 1usize,
                                CardPromptMode::ContextSentence => 2usize,
                            };
                            if ui.segmented(&mut mode_idx).small().children(|g| {
                                g.item(0, "英译中");
                                g.item(1, "中译英");
                                g.item(2, "语境猜词");
                            }) {
                                app.state.settings.card_mode = match mode_idx {
                                    1 => CardPromptMode::ZhToEn,
                                    2 => CardPromptMode::ContextSentence,
                                    _ => CardPromptMode::EnToZh,
                                };
                                app.flashcard_revealed = false;
                                app.flashcard_revealed_at = None;
                                app.save_state_quiet();
                            }
                        });

                        ui.row().gap(4).items_center().children(|ui| {
                            if !app.flashcard_undo.is_empty()
                                && ui
                                    .button("撤销")
                                    .icon(IconName::Undo)
                                    .ghost()
                                    .small()
                                    .tooltip(format!("撤销上一词 ({UNDO_KEY_LABEL} / Backspace)"))
                                    .clicked()
                            {
                                app.undo_last_flashcard();
                                ui.toast("已撤销上一词评分");
                            }
                            if ui
                                .button("刷新")
                                .icon(IconName::Refresh)
                                .ghost()
                                .small()
                                .clicked()
                            {
                                app.rebuild_flashcard_queue();
                                ui.toast("已更新今日队列");
                            }
                            if ui
                                .button("打乱")
                                .icon(IconName::Shuffle)
                                .ghost()
                                .small()
                                .clicked()
                            {
                                app.shuffle_flashcard_queue();
                            }
                        });
                    });

                // 2. 极简本轮进度条
                let done = app.flashcard_completed_in_session;
                let remaining = app.flashcard_queue.len();
                let total = (done + remaining).max(1);
                let ratio = done as f32 / total as f32;

                ui.column().w_fill().gap(6).children(|ui| {
                    ui.row()
                        .w_fill()
                        .justify_between()
                        .items_center()
                        .children(|ui| {
                            ui.text(format_args!("本轮已完成 {done} · 剩余 {remaining} 词"))
                                .text_size(12)
                                .text_color(f.text_tertiary);
                            ui.text(format_args!(
                                "Space 翻面 · 1–4 评分 · V 朗读 · D 熟记 · {UNDO_KEY_LABEL} 撤销"
                            ))
                            .text_size(10.5)
                            .mono()
                            .text_color(f.text_tertiary);
                        });
                    fui::slim_progress(ui, ratio, FuiTone::Accent);
                });

                let Some(&word_idx) = app.flashcard_queue.first() else {
                    show_completed_state(app, ui);
                    return;
                };

                let Some(word) = app.words.get(word_idx).cloned() else {
                    app.flashcard_queue.clear();
                    return;
                };

                if trigger_speak {
                    tts::speak(&word.word);
                }
                if trigger_star {
                    let now_starred = app.toggle_star(&word.id);
                    ui.toast(if now_starred {
                        "已加入生词本"
                    } else {
                        "已移出生词本"
                    });
                }
                if trigger_copy {
                    ui.copy_text(format!(
                        "{} {} {}",
                        word.word, word.phonetic, word.meaning_zh
                    ));
                    ui.toast("已复制单词与释义");
                }
                if trigger_master {
                    app.mark_current_flashcard_mastered();
                    ui.toast(format_args!("已标记为熟记（{UNDO_KEY_LABEL} 可撤销）"))
                        .success();
                    return;
                }
                if let Some(rating) = trigger_rating {
                    app.rate_current_flashcard(rating);
                    return;
                }

                let rec = app.state.records.get(&word.id).cloned().unwrap_or_default();
                let intervals = preview_next_intervals(app.state.records.get(&word.id));

                // 3. 主词卡（暗夜模式下略亮于画布，浅色模式下柔和微底色；严格收紧色彩预算）
                ui.container(
                    Style::column()
                        .fill()
                        .bg(f.bg_card)
                        .rounded(f.radius_surface)
                        .overflow_hidden(),
                )
                .children(|ui| {
                    // 3a. 克制克简的卡片顶栏：中性元信息 + 统一轻量操作
                    ui.row()
                        .w_fill()
                        .px(24)
                        .py(11)
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap(8)
                        .children(|ui| {
                            ui.row().gap(10).items_center().flex_wrap().children(|ui| {
                                ui.row().gap(6).items_center().flex_wrap().children(|ui| {
                                    let dot_color = f.text_tertiary.alpha(0.55);
                                    ui.text(word.deck.short_label())
                                        .text_size(12)
                                        .text_color(f.text_tertiary);
                                    ui.text("·").text_size(12).text_color(dot_color);
                                    ui.text(&word.topic)
                                        .text_size(12)
                                        .text_color(f.text_tertiary);
                                    ui.text("·").text_size(12).text_color(dot_color);
                                    ui.text(rec.stage().label())
                                        .text_size(12)
                                        .text_color(f.text_tertiary);
                                    ui.text("·").text_size(12).text_color(dot_color);
                                    ui.text(format_args!("复习 {} 次", rec.total_reviews))
                                        .text_size(12)
                                        .text_color(f.text_tertiary);
                                });
                                if rec.lapses > 0 {
                                    fui::badge(
                                        ui,
                                        format_args!("易错 {} 次", rec.lapses),
                                        FuiTone::Danger,
                                    );
                                }
                            });

                            ui.row().gap(2).items_center().children(|ui| {
                                if ui
                                    .button("朗读")
                                    .icon(IconName::VolumeHigh)
                                    .ghost()
                                    .small()
                                    .tooltip("离线朗读发音 (V)")
                                    .clicked()
                                {
                                    tts::speak(&word.word);
                                }
                                if ui
                                    .button("熟记")
                                    .icon(IconName::Check)
                                    .ghost()
                                    .small()
                                    .tooltip("太简单，直接标为已掌握 (D)")
                                    .clicked()
                                {
                                    app.mark_current_flashcard_mastered();
                                    ui.toast(format_args!(
                                        "已标记为熟记（{UNDO_KEY_LABEL} 可撤销）"
                                    ))
                                    .success();
                                    return;
                                }
                                let star_label = if rec.starred { "已收藏" } else { "收藏" };
                                if ui
                                    .button(star_label)
                                    .icon(IconName::Star)
                                    .ghost()
                                    .small()
                                    .tooltip("加入/移出生词本 (S)")
                                    .clicked()
                                {
                                    let now_starred = app.toggle_star(&word.id);
                                    ui.toast(if now_starred {
                                        "已加入生词本"
                                    } else {
                                        "已移出生词本"
                                    });
                                }
                                if ui
                                    .button("复制")
                                    .icon(IconName::Copy)
                                    .ghost()
                                    .small()
                                    .tooltip("复制单词与释义 (C)")
                                    .clicked()
                                {
                                    ui.copy_text(format!(
                                        "{} {} — {}",
                                        word.word, word.phonetic, word.meaning_zh
                                    ));
                                    ui.toast("已复制词条");
                                }
                            });
                        });

                    fui::hairline_h(ui);

                    // 3b. 卡片中部主体
                    if !app.flashcard_revealed {
                        ui.column()
                            .fill()
                            .px(32)
                            .justify_center()
                            .items_center()
                            .gap(12)
                            .children(|ui| match app.state.settings.card_mode {
                                CardPromptMode::EnToZh => {
                                    ui.text(&word.word)
                                        .text_size(48)
                                        .font_weight(FontWeight(650))
                                        .text_color(f.text_primary)
                                        .selectable();
                                    if app.state.settings.show_phonetic_on_front {
                                        ui.row().gap(6).items_center().children(|ui| {
                                            ui.text(&word.phonetic)
                                                .text_size(15)
                                                .mono()
                                                .text_color(f.text_tertiary);
                                            if fui::icon_action_btn(
                                                ui,
                                                "front_speak",
                                                IconName::VolumeHigh,
                                                "朗读发音 (V)",
                                                false,
                                            ) {
                                                tts::speak(&word.word);
                                            }
                                        });
                                    }
                                    ui.text("先在脑海中回想释义与用法，再按 Space 翻面核对")
                                        .text_size(12.5)
                                        .text_color(f.text_tertiary);
                                }
                                CardPromptMode::ZhToEn => {
                                    ui.text("看中文释义回想英文拼写")
                                        .text_size(11.5)
                                        .text_color(f.text_tertiary);
                                    ui.text(&word.meaning_zh)
                                        .text_size(24)
                                        .font_weight(FontWeight(600))
                                        .text_color(f.text_primary)
                                        .text_align(Align::Center);
                                    if app.state.settings.show_phonetic_on_front {
                                        ui.text(format_args!(
                                            "首字母 {} · 共 {} 个字母",
                                            word.word.chars().next().unwrap_or('?'),
                                            word.word.len()
                                        ))
                                        .text_size(12)
                                        .mono()
                                        .text_color(f.text_tertiary);
                                    }
                                }
                                CardPromptMode::ContextSentence => {
                                    ui.text("根据真题语境推断空格单词")
                                        .text_size(11.5)
                                        .text_color(f.text_tertiary);
                                    ui.text(word.blanked_example())
                                        .text_size(20)
                                        .font_weight(FontWeight(520))
                                        .text_color(f.text_primary)
                                        .line_height(30)
                                        .text_align(Align::Center);
                                    ui.text(&word.example_zh)
                                        .text_size(12.5)
                                        .text_color(f.text_secondary)
                                        .text_align(Align::Center);
                                }
                            });
                    } else {
                        ui.scroll().fill().children(|ui| {
                            ui.column().w_fill().px(22).py(14).gap(10).children(|ui| {
                                // 词头 + 朗读按钮 + 核心释义
                                ui.container(
                                    Style::column()
                                        .w_fill()
                                        .p(14)
                                        .gap(5)
                                        .rounded(f.radius_row)
                                        .bg(f.bg_card_inner),
                                )
                                .children(|ui| {
                                    fui::word_head_row(
                                        ui,
                                        "back_speak",
                                        &word.word,
                                        30.0,
                                        &word.phonetic,
                                        || tts::speak(&word.word),
                                    );
                                    ui.text(&word.meaning_zh)
                                        .text_size(16)
                                        .font_weight(FontWeight(600))
                                        .text_color(f.text_primary)
                                        .selectable();
                                    ui.text(&word.meaning_en)
                                        .text_size(12)
                                        .text_color(f.text_tertiary)
                                        .selectable();
                                });

                                // 等高双栏：词根助记 + 高频搭配（items_stretch 彻底消除左右参差）
                                if word.collocations.is_empty() {
                                    info_panel(ui, "词根助记", &word.morphology, &f);
                                } else {
                                    ui.row().w_fill().gap(12).items_stretch().children(|ui| {
                                        info_panel(ui, "词根助记", &word.morphology, &f);
                                        info_panel(ui, "高频搭配", &word.collocations, &f);
                                    });
                                }

                                // 真题双语例句 + 轻量易混提示
                                ui.container(
                                    Style::column()
                                        .w_fill()
                                        .gap(5)
                                        .p(14)
                                        .rounded(f.radius_row)
                                        .bg(f.bg_card_inner),
                                )
                                .children(|ui| {
                                    ui.row()
                                        .w_fill()
                                        .justify_between()
                                        .items_center()
                                        .children(|ui| {
                                            ui.text("真题例句")
                                                .text_size(11)
                                                .font_weight(FontWeight(600))
                                                .text_color(f.text_tertiary);
                                            if fui::icon_action_btn(
                                                ui,
                                                "ex_speak",
                                                IconName::VolumeHigh,
                                                "朗读例句",
                                                false,
                                            ) {
                                                tts::speak(&word.example_en);
                                            }
                                        });
                                    ui.text(&word.example_en)
                                        .text_size(14)
                                        .font_weight(FontWeight(500))
                                        .text_color(f.text_primary)
                                        .selectable();
                                    ui.text(&word.example_zh)
                                        .text_size(12.5)
                                        .text_color(f.text_secondary)
                                        .selectable();

                                    if !word.confusables.is_empty() {
                                        fui::hairline_h(ui);
                                        ui.text(format_args!("易混辨析：{}", word.confusables))
                                            .text_size(12)
                                            .text_color(f.text_secondary)
                                            .selectable();
                                    }
                                });

                                // 可折叠助记笔记（无笔记默认收起，释放底部呼吸空间；Enter / Esc 保存收起防卡快捷键）
                                let show_note_input =
                                    app.flashcard_note_open || !rec.user_note.is_empty();
                                if !show_note_input {
                                    ui.row().w_fill().children(|ui| {
                                        if ui
                                            .button("添加助记笔记")
                                            .icon(IconName::Plus)
                                            .ghost()
                                            .small()
                                            .clicked()
                                        {
                                            app.flashcard_note_open = true;
                                        }
                                    });
                                } else {
                                    ui.row().w_fill().gap(8).items_center().children(|ui| {
                                        let mut note_buf = rec.user_note.clone();
                                        let resp = ui
                                            .text_input(&mut note_buf)
                                            .placeholder("记录谐音联想或用法（按 Enter 完成）…")
                                            .w_fill()
                                            .response();
                                        if resp.changed() {
                                            app.update_user_note(&word.id, note_buf);
                                        }
                                        if resp.submitted() || ui.key_pressed(Key::Escape) {
                                            app.flashcard_note_open = false;
                                        }
                                        if ui.button("完成").ghost().small().clicked() {
                                            app.flashcard_note_open = false;
                                        }
                                    });
                                }
                            });
                        });
                    }

                    // 3c. 底部固定操作坞
                    fui::hairline_h(ui);

                    if !app.flashcard_revealed {
                        ui.row()
                            .w_fill()
                            .px(20)
                            .py(14)
                            .gap(10)
                            .justify_center()
                            .items_center()
                            .children(|ui| {
                                let reveal_label = match app.state.settings.card_mode {
                                    CardPromptMode::ContextSentence => "显示单词与释义",
                                    CardPromptMode::ZhToEn => "显示英文与例句",
                                    CardPromptMode::EnToZh => "显示释义与例句",
                                };
                                if ui
                                    .button(reveal_label)
                                    .icon(IconName::Eye)
                                    .primary()
                                    .clicked()
                                {
                                    app.reveal_flashcard();
                                }
                                fui::kbd_tag(ui, "Space");
                            });
                    } else {
                        ui.column()
                            .w_fill()
                            .px(20)
                            .py(12)
                            .gap(8)
                            .children(|ui| {
                                ui.grid(160).gap(10).children(|ui| {
                                    if fui::rating_card_button(
                                        ui,
                                        "1",
                                        "忘记",
                                        &intervals[0],
                                        FuiTone::Danger,
                                    ) {
                                        app.rate_current_flashcard(StudyRating::Again);
                                    }
                                    if fui::rating_card_button(
                                        ui,
                                        "2",
                                        "模糊",
                                        &intervals[1],
                                        FuiTone::Warning,
                                    ) {
                                        app.rate_current_flashcard(StudyRating::Hard);
                                    }
                                    if fui::rating_card_button(
                                        ui,
                                        "3",
                                        "认识",
                                        &intervals[2],
                                        FuiTone::Accent,
                                    ) {
                                        app.rate_current_flashcard(StudyRating::Good);
                                    }
                                    if fui::rating_card_button(
                                        ui,
                                        "4",
                                        "熟练",
                                        &intervals[3],
                                        FuiTone::Success,
                                    ) {
                                        app.rate_current_flashcard(StudyRating::Easy);
                                    }
                                });
                            });
                    }
                });
            });
        });
    });
}

fn info_panel(ui: &mut Ui<'_>, title: &str, content: &str, f: &FuiTokens) {
    ui.container(
        Style::column()
            .w_fill()
            .p(15)
            .gap(6)
            .rounded(f.radius_row)
            .bg(f.bg_card_inner),
    )
    .children(|ui| {
        ui.text(title)
            .text_size(11)
            .font_weight(FontWeight(600))
            .text_color(f.text_tertiary);
        ui.text(content)
            .text_size(13)
            .text_color(f.text_secondary)
            .selectable();
    });
}

fn show_completed_state(app: &mut WordbankApp, ui: &mut Ui<'_>) {
    let f = FuiTokens::of(ui);
    ui.container(
        Style::column()
            .fill()
            .p(40)
            .gap(14)
            .justify_center()
            .items_center()
            .bg(f.bg_card)
            .rounded(f.radius_surface),
    )
    .children(|ui| {
        ui.container(
            Style::row()
                .size(44, 44)
                .items_center()
                .justify_center()
                .rounded(22)
                .bg(f.success_tint),
        )
        .children(|ui| {
            ui.icon(IconName::Award).size(22).text_color(f.success);
        });
        ui.text("本轮队列已全部完成")
            .text_size(22)
            .font_weight(FontWeight(600))
            .text_color(f.text_primary);
        ui.text("可以再加练一组新词，或前往快速复习检验拼写。")
            .text_size(13)
            .text_color(f.text_secondary);
        ui.row()
            .gap(10)
            .flex_wrap()
            .justify_center()
            .children(|ui| {
                if ui
                    .button("再加练 15 词")
                    .icon(IconName::Plus)
                    .primary()
                    .clicked()
                {
                    app.load_bonus_flashcard_batch(15);
                }
                if ui
                    .button("前往快速复习")
                    .icon(IconName::Zap)
                    .outline()
                    .clicked()
                {
                    app.ensure_practice_question();
                    app.page = NavPage::Practice;
                }
                if ui
                    .button("切换全部词库")
                    .icon(IconName::Layers)
                    .ghost()
                    .clicked()
                {
                    app.state.settings.active_deck_filter = 0;
                    app.rebuild_flashcard_queue();
                }
            });
    });
}
