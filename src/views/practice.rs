//! 快速复习（Practice）：词义四选一 + 拼写默写，支持回合制目标、离线朗读与错词一键重练结算。

use cpui::{FontWeight, IconName, Key, Shortcut, Style, Ui};

use crate::app::WordbankApp;
use crate::fui::{self, ChoiceVisualState, FuiTokens, FuiTone};
use crate::tts;
use crate::views::DECK_FILTER_OPTIONS;

const ROUND_OPTS: [(usize, &str); 3] = [(10, "每组 10 题"), (20, "每组 20 题"), (0, "无限模式")];

pub fn show(app: &mut WordbankApp, ui: &mut Ui<'_>) {
    app.ensure_practice_question();
    let f = FuiTokens::of(ui);

    ui.scroll().fill().children(|ui| {
        ui.column().w_fill().px(28).py(20).children(|ui| {
            fui::centered_stage(ui, 820.0, |ui| {
                ui.column().w_fill().gap(16).children(|ui| {
                    // 1. 顶部控制条（顶栏已展示「快速复习」，此处不重复矛盾大标题）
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
                                    .w(188)
                                    .changed()
                                {
                                    app.state.settings.active_deck_filter = deck_filter;
                                    app.restart_practice_round();
                                    app.save_state_quiet();
                                }
                                let mut round_size = app.practice_round_size;
                                if ui.select(&mut round_size, &ROUND_OPTS).w(122).changed() {
                                    app.practice_round_size = round_size;
                                    app.restart_practice_round();
                                }
                            });

                            ui.row().gap(8).items_center().children(|ui| {
                                if app.practice_round_size > 0 {
                                    ui.text(format_args!(
                                        "本组 {} / {}",
                                        app.practice_round_done.min(app.practice_round_size),
                                        app.practice_round_size
                                    ))
                                    .text_size(12)
                                    .mono()
                                    .text_color(f.text_secondary);
                                }
                                let combo_tone = if app.practice_combo >= 2 {
                                    FuiTone::Warning
                                } else {
                                    FuiTone::Neutral
                                };
                                fui::dot_badge(
                                    ui,
                                    format_args!("连击 ×{}", app.practice_combo),
                                    combo_tone,
                                );
                            });
                        });

                    if app.practice_round_size > 0 {
                        let r_ratio = app.practice_round_done as f32
                            / app.practice_round_size.max(1) as f32;
                        fui::slim_progress(ui, r_ratio, FuiTone::Accent);
                    }

                    let tab_hint = if app.practice_tab == 0 {
                        "1–4 秒选 · V 朗读 · Space 下一题"
                    } else {
                        "Enter 核对 · V 朗读 · 拼错可原词重拼"
                    };
                    let prev_tab = app.practice_tab;
                    fui::ghost_tabs(
                        ui,
                        &mut app.practice_tab,
                        &[(0, "词义四选一"), (1, "拼写默写")],
                        |ui| {
                            ui.text(tab_hint)
                                .text_size(10.5)
                                .mono()
                                .text_color(f.text_tertiary);
                        },
                    );
                    if app.practice_tab != prev_tab {
                        app.practice_round_finished = false;
                        app.ensure_practice_question();
                    }

                    if app.practice_round_finished {
                        show_round_summary(app, ui);
                    } else if app.practice_tab == 0 {
                        show_speed_quiz(app, ui);
                    } else {
                        show_spelling_dictation(app, ui);
                    }
                });
            });
        });
    });
}

fn card_frame(ui: &mut Ui<'_>, f: &FuiTokens, body: impl FnOnce(&mut Ui<'_>)) {
    ui.container(
        Style::column()
            .w_fill()
            .bg(f.bg_card)
            .rounded(f.radius_surface),
    )
    .children(body);
}

