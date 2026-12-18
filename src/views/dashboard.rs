//! 学习总览页（Dashboard）：核心指标、84 天 CPU Canvas 学习热力图、掌握度分布图与今日精选核心词。

use cpui::{Color, CursorIcon, FontWeight, IconName, Rect, Sizing, Style, Ui};

use crate::app::{NavPage, WordbankApp};
use crate::fui::{self, FuiTokens, FuiTone};
use crate::srs::{compute_overview_metrics, recent_daily_activities, today_str};
use crate::views::{DECK_FILTER_OPTIONS, deck_fui_tone, stage_fui_tone};

pub fn show(app: &mut WordbankApp, ui: &mut Ui<'_>) {
    let today = today_str();
    let metrics = compute_overview_metrics(&app.words, &app.state, &today);
    let f = FuiTokens::of(ui);

    ui.scroll().fill().children(|ui| {
        ui.column().w_fill().px(32).py(20).gap(18).children(|ui| {
            // 1. 顶部筛选与快捷动作（顶栏已展示「统计」，此处不再重复冲突标题）
            ui.row()
                .w_fill()
                .justify_between()
                .items_center()
                .flex_wrap()
                .gap(12)
                .children(|ui| {
                    let mut deck_filter = app.state.settings.active_deck_filter;
                    if ui
                        .select(&mut deck_filter, &DECK_FILTER_OPTIONS)
                        .w(192)
                        .changed()
                    {
                        app.state.settings.active_deck_filter = deck_filter;
                        app.rebuild_flashcard_queue();
                        app.save_state_quiet();
                    }
                    ui.row().gap(8).items_center().children(|ui| {
                        if ui
                            .button("开始今日背词")
                            .icon(IconName::Rocket)
                            .primary()
                            .clicked()
                        {
                            app.rebuild_flashcard_queue();
                            app.page = NavPage::Flashcards;
                        }
                        if ui
                            .button("快速复习")
                            .icon(IconName::Zap)
                            .ghost()
                            .clicked()
                        {
                            app.ensure_practice_question();
                            app.page = NavPage::Practice;
                        }
                    });
                });

            let learned_total =
                metrics.learning_count + metrics.reviewing_count + metrics.mastered_count;
            let mastery_pct = if metrics.total_words == 0 {
                0.0
            } else {
                metrics.mastered_count as f32 * 100.0 / metrics.total_words as f32
            };

            // 2. 四项核心指标（最小窗口 1000px 下也保持整齐 4 列，避免 3+1 孤儿卡片）
            ui.grid(165).gap(14).children(|ui| {
                fui::metric_card(
                    ui,
                    "TODAY",
                    "今日新学",
                    format_args!(
                        "{} / {}",
                        metrics.today_stat.new_learned, app.state.settings.daily_new_goal
                    ),
                    format_args!("已复习 {} 词次", metrics.today_stat.reviewed),
                    FuiTone::Accent,
                );
                fui::metric_card(
                    ui,
                    "DUE",
                    "今日待复习",
                    metrics.due_today_count,
                    format_args!(
                        "生词本 {} · 易错 {}",
                        metrics.starred_count, metrics.lapsed_count
                    ),
                    FuiTone::Warning,
                );
                fui::metric_card(
                    ui,
                    "STREAK",
                    "连续打卡",
                    format_args!("{} 天", metrics.streak_days),
                    format_args!("今日互动 {} 次", metrics.today_stat.total_activity()),
                    FuiTone::Danger,
                );
                fui::metric_card(
                    ui,
                    "MASTERY",
                    "词库掌握",
                    format_args!("{mastery_pct:.1}%"),
                    format_args!("已学 {} / {} 词", learned_total, metrics.total_words),
                    FuiTone::Success,
                );
            });

            // 3. 双栏可视化：掌握阶段分布 + 14 日活跃趋势 / 84 天打卡热力图
            let wide_charts = ui.available_width() >= 680.0;
            let chart_layout = if wide_charts {
                Style::row().w_fill().gap(16).items_stretch()
            } else {
                Style::column().w_fill().gap(16)
            };
            ui.container(chart_layout).children(|ui| {
                divided_visual_left(ui, app, &metrics, &today, &f);
                divided_visual_right(ui, app, &metrics, &today, &f);
            });

            // 5. 今日精选核心词
            if !app.words.is_empty() {
                let day_hash: usize = today.bytes().map(|b| b as usize).sum();
                let featured_idx = (day_hash * 13) % app.words.len();
                let featured = app.words[featured_idx].clone();
                let rec = app
                    .state
                    .records
                    .get(&featured.id)
                    .cloned()
                    .unwrap_or_default();

                fui::divided_card(
                    ui,
                    "今日精选核心词",
                    Some("按日期自动轮换 · 可一键置顶背诵或收入生词本"),
                    |ui| {
                        ui.row().gap(6).items_center().children(|ui| {
                            fui::badge(
                                ui,
                                featured.deck.short_label(),
                                deck_fui_tone(featured.deck),
                            );
                            fui::badge(ui, &featured.topic, FuiTone::Neutral);
                            fui::badge(ui, rec.stage().label(), stage_fui_tone(rec.stage()));
                        });
                    },
                    |ui| {
                        ui.row()
                            .w_fill()
                            .justify_between()
                            .items_start()
                            .flex_wrap()
                            .gap(14)
                            .children(|ui| {
                                ui.column().gap(6).children(|ui| {
                                    ui.row().gap(12).items_baseline().children(|ui| {
                                        ui.text(&featured.word)
                                            .text_size(28)
                                            .font_weight(FontWeight(650))
                                            .text_color(f.text_primary)
                                            .selectable();
                                        ui.text(&featured.phonetic)
                                            .text_size(13)
                                            .mono()
                                            .text_color(f.text_tertiary);
                                    });
                                    ui.text(&featured.meaning_zh)
                                        .text_size(14.5)
                                        .font_weight(FontWeight(550))
                                        .text_color(f.text_primary)
                                        .selectable();
                                    ui.text(format_args!("词根巧记：{}", featured.morphology))
                                        .text_size(12)
                                        .text_color(f.text_secondary);
                                });

                                ui.row().gap(8).items_center().children(|ui| {
                                    if ui
                                        .button("立即背诵")
                                        .icon(IconName::Play)
                                        .primary()
                                        .small()
                                        .clicked()
                                    {
                                        app.jump_to_flashcard_word(&featured.id);
                                    }
                                    let star_label = if rec.starred {
                                        "已收藏"
                                    } else {
                                        "加入生词本"
                                    };
                                    if ui
                                        .button(star_label)
                                        .icon(IconName::Star)
                                        .outline()
                                        .small()
                                        .clicked()
                                    {
                                        app.toggle_star(&featured.id);
                                    }
                                    if ui
                                        .button("词库详看")
                                        .icon_end(IconName::ArrowRight)
                                        .ghost()
                                        .small()
                                        .clicked()
                                    {
                                        app.selected_lexicon_word_id = Some(featured.id.clone());
                                        app.page = NavPage::Lexicon;
                                    }
                                });
                            });

                        ui.container(
                            Style::column()
                                .w_fill()
                                .p(14)
                                .gap(4)
                                .rounded(f.radius_row)
                                .bg(f.bg_card_inner),
                        )
                        .children(|ui| {
                            ui.text("真题例句")
                                .text_size(11)
                                .font_weight(FontWeight(600))
                                .text_color(f.text_tertiary);
                            ui.text(&featured.example_en)
                                .text_size(13.5)
                                .text_color(f.text_primary)
                                .selectable();
                            ui.text(&featured.example_zh)
                                .text_size(12)
                                .text_color(f.text_secondary)
                                .selectable();
                        });
                    },
                );
            }
        });
    });
}

