//! 词库总览与生词本管理（Lexicon & Notebook）：检索表格、词条详情、新增/批量导入与本地导出。

use cpui::{FontWeight, IconName, Key, Shortcut, SortDirection, TableColumn, Style, Ui};

use crate::app::WordbankApp;
use crate::fui::{self, FuiTokens};
use crate::models::{DeckLevel, MasteryStage, WordEntry};
use crate::srs::word_matches_deck_filter;
use crate::storage::{export_words_csv, parse_batch_import, relative_display_path};
use crate::tts;
use crate::views::DECK_FILTER_OPTIONS;

pub fn show(app: &mut WordbankApp, ui: &mut Ui<'_>) {
    let f = FuiTokens::of(ui);

    // 筛选与排序匹配词条索引
    let query = app.lexicon_query.trim().to_lowercase();
    let mut filtered_indices: Vec<usize> = app
        .words
        .iter()
        .enumerate()
        .filter(|(_, w)| {
            if !word_matches_deck_filter(w, app.lexicon_deck_filter, &app.state.records) {
                return false;
            }
            if app.lexicon_stage_filter > 0 {
                let stage = app
                    .state
                    .records
                    .get(&w.id)
                    .map_or(MasteryStage::New, |r| r.stage());
                let keep = match app.lexicon_stage_filter {
                    1 => stage == MasteryStage::New,
                    2 => matches!(stage, MasteryStage::Learning | MasteryStage::Reviewing),
                    3 => stage == MasteryStage::Mastered,
                    _ => true,
                };
                if !keep {
                    return false;
                }
            }
            if query.is_empty() {
                true
            } else {
                w.word.to_lowercase().contains(&query)
                    || w.meaning_zh.to_lowercase().contains(&query)
                    || w.morphology.to_lowercase().contains(&query)
                    || w.topic.to_lowercase().contains(&query)
            }
        })
        .map(|(i, _)| i)
        .collect();

    if let Some(sort) = app.lexicon_sort {
        match sort.column {
            1 => filtered_indices.sort_by_key(|&i| app.words[i].deck.short_label()),
            2 => filtered_indices.sort_by_key(|&i| {
                let rec = app.state.records.get(&app.words[i].id);
                let st = rec.map_or(MasteryStage::New, |r| r.stage()) as u8;
                let lapses = rec.map_or(0, |r| r.lapses);
                (st, lapses)
            }),
            _ => filtered_indices.sort_by(|&a, &b| {
                app.words[a]
                    .word
                    .to_lowercase()
                    .cmp(&app.words[b].word.to_lowercase())
            }),
        }
        if sort.direction == SortDirection::Descending {
            filtered_indices.reverse();
        }
    }

    if let Some(sel_id) = &app.selected_lexicon_word_id {
        app.lexicon_selected_row = filtered_indices
            .iter()
            .position(|&idx| &app.words[idx].id == sel_id);
    } else if !filtered_indices.is_empty() {
        app.lexicon_selected_row = Some(0);
        app.selected_lexicon_word_id = Some(app.words[filtered_indices[0]].id.clone());
    }

    // 键盘 ↑ / ↓ 快速切换词条，V 朗读当前选中词
    if !filtered_indices.is_empty() {
        let cur = app.lexicon_selected_row.unwrap_or(0);
        if ui.key_pressed(Key::Down) && cur + 1 < filtered_indices.len() {
            let next = cur + 1;
            app.lexicon_selected_row = Some(next);
            app.selected_lexicon_word_id = Some(app.words[filtered_indices[next]].id.clone());
        } else if ui.key_pressed(Key::Up) && cur > 0 {
            let prev = cur - 1;
            app.lexicon_selected_row = Some(prev);
            app.selected_lexicon_word_id = Some(app.words[filtered_indices[prev]].id.clone());
        } else if ui.shortcut_pressed(Shortcut::new('v'))
            && let Some(&w_idx) = filtered_indices.get(cur)
        {
            tts::speak(&app.words[w_idx].word);
        }
    }

    let narrow = ui.available_width() < 880.0;
    let page_px = if narrow { 20 } else { 28 };
    let search_w = if narrow { 156 } else { 220 };
    let deck_w = if narrow { 148 } else { 184 };
    let detail_w = if narrow { 286 } else { 336 };
    let split_gap = if narrow { 14 } else { 20 };

    ui.column()
        .fill()
        .px(page_px)
        .pt(14)
        .pb(16)
        .gap(12)
        .children(|ui| {
            // 顶部统一检索与操作条（窄屏收紧控件宽度，保持单行不折行）
            ui.row()
                .w_fill()
                .justify_between()
                .items_center()
                .flex_wrap()
                .gap(8)
                .children(|ui| {
                    ui.row()
                        .gap(if narrow { 6 } else { 8 })
                        .items_center()
                        .flex_wrap()
                        .children(|ui| {
                            ui.text_input(&mut app.lexicon_query)
                                .placeholder("搜索单词、释义或词根…")
                                .icon(IconName::Search)
                                .clearable()
                                .w(search_w);
                            ui.select(&mut app.lexicon_deck_filter, &DECK_FILTER_OPTIONS)
                                .w(deck_w);
                        ui.segmented(&mut app.lexicon_stage_filter)
                            .small()
                            .children(|g| {
                                g.item(0, "全部");
                                g.item(1, "未学");
                                g.item(2, "学习中");
                                g.item(3, "已掌握");
                            });
                        ui.text(format_args!("{} 词", filtered_indices.len()))
                            .text_size(11)
                            .mono()
                            .text_color(f.text_tertiary);
                    });

                ui.row().gap(4).items_center().children(|ui| {
                    if ui
                        .button("新增")
                        .icon(IconName::Plus)
                        .primary()
                        .small()
                        .clicked()
                    {
                        app.open_new_custom_word();
                        ui.open_dialog("add_word_dialog");
                    }
                    if ui
                        .button("导入")
                        .icon(IconName::Upload)
                        .ghost()
                        .small()
                        .clicked()
                    {
                        ui.open_dialog("batch_import_dialog");
                    }
                    if ui
                        .button("导出")
                        .icon(IconName::Download)
                        .ghost()
                        .small()
                        .clicked()
                    {
                        export_csv(app, &filtered_indices, ui);
                    }
                });
            });

        // 左右分栏：左侧精简 4 列词表（窄屏自适应收紧固定列宽，确保核心释义可读），右侧微升层详情卡
        ui.row().fill().gap(split_gap).items_stretch().children(|ui| {
            ui.column().fill().pb(4).children(|ui| {
                let columns = [
                    TableColumn::new("单词").w(if narrow { 116 } else { 140 }).sortable(),
                    TableColumn::new("等级").w(if narrow { 56 } else { 66 }).sortable(),
                    TableColumn::new("状态").w(if narrow { 74 } else { 92 }).sortable(),
                    TableColumn::new("核心释义"),
                ];

                let prev_row = app.lexicon_selected_row;
                let table_resp = ui
                    .table(&columns, filtered_indices.len())
                    .h_fill()
                    .selected(&mut app.lexicon_selected_row)
                    .sort(&mut app.lexicon_sort)
                    .show(|row, i| {
                        let w = &app.words[filtered_indices[i]];
                        let rec = app.state.records.get(&w.id);
                        let starred = rec.is_some_and(|r| r.starred);
                        let stage = rec.map_or(MasteryStage::New, |r| r.stage());
                        let lapses = rec.map_or(0, |r| r.lapses);

                        if starred {
                            row.text(format_args!("★ {}", w.word)).font_semibold();
                        } else {
                            row.text(&w.word).font_medium();
                        }
                        row.text(w.deck.short_label()).muted();
                        if lapses > 0 {
                            row.text(format_args!("{} · 错{}", stage.label(), lapses));
                        } else {
                            row.text(stage.label()).muted();
                        }
                        row.text(&w.meaning_zh).truncate();
                    });

                if table_resp.sort_changed() {
                    app.lexicon_selected_row = None;
                } else if app.lexicon_selected_row != prev_row
                    && let Some(r_idx) = app.lexicon_selected_row
                    && let Some(&w_idx) = filtered_indices.get(r_idx)
                {
                    app.selected_lexicon_word_id = Some(app.words[w_idx].id.clone());
                }
            });

            // 右侧词条详情（上方可滚动内容 + 底部常驻主操作坞，避免核心按钮被滚动截断）
            ui.container(
                Style::column()
                    .w(detail_w)
                    .h_fill()
                    .bg(f.bg_card)
                    .rounded(f.radius_surface)
                    .overflow_hidden(),
            )
            .children(|ui| {
                let selected_word = app
                    .selected_lexicon_word_id
                    .as_ref()
                    .and_then(|id| app.words.iter().find(|w| &w.id == id))
                    .cloned();

                let Some(word) = selected_word else {
                    ui.column()
                        .fill()
                        .justify_center()
                        .items_center()
                        .children(|ui| {
                            ui.empty("点击左侧任意单词查看解析")
                                .icon(IconName::WholeWord);
                        });
                    return;
                };

                let rec = app.state.records.get(&word.id).cloned().unwrap_or_default();

                ui.scroll().fill().px(18).pt(16).pb(16).gap(10).children(|ui| {

                    ui.row()
                        .w_fill()
                        .justify_between()
                        .items_center()
                        .gap(6)
                        .children(|ui| {
                            ui.text(format_args!(
                                "{} · {} · {}",
                                word.deck.short_label(),
                                word.topic,
                                rec.stage().label()
                            ))
                            .text_size(11.5)
                            .text_color(f.text_tertiary);

                            let star_btn = ui
                                .button(if rec.starred { "已收藏" } else { "收藏" })
                                .icon(IconName::Star)
                                .ghost()
                                .small();
                            if star_btn.clicked() {
                                app.toggle_star(&word.id);
                            }
                        });

                    ui.column().gap(4).children(|ui| {
                        ui.text(&word.word)
                            .text_size(28)
                            .font_weight(FontWeight(650))
                            .text_color(f.text_primary)
                            .selectable();
                        ui.row().gap(4).items_center().children(|ui| {
                            ui.text(&word.phonetic)
                                .text_size(13)
                                .mono()
                                .text_color(f.text_tertiary)
                                .selectable();
                            if fui::icon_action_btn(
                                ui,
                                "lex_speak",
                                IconName::VolumeHigh,
                                "朗读发音 (V)",
                                false,
                            ) {
                                tts::speak(&word.word);
                            }
                        });
                        ui.text(&word.meaning_zh)
                            .text_size(15)
                            .font_weight(FontWeight(550))
                            .text_color(f.text_primary)
                            .selectable();
                        ui.text(&word.meaning_en)
                            .text_size(12)
                            .text_color(f.text_tertiary)
                            .selectable();
                    });

                    fui::hairline_h(ui);

                    detail_block(ui, "词根词缀与助记", &word.morphology, f.text_primary);
                    if !word.collocations.is_empty() {
                        detail_block(ui, "高频真题搭配", &word.collocations, f.text_secondary);
                    }
                    ui.column().gap(4).children(|ui| {
                        ui.text("真题双语例句")
                            .text_size(11)
                            .mono()
                            .text_color(f.text_tertiary);
                        ui.text(&word.example_en)
                            .text_size(12)
                            .text_color(f.text_primary)
                            .selectable();
                        ui.text(&word.example_zh)
                            .text_size(12)
                            .text_color(f.text_secondary)
                            .selectable();
                    });
                    if !word.confusables.is_empty() {
                        detail_block(ui, "近义与易混辨析", &word.confusables, f.text_secondary);
                    }

                    fui::hairline_h(ui);

                    ui.column()
                        .w_fill()
                        .p(12)
                        .gap(4)
                        .rounded(f.radius_row)
                        .bg(f.bg_secondary)
                        .children(|ui| {
                            ui.text("SM-2 记忆追踪参数")
                                .text_size(11)
                                .mono()
                                .text_color(f.text_tertiary);
                            ui.text(format_args!(
                                "累计复习 {} 次 · 错误 {} 次 · 当前间隔 {} 天",
                                rec.total_reviews, rec.lapses, rec.interval_days
                            ))
                            .text_size(11.5)
                            .text_color(f.text_secondary);
                            ui.text(format_args!(
                                "难度因子 EF {:.2} · 下次复习 {}",
                                rec.ease_factor,
                                if rec.due_date.is_empty() {
                                    "尚未排期"
                                } else {
                                    &rec.due_date
                                }
                            ))
                            .text_size(11.5)
                            .mono()
                            .text_color(f.text_tertiary);
                        });

                    let mut note_buf = rec.user_note.clone();
                    ui.column().w_fill().gap(4).children(|ui| {
                        ui.text("个人助记笔记")
                            .text_size(11)
                            .mono()
                            .text_color(f.text_tertiary);
                        if ui
                            .textarea(&mut note_buf)
                            .placeholder("记录专属联想、课堂笔记或真题出处…")
                            .changed()
                        {
                            app.update_user_note(&word.id, note_buf);
                        }
                    });
                });

                fui::hairline_h(ui);

                // 底部常驻主操作坞（不随正文滚出视口）
                ui.row()
                    .w_fill()
                    .px(16)
                    .py(10)
                    .gap(6)
                    .flex_wrap()
                    .items_center()
                    .children(|ui| {
                        if ui
                            .button("立即背诵")
                            .icon(IconName::Layers)
                            .primary()
                            .small()
                            .clicked()
                        {
                            app.jump_to_flashcard_word(&word.id);
                        }
                        if ui
                            .button("复制词卡")
                            .icon(IconName::Copy)
                            .outline()
                            .small()
                            .clicked()
                        {
                            ui.copy_text(format!(
                                "{} {}\n{}\n例句：{}\n{}",
                                word.word,
                                word.phonetic,
                                word.meaning_zh,
                                word.example_en,
                                word.example_zh
                            ));
                            ui.toast("已复制完整词卡");
                        }
                        if rec.total_reviews > 0
                            && ui
                                .button("重置进度")
                                .icon(IconName::RotateCcw)
                                .ghost()
                                .small()
                                .clicked()
                        {
                            app.reset_single_word_progress(&word.id);
                            ui.toast("已重置该单词的记忆曲线");
                        }
                        if word.deck == DeckLevel::Custom {
                            if ui
                                .button("编辑")
                                .icon(IconName::Edit)
                                .ghost()
                                .small()
                                .clicked()
                            {
                                app.open_edit_custom_word(&word.id);
                                ui.open_dialog("add_word_dialog");
                            }
                            if ui
                                .button("删除")
                                .icon(IconName::Trash)
                                .danger()
                                .small()
                                .clicked()
                            {
                                app.delete_custom_word(&word.id);
                                ui.toast("已移除该自定义词条");
                            }
                        }
                    });
            });
        });
    });

    // 新增/编辑词条弹窗
    let dlg_title = if app.editing_custom_word_id.is_some() {
        "编辑自定义词条"
    } else {
        "新增自定义大学英语词条"
    };
    ui.dialog("add_word_dialog")
        .title(dlg_title)
        .children(|ui| {
            ui.field("英文单词").required().children(|ui| {
                ui.text_input(&mut app.new_word_form.word)
                    .placeholder("如 resilience");
            });
            ui.field("音标").children(|ui| {
                ui.text_input(&mut app.new_word_form.phonetic)
                    .placeholder("如 /rɪˈzɪliəns/");
            });
            ui.field("词性与中文释义").required().children(|ui| {
                ui.text_input(&mut app.new_word_form.meaning_zh)
                    .placeholder("如 n. 韧性；恢复力");
            });
            ui.field("词根词缀 / 助记").children(|ui| {
                ui.text_input(&mut app.new_word_form.morphology)
                    .placeholder("选填：词根拆解或联想记忆法");
            });
            ui.field("真题英文例句").children(|ui| {
                ui.text_input(&mut app.new_word_form.example_en)
                    .placeholder("选填：完整英文例句（支持语境挖空）");
            });
            ui.field("例句中文翻译").children(|ui| {
                ui.text_input(&mut app.new_word_form.example_zh)
                    .placeholder("选填：中文译文");
            });

            ui.row().w_fill().justify_end().gap(8).children(|ui| {
                if ui.button("取消").outline().clicked() {
                    ui.close_dialog("add_word_dialog");
                }
                if ui.button("保存至本地词库").primary().clicked() {
                    match app.submit_new_custom_word() {
                        Ok(added) => {
                            ui.close_dialog("add_word_dialog");
                            ui.toast(format_args!(
                                "已保存词条 \"{added}\" 至 ./data/custom_words.json"
                            ))
                            .success();
                        }
                        Err(msg) => {
                            ui.toast(msg).danger();
                        }
                    }
                }
            });
        });

    // 批量导入弹窗
    ui.dialog("batch_import_dialog")
        .title("批量粘贴导入扩展词单")
        .children(|ui| {
            ui.text("每行一条，支持竖线 | 、Tab 或逗号 , 分隔（兼容常见词表导出格式）：")
                .text_size(12)
                .font_weight(FontWeight(500));
            ui.text("格式1：单词 | 音标 | 中文释义 | 英文例句 | 例句翻译\n格式2：单词 | 中文释义")
                .text_size(11)
                .mono()
                .muted();
            ui.text_input(&mut app.batch_import_text)
                .multiline(6)
                .placeholder("tenacious | /təˈneɪʃəs/ | adj. 坚韧不拔的 | She is a tenacious researcher. | 她是一位坚韧的研究者。\neloquent | adj. 雄辩的，有说服力的")
                .w_fill();

            ui.row().w_fill().justify_end().gap(8).children(|ui| {
                if ui.button("取消").outline().clicked() {
                    ui.close_dialog("batch_import_dialog");
                }
                if ui.button("解析并导入").primary().clicked() {
                    let parsed = parse_batch_import(&app.batch_import_text);
                    if parsed.is_empty() {
                        ui.toast("未解析到有效词条，请检查是否包含 | 或 Tab 分隔符")
                            .warning();
                    } else {
                        let count = app.import_custom_words(parsed);
                        app.batch_import_text.clear();
                        ui.close_dialog("batch_import_dialog");
                        ui.toast(format_args!(
                            "成功导入/更新 {count} 个词条至 ./data/custom_words.json"
                        ))
                        .success();
                    }
                }
            });
        });
}

fn detail_block(ui: &mut Ui<'_>, title: &str, content: &str, color: cpui::Color) {
    let f = FuiTokens::of(ui);
    ui.column().gap(4).children(|ui| {
        ui.text(title)
            .text_size(11)
            .mono()
            .text_color(f.text_tertiary);
        ui.text(content)
            .text_size(12)
            .text_color(color)
            .selectable();
    });
}

fn export_csv(app: &WordbankApp, filtered_indices: &[usize], ui: &mut Ui<'_>) {
    let refs: Vec<&WordEntry> = filtered_indices.iter().map(|&i| &app.words[i]).collect();
    match export_words_csv("vocab_export", &refs, &app.state.records) {
        Ok(path) => {
            ui.toast(format_args!("已导出至 {}", relative_display_path(&path)))
                .success();
        }
        Err(e) => {
            ui.toast(format_args!("导出失败：{e}")).danger();
        }
    }
}