fn show_round_summary(app: &mut WordbankApp, ui: &mut Ui<'_>) {
    let f = FuiTokens::of(ui);
    let total = app.practice_round_done.max(1);
    let pct = app.practice_round_correct as f32 * 100.0 / total as f32;
    let wrong_ids = app.practice_round_wrong_ids.clone();

    card_frame(ui, &f, |ui| {
        ui.column()
            .w_fill()
            .p(28)
            .gap(18)
            .items_center()
            .children(|ui| {
                ui.container(
                    Style::row()
                        .size(48, 48)
                        .items_center()
                        .justify_center()
                        .rounded(24)
                        .bg(if pct >= 80.0 {
                            f.success_tint
                        } else {
                            f.accent_tint
                        }),
                )
                .children(|ui| {
                    ui.icon(IconName::Award).size(24).text_color(if pct >= 80.0 {
                        f.success
                    } else {
                        f.accent
                    });
                });

                ui.text(format_args!("本组完成 · 正确率 {pct:.0}%"))
                    .text_size(22)
                    .font_weight(FontWeight(650))
                    .text_color(f.text_primary);
                ui.text(format_args!(
                    "共作答 {} 题，答对 {} 题，错词 {} 个（已自动加入 SM-2 优先复习）",
                    app.practice_round_done,
                    app.practice_round_correct,
                    wrong_ids.len()
                ))
                .text_size(12.5)
                .text_color(f.text_secondary);

                if !wrong_ids.is_empty() {
                    ui.container(
                        Style::column()
                            .w_fill()
                            .p(16)
                            .gap(8)
                            .rounded(f.radius_row)
                            .bg(f.bg_card_inner),
                    )
                    .children(|ui| {
                        ui.text("本组错词回顾")
                            .text_size(11.5)
                            .font_weight(FontWeight(600))
                            .text_color(f.text_tertiary);
                        for (idx, wid) in wrong_ids.iter().enumerate() {
                            if let Some(w) = app.words.iter().find(|x| &x.id == wid) {
                                ui.row()
                                    .w_fill()
                                    .justify_between()
                                    .items_center()
                                    .gap(10)
                                    .children(|ui| {
                                        ui.row().gap(8).items_baseline().children(|ui| {
                                            ui.text(&w.word)
                                                .text_size(14.5)
                                                .font_weight(FontWeight(600))
                                                .text_color(f.text_primary);
                                            ui.text(&w.phonetic)
                                                .text_size(11.5)
                                                .mono()
                                                .text_color(f.text_tertiary);
                                        });
                                        ui.row().gap(8).items_center().children(|ui| {
                                            ui.text(&w.meaning_zh)
                                                .text_size(12)
                                                .text_color(f.text_secondary)
                                                .truncate();
                                            if fui::icon_action_btn(
                                                ui,
                                                ("sum_spk", idx),
                                                IconName::VolumeHigh,
                                                "朗读",
                                                false,
                                            ) {
                                                tts::speak(&w.word);
                                            }
                                        });
                                    });
                            }
                        }
                    });
                }

                ui.row().gap(10).items_center().children(|ui| {
                    if !wrong_ids.is_empty()
                        && ui
                            .button("一键重练本组错词")
                            .icon(IconName::Refresh)
                            .primary()
                            .clicked()
                    {
                        app.retry_practice_wrong_words();
                    }
                    let next_btn = ui.button("开启新一轮").icon(IconName::ArrowRight);
                    let next_btn = if wrong_ids.is_empty() {
                        next_btn.primary()
                    } else {
                        next_btn.outline()
                    };
                    if next_btn.clicked() {
                        app.restart_practice_round();
                    }
                });
            });
    });
}