fn divided_visual_left(
    ui: &mut Ui<'_>,
    app: &mut WordbankApp,
    metrics: &crate::srs::OverviewMetrics,
    today: &str,
    f: &FuiTokens,
) {
    let f = *f;
    fui::divided_card(
        ui,
        "词汇掌握阶段分布",
        None,
        |ui| {
            ui.text(format_args!("共 {} 词", metrics.total_words))
                .text_size(11)
                .mono()
                .text_color(f.text_tertiary);
        },
        |ui| {
            let total = metrics.total_words.max(1) as f32;
            let bar_t = ui.animate_with("dash_mastery_t", 1.0, fui::motion_smooth());
            let segments = [
                (metrics.mastered_count as f32 / total * bar_t, f.success),
                (metrics.reviewing_count as f32 / total * bar_t, f.accent),
                (metrics.learning_count as f32 / total * bar_t, f.warning),
            ];

            ui.canvas(Sizing::FILL, 18).paint(move |p| {
                let (w, h) = p.size();
                p.rounded(Rect::new(0.0, 0.0, w, h), 4.0, f.bg_track);

                let mut cursor_x = 0.0_f32;
                for (frac, col) in segments {
                    if frac <= 0.0 {
                        continue;
                    }
                    if cursor_x > 0.0 {
                        cursor_x += 2.0;
                    }
                    let remain = (w - cursor_x).max(0.0);
                    if remain <= 1.0 {
                        break;
                    }
                    let seg_w = (w * frac).max(5.0).min(remain);
                    p.rounded(Rect::new(cursor_x, 0.0, seg_w, h), 4.0, col);
                    cursor_x += seg_w;
                }
            });

            ui.flow().gap(8).children(|ui| {
                fui::dot_badge(
                    ui,
                    format_args!("已掌握 {}", metrics.mastered_count),
                    FuiTone::Success,
                );
                fui::dot_badge(
                    ui,
                    format_args!("巩固中 {}", metrics.reviewing_count),
                    FuiTone::Accent,
                );
                fui::dot_badge(
                    ui,
                    format_args!("初识 {}", metrics.learning_count),
                    FuiTone::Warning,
                );
                fui::dot_badge(
                    ui,
                    format_args!("未学习 {}", metrics.new_count),
                    FuiTone::Neutral,
                );
            });

            fui::hairline_h(ui);

            ui.row()
                .w_fill()
                .justify_between()
                .items_center()
                .children(|ui| {
                    ui.text("近 14 天学习活跃趋势")
                        .text_size(12)
                        .font_weight(FontWeight(550))
                        .text_color(f.text_primary);
                    ui.text("新学 + 复习 + 特训")
                        .text_size(10.5)
                        .mono()
                        .text_color(f.text_tertiary);
                });

            let recent_14 = recent_daily_activities(&app.state.daily_history, today, 14);
            let max_val = recent_14
                .iter()
                .map(|(_, v)| *v)
                .max()
                .unwrap_or(10)
                .max(10) as f32;
            let counts_14: Vec<u32> = recent_14.iter().map(|(_, c)| *c).collect();
            let chart_t = ui.animate_with("dash_chart_t", 1.0, fui::motion_smooth());

            let chart_resp = ui.canvas(Sizing::FILL, 76).paint(move |p| {
                let (w, h) = p.size();
                let n = counts_14.len().max(1) as f32;
                let gap = 5.0;
                let bar_w = ((w - gap * (n - 1.0)) / n).max(4.0);
                for (i, &val) in counts_14.iter().enumerate() {
                    let x = i as f32 * (bar_w + gap);
                    p.rounded(Rect::new(x, 2.0, bar_w, h - 4.0), 2.5, f.bg_track);
                    if val > 0 {
                        let ratio = (val as f32 / max_val).clamp(0.10, 1.0) * chart_t;
                        let bh = (h - 4.0) * ratio;
                        p.rounded(Rect::new(x, h - 2.0 - bh, bar_w, bh), 2.5, f.accent);
                    }
                }
            });

            if let Some((px, _)) = ui.pointer().filter(|_| chart_resp.hovered()) {
                let rect = chart_resp.rect();
                if rect.w > 1.0 {
                    let idx = (((px - rect.x) / rect.w) * 14.0).floor() as usize;
                    if let Some((d_str, cnt)) = recent_14.get(idx.min(13)) {
                        ui.tooltip(&chart_resp, format_args!("{d_str}：学习互动 {cnt} 次"));
                    }
                }
            }
        },
    );
}