fn show_speed_quiz(app: &mut WordbankApp, ui: &mut Ui<'_>) {
    let f = FuiTokens::of(ui);

    let Some(q) = app.quiz_question.clone() else {
        empty_state(
            ui,
            "当前筛选范围词条不足 4 个",
            "请切换到「全部词库」或先添加更多单词。",
        );
        return;
    };

    let Some(target) = app.words.get(q.target_idx).cloned() else {
        return;
    };

    if ui.shortcut_pressed(Shortcut::new('v')) {
        tts::speak(&target.word);
    }

    if q.chosen.is_none() {
        for (idx, ch) in [(0, '1'), (1, '2'), (2, '3'), (3, '4')] {
            if ui.shortcut_pressed(Shortcut::new(ch)) {
                app.answer_quiz(idx);
                return;
            }
        }
    } else if ui.key_pressed(Key::Space) || ui.key_pressed(Key::Enter) {
        app.next_quiz_question();
        return;
    }

    card_frame(ui, &f, |ui| {
        ui.row()
            .w_fill()
            .px(24)
            .py(13)
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap(10)
            .children(|ui| {
                ui.text(format_args!(
                    "{} · {}",
                    target.deck.short_label(),
                    target.topic
                ))
                .text_size(12)
                .text_color(f.text_tertiary);

                let mut dir = usize::from(app.quiz_reverse_zh_to_en);
                if ui.segmented(&mut dir).small().children(|g| {
                    g.item(0, "看英文选释义");
                    g.item(1, "看中文选英文");
                }) {
                    app.quiz_reverse_zh_to_en = dir == 1;
                    app.next_quiz_question();
                }
            });
        fui::hairline_h(ui);

        ui.column().w_fill().p(26).gap(18).children(|ui| {
            ui.column().w_fill().gap(8).children(|ui| {
                if app.quiz_reverse_zh_to_en {
                    ui.text("请选择与下列中文释义匹配的英文单词")
                        .text_size(11.5)
                        .text_color(f.text_tertiary);
                    ui.text(&target.meaning_zh)
                        .text_size(23)
                        .font_weight(FontWeight(600))
                        .text_color(f.text_primary);
                } else {
                    fui::word_head_row(
                        ui,
                        "quiz_speak",
                        &target.word,
                        36.0,
                        &target.phonetic,
                        || tts::speak(&target.word),
                    );
                }
            });

            ui.column().w_fill().gap(9).children(|ui| {
                let answered = q.chosen.is_some();
                for (opt_pos, &word_idx) in q.options.iter().enumerate() {
                    let Some(opt_word) = app.words.get(word_idx) else {
                        continue;
                    };
                    let primary = match (app.quiz_reverse_zh_to_en, answered) {
                        (true, false) => opt_word.word.clone(),
                        (true, true) => format!("{}  {}", opt_word.word, opt_word.phonetic),
                        (false, _) => opt_word.meaning_zh.clone(),
                    };
                    let revealed_meta = if answered {
                        if app.quiz_reverse_zh_to_en {
                            Some(opt_word.meaning_zh.clone())
                        } else {
                            Some(format!("{} {}", opt_word.word, opt_word.phonetic))
                        }
                    } else {
                        None
                    };
                    let state = match q.chosen {
                        None => ChoiceVisualState::Idle,
                        Some(_) if opt_pos == q.correct_pos => ChoiceVisualState::Correct,
                        Some(chosen) if chosen == opt_pos => ChoiceVisualState::Wrong,
                        Some(_) => ChoiceVisualState::Dimmed,
                    };
                    if fui::choice_option_row(
                        ui,
                        &format!("{}", opt_pos + 1),
                        primary,
                        revealed_meta.as_deref(),
                        state,
                    ) && !answered
                    {
                        app.answer_quiz(opt_pos);
                    }
                }
            });

            if let Some(chosen) = q.chosen {
                fui::hairline_h(ui);
                let is_right = chosen == q.correct_pos;
                if is_right {
                    fui::callout(
                        ui,
                        "回答正确",
                        format_args!(
                            "{} {} — {}",
                            target.word, target.phonetic, target.meaning_zh
                        ),
                        FuiTone::Success,
                    );
                } else {
                    fui::callout(
                        ui,
                        "再巩固一下",
                        format_args!(
                            "正确答案：{} · {} {} — {}（已加入优先复习）",
                            q.correct_pos + 1,
                            target.word,
                            target.phonetic,
                            target.meaning_zh
                        ),
                        FuiTone::Danger,
                    );
                }

                ui.container(
                    Style::column()
                        .w_fill()
                        .p(14)
                        .gap(4)
                        .rounded(f.radius_row)
                        .bg(f.bg_card_inner),
                )
                .children(|ui| {
                    ui.text(format_args!("词根助记：{}", target.morphology))
                        .text_size(12)
                        .text_color(f.text_secondary);
                    ui.text(format_args!("例句：{}", target.example_en))
                        .text_size(12)
                        .text_color(f.text_tertiary);
                });

                ui.row().w_fill().justify_end().gap(8).children(|ui| {
                    if ui
                        .button("加入生词本")
                        .icon(IconName::Star)
                        .ghost()
                        .small()
                        .clicked()
                    {
                        app.toggle_star(&target.id);
                        ui.toast("已更新生词本状态");
                    }
                    let next_label = if app.practice_round_size > 0
                        && app.practice_round_done >= app.practice_round_size
                    {
                        "查看本组结算"
                    } else {
                        "下一题"
                    };
                    if ui
                        .button(next_label)
                        .icon_end(IconName::ArrowRight)
                        .primary()
                        .clicked()
                    {
                        app.next_quiz_question();
                    }
                    fui::kbd_tag(ui, "Space");
                });
            }
        });
    });
}