fn divided_visual_right(
    ui: &mut Ui<'_>,
    app: &mut WordbankApp,
    _metrics: &crate::srs::OverviewMetrics,
    today: &str,
    f: &FuiTokens,
) {
    let f = *f;
    fui::divided_card(
        ui,
        "近 12 周学习热力图",
        None,
        |ui| {
            ui.text("84 DAYS")
                .text_size(10.5)
                .mono()
                .text_color(f.text_tertiary);
        },
        |ui| {
            let days_84 = recent_daily_activities(&app.state.daily_history, today, 84);
            let prev_hov: Option<usize> = ui.local("heat_hov_idx", || None);
            let mut now_hov: Option<usize> = None;

            // 左侧星期坐标 + 12 列 × 7 行独立原生交互小方块
            ui.row()
                .w_fill()
                .py(6)
                .justify_center()
                .items_center()
                .children(|ui| {
                    ui.row().gap(6).items_center().children(|ui| {
                        ui.column().gap(5).children(|ui| {
                            for (row, label) in
                                ["一", "", "三", "", "五", "", "日"].iter().enumerate()
                            {
                                let _ = row;
                                ui.container(
                                    Style::row().w(14).h(16).items_center().justify_end(),
                                )
                                .children(|ui| {
                                    if !label.is_empty() {
                                        ui.text(*label)
                                            .text_size(9.5)
                                            .text_color(f.text_tertiary);
                                    }
                                });
                            }
                        });
                        ui.row().gap(5).children(|ui| {
                        for col in 0..12usize {
                            ui.column().gap(5).children(|ui| {
                                for row in 0..7usize {
                                    let idx = col * 7 + row;
                                    let cnt = days_84.get(idx).map_or(0, |(_, c)| *c);
                                    let was_hov = prev_hov == Some(idx);
                                    let hov_t = ui.animate_with(
                                        ("heat_cell_t", idx),
                                        if was_hov { 1.0 } else { 0.0 },
                                        fui::motion_snappy(),
                                    );

                                    let base_color = if cnt == 0 {
                                        f.bg_track
                                    } else if cnt < 10 {
                                        f.bg_track.mix(f.accent, 0.34)
                                    } else if cnt < 25 {
                                        f.bg_track.mix(f.accent, 0.58)
                                    } else if cnt < 50 {
                                        f.bg_track.mix(f.accent, 0.80)
                                    } else {
                                        f.accent
                                    };
                                    let fill = if cnt == 0 {
                                        base_color.mix(f.text_primary, 0.14 * hov_t)
                                    } else {
                                        base_color
                                    };

                                    let mut st = Style::default()
                                        .size(16, 16)
                                        .rounded(3.5)
                                        .bg(fill);
                                    if hov_t > 0.02 {
                                        st = st.border(1.5, f.accent.alpha(0.75 * hov_t));
                                    }

                                    let (_, resp) =
                                        ui.container(st).children_with_response(|_| {});
                                    if resp.hovered() {
                                        now_hov = Some(idx);
                                        ui.set_cursor(CursorIcon::Pointer);
                                    }
                                }
                            });
                        }
                        });
                    });
                });

            if now_hov != prev_hov {
                ui.local_mut("heat_hov_idx", || None::<usize>, |v| *v = now_hov);
                ui.request_repaint();
            }

            // 底部状态行：随光标实时切换，移出恢复默认提示
            ui.row()
                .w_fill()
                .justify_between()
                .items_center()
                .children(|ui| {
                    if let Some(idx) = now_hov
                        && let Some((date_label, cnt)) = days_84.get(idx)
                    {
                        ui.row().gap(6).items_center().children(|ui| {
                            let dot_col = if *cnt > 0 { f.accent } else { f.text_tertiary };
                            ui.container(Style::default().size(6, 6).rounded(99).bg(dot_col));
                            ui.text(format_args!("{date_label} · 互动 {cnt} 次"))
                                .text_size(11.5)
                                .mono()
                                .font_weight(FontWeight(550))
                                .text_color(f.text_primary);
                        });
                    } else {
                        ui.text("悬停方块查看当日记录")
                            .text_size(11)
                            .text_color(f.text_tertiary);
                    }

                    ui.row().gap(4).items_center().children(|ui| {
                        ui.text("少").text_size(10.5).text_color(f.text_tertiary);
                        for mix_amt in [0.0_f32, 0.34, 0.58, 0.80, 1.0] {
                            let c: Color = if mix_amt < 0.05 {
                                f.bg_track
                            } else {
                                f.bg_track.mix(f.accent, mix_amt)
                            };
                            let st = if mix_amt < 0.05 {
                                Style::default()
                                    .size(11, 11)
                                    .rounded(3)
                                    .bg(c)
                                    .border(1.0, f.border_strong)
                            } else {
                                Style::default().size(11, 11).rounded(3).bg(c)
                            };
                            ui.container(st);
                        }
                        ui.text("多").text_size(10.5).text_color(f.text_tertiary);
                    });
                });
        },
    );
}