fn show_spelling_dictation(app: &mut WordbankApp, ui: &mut Ui<'_>) {
    let f = FuiTokens::of(ui);
    let Some(word_idx) = app.spelling_target_idx else {
        empty_state(ui, "当前范围暂无可默写词条", "请切换词书范围后再试。");
        return;
    };
    let Some(target) = app.words.get(word_idx).cloned() else {
        return;
    };

    card_frame(ui, &f, |ui| {
        ui.row()
            .w_fill()
            .px(24)
            .py(13)
            .justify_between()
            .items_center()
            .flex_wrap()
            .gap(10)
            .children(|ui| {
                ui.text(format_args!(
                    "{} · {}",
                    target.deck.short_label(),
                    target.topic
                ))
                .text_size(12)
                .text_color(f.text_tertiary);

                ui.row().gap(4).items_center().children(|ui| {
                    if ui
                        .button("朗读")
                        .icon(IconName::VolumeHigh)
                        .ghost()
                        .small()
                        .clicked()
                    {
                        tts::speak(&target.word);
                    }
                    if ui
                        .button("提示")
                        .icon(IconName::Lightbulb)
                        .ghost()
                        .small()
                        .clicked()
                    {
                        app.spelling_show_hint = true;
                    }
                    if ui
                        .button("换一词")
                        .icon(IconName::Refresh)
                        .ghost()
                        .small()
                        .clicked()
                    {
                        app.next_spelling_question();
                    }
                });
            });
        fui::hairline_h(ui);

        ui.column().w_fill().p(26).gap(16).children(|ui| {
            ui.column().w_fill().gap(6).children(|ui| {
                ui.text(&target.meaning_zh)
                    .text_size(22)
                    .font_weight(FontWeight(600))
                    .text_color(f.text_primary);
                ui.row().gap(8).items_center().children(|ui| {
                    ui.text(format_args!("音标 {}", target.phonetic))
                        .text_size(13)
                        .mono()
                        .text_color(f.text_tertiary);
                    if fui::icon_action_btn(
                        ui,
                        "spell_speak",
                        IconName::VolumeHigh,
                        "点击听读音默写",
                        false,
                    ) {
                        tts::speak(&target.word);
                    }
                });
                if app.spelling_show_hint {
                    let chars: Vec<char> = target.word.chars().collect();
                    let first = chars.first().copied().unwrap_or('?');
                    let last = chars.last().copied().unwrap_or('?');
                    fui::badge(
                        ui,
                        format_args!(
                            "以 {first} 开头 · 以 {last} 结尾 · 共 {} 个字母",
                            chars.len()
                        ),
                        FuiTone::Warning,
                    );
                }
            });

            ui.container(
                Style::column()
                    .w_fill()
                    .p(16)
                    .gap(5)
                    .rounded(f.radius_row)
                    .bg(f.bg_card_inner),
            )
            .children(|ui| {
                ui.text("语境例句")
                    .text_size(11)
                    .font_weight(FontWeight(600))
                    .text_color(f.text_tertiary);
                ui.text(target.blanked_example())
                    .text_size(15)
                    .text_color(f.text_primary);
                ui.text(&target.example_zh)
                    .text_size(12)
                    .text_color(f.text_secondary);
            });

            ui.row().w_fill().gap(10).items_center().children(|ui| {
                let input_resp = ui
                    .text_input(&mut app.spelling_input)
                    .placeholder("输入完整英文拼写，按 Enter 核对…")
                    .autofocus()
                    .w_fill()
                    .response();

                if app.spelling_result.is_none() {
                    if input_resp.submitted()
                        || ui
                            .button("提交核对")
                            .icon(IconName::Check)
                            .primary()
                            .clicked()
                    {
                        app.check_spelling();
                    }
                    if ui.button("看答案").ghost().small().clicked() {
                        app.reveal_spelling_answer();
                    }
                } else {
                    let next_label = if app.practice_round_size > 0
                        && app.practice_round_done >= app.practice_round_size
                    {
                        "查看结算"
                    } else {
                        "下一词"
                    };
                    if input_resp.submitted()
                        || ui
                            .button(next_label)
                            .icon_end(IconName::ArrowRight)
                            .primary()
                            .clicked()
                    {
                        app.next_spelling_question();
                    }
                }
            });

            if let Some(correct) = app.spelling_result {
                if correct {
                    fui::callout(
                        ui,
                        "满分拼写",
                        format_args!(
                            "{} {} — {}",
                            target.word, target.phonetic, target.meaning_zh
                        ),
                        FuiTone::Success,
                    );
                } else {
                    fui::callout(
                        ui,
                        "拼写有偏差（已加入重点复习）",
                        format_args!(
                            "你的输入：\"{}\" · 正确拼写：\"{}\" ({})",
                            app.spelling_input.trim(),
                            target.word,
                            target.phonetic
                        ),
                        FuiTone::Danger,
                    );
                }
                ui.row()
                    .w_fill()
                    .justify_between()
                    .items_center()
                    .flex_wrap()
                    .gap(8)
                    .children(|ui| {
                        ui.text(format_args!("词根巧记：{}", target.morphology))
                            .text_size(11.5)
                            .text_color(f.text_tertiary);
                        ui.row().gap(6).items_center().children(|ui| {
                            if !correct
                                && ui
                                    .button("重拼一次")
                                    .icon(IconName::RotateCcw)
                                    .outline()
                                    .small()
                                    .clicked()
                            {
                                app.retry_current_spelling();
                            }
                            let starred = app
                                .state
                                .records
                                .get(&target.id)
                                .is_some_and(|r| r.starred);
                            if ui
                                .button(if starred { "已在生词本" } else { "加入生词本" })
                                .icon(IconName::Star)
                                .ghost()
                                .small()
                                .clicked()
                            {
                                app.toggle_star(&target.id);
                                ui.toast("已更新生词本状态");
                            }
                        });
                    });
            }
        });
    });
}

fn empty_state(ui: &mut Ui<'_>, title: &str, description: &str) {
    let f = FuiTokens::of(ui);
    ui.container(
        Style::column()
            .w_fill()
            .p(40)
            .gap(10)
            .items_center()
            .bg(f.bg_card)
            .rounded(f.radius_surface),
    )
    .children(|ui| {
        ui.icon(IconName::Help).size(24).text_color(f.text_tertiary);
        ui.text(title)
            .text_size(16)
            .font_weight(FontWeight(600))
            .text_color(f.text_primary);
        ui.text(description)
            .text_size(12)
            .text_color(f.text_secondary);
    });
}
