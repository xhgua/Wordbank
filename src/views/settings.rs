//! 极简设置与 `./data/` 纯本地数据管理（Settings）。

use cpui::{Appearance, Color, CursorIcon, FontWeight, IconName, Rect, Response, Ui, Widget};

use crate::app::{ACCENT_PALETTE, WordbankApp};
use crate::fui::{self, FuiTokens, FuiTone};
use crate::storage::{
    custom_words_path, data_dir, export_backup_snapshot, relative_display_path, user_state_path,
};

const SWATCH_SIDE: f32 = 30.0;

struct ColorSwatch {
    color: Color,
    border: Color,
    selected: bool,
}

impl Widget for ColorSwatch {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let resp = ui.canvas(SWATCH_SIDE, SWATCH_SIDE).paint(|p| {
            let st = p.response();
            let inset = match (st.pressed(), st.hovered()) {
                (true, _) => 7.0,
                (false, true) => 4.0,
                (false, false) => 5.0,
            };
            let side = SWATCH_SIDE - 2.0 * inset;
            p.rounded(Rect::new(inset, inset, side, side), side * 0.5, self.color);
            p.circle(
                (SWATCH_SIDE * 0.5, SWATCH_SIDE * 0.5),
                side * 0.5,
                1.0,
                self.border,
            );
            if self.selected {
                let ring = p.theme().foreground;
                p.circle(
                    (SWATCH_SIDE * 0.5, SWATCH_SIDE * 0.5),
                    SWATCH_SIDE * 0.5 - 1.2,
                    1.6,
                    ring,
                );
            }
        });
        if resp.hovered() {
            ui.set_cursor(CursorIcon::Pointer);
        }
        resp
    }
}

const APPEARANCE_OPTS: [(usize, &str); 3] = [(0, "跟随系统"), (1, "明亮"), (2, "暗夜")];

pub fn show(app: &mut WordbankApp, ui: &mut Ui<'_>) {
    let mut need_retheme = false;
    let mut need_save = false;
    let f = FuiTokens::of(ui);

    ui.scroll().fill().children(|ui| {
        ui.column().w_fill().px(28).py(14).children(|ui| {
            fui::centered_stage(ui, 800.0, |ui| {
                ui.column().w_fill().gap(12).children(|ui| {
                    // 1. 学习计划
            let goal_badge = format!(
                "新学 {} · 复习 {}",
                app.state.settings.daily_new_goal, app.state.settings.daily_review_limit
            );
            fui::divided_card(
                ui,
                "每日学习计划",
                None,
                |ui| {
                    fui::badge(ui, &goal_badge, FuiTone::Accent);
                },
                |ui| {
                    ui.column().w_fill().gap(10).children(|ui| {
                        ui.column().w_fill().gap(6).children(|ui| {
                            ui.row()
                                .w_fill()
                                .justify_between()
                                .items_center()
                                .children(|ui| {
                                    ui.text("每日新学目标")
                                        .text_size(13)
                                        .font_weight(FontWeight(500))
                                        .text_color(f.text_primary);
                                    ui.text(format_args!(
                                        "{} 词 / 天",
                                        app.state.settings.daily_new_goal
                                    ))
                                    .text_size(12)
                                    .mono()
                                    .font_weight(FontWeight(600))
                                    .text_color(f.accent_text);
                                });
                            let mut new_goal = f64::from(app.state.settings.daily_new_goal);
                            if ui.slider(&mut new_goal, 5.0..=100.0).step(5.0).changed() {
                                app.state.settings.daily_new_goal = new_goal as u32;
                                app.rebuild_flashcard_queue();
                                need_save = true;
                            }
                        });

                        ui.column().w_fill().gap(6).children(|ui| {
                            ui.row()
                                .w_fill()
                                .justify_between()
                                .items_center()
                                .children(|ui| {
                                    ui.text("每日复习上限")
                                        .text_size(13)
                                        .font_weight(FontWeight(500))
                                        .text_color(f.text_primary);
                                    ui.text(format_args!(
                                        "{} 词 / 天",
                                        app.state.settings.daily_review_limit
                                    ))
                                    .text_size(12)
                                    .mono()
                                    .font_weight(FontWeight(600))
                                    .text_color(f.text_primary);
                                });
                            let mut rev_limit = f64::from(app.state.settings.daily_review_limit);
                            if ui
                                .slider(&mut rev_limit, 20.0..=200.0)
                                .step(10.0)
                                .changed()
                            {
                                app.state.settings.daily_review_limit = rev_limit as u32;
                                app.rebuild_flashcard_queue();
                                need_save = true;
                            }
                        });

                        fui::hairline_h(ui);

                        if ui
                            .switch(
                                &mut app.state.settings.show_phonetic_on_front,
                                "背词卡片正面显示音标",
                            )
                            .changed()
                        {
                            need_save = true;
                        }
                        if ui
                            .switch(
                                &mut app.state.settings.auto_speak,
                                "切词与翻面时自动离线朗读发音",
                            )
                            .changed()
                        {
                            need_save = true;
                        }
                    });
                },
            );

            // 2. 外观主题
            let accent_name = ACCENT_PALETTE
                .get(app.state.settings.accent_index)
                .map_or("Fragments Indigo", |p| p.1)
                .to_string();
            fui::divided_card(
                ui,
                "外观主题",
                None,
                |ui| {
                    fui::badge(ui, &accent_name, FuiTone::Neutral);
                },
                |ui| {
                    ui.row()
                        .w_fill()
                        .justify_between()
                        .items_center()
                        .flex_wrap()
                        .gap(16)
                        .children(|ui| {
                            ui.column().w(220).gap(6).children(|ui| {
                                ui.text("明暗模式")
                                    .text_size(11.5)
                                    .text_color(f.text_tertiary);
                                if ui
                                    .select(
                                        &mut app.state.settings.appearance_index,
                                        &APPEARANCE_OPTS,
                                    )
                                    .w_fill()
                                    .changed()
                                {
                                    let ap = match app.state.settings.appearance_index {
                                        1 => Appearance::Light,
                                        2 => Appearance::Dark,
                                        _ => Appearance::System,
                                    };
                                    ui.set_appearance(ap);
                                    need_save = true;
                                }
                            });

                            ui.column().gap(6).children(|ui| {
                                ui.text("强调色").text_size(11.5).text_color(f.text_tertiary);
                                ui.row().gap(8).items_center().flex_wrap().children(|ui| {
                                    for (idx, &(hex, name)) in ACCENT_PALETTE.iter().enumerate() {
                                        let swatch_hex = if f.is_dark && idx == 1 {
                                            0xd6d1c7
                                        } else {
                                            hex
                                        };
                                        let sw = ColorSwatch {
                                            color: Color::hex(swatch_hex),
                                            border: f.border_strong,
                                            selected: app.state.settings.accent_index == idx,
                                        };
                                        if ui.add(sw).tooltip(name).clicked() {
                                            app.state.settings.accent_index = idx;
                                            need_retheme = true;
                                            need_save = true;
                                        }
                                    }
                                });
                            });
                        });
                },
            );

            // 3. 本地数据
            fui::divided_card(
                ui,
                "本地数据",
                Some("所有进度、生词与自定义词条均保存在项目 ./data/ 目录中。"),
                |ui| {
                    fui::dot_badge(ui, "./data", FuiTone::Success);
                },
                |ui| {
                    fui::wash_panel(ui, 12.0, |ui| {
                        path_line(ui, "数据目录", &relative_display_path(&data_dir()), &f);
                        path_line(
                            ui,
                            "学习进度",
                            &relative_display_path(&user_state_path()),
                            &f,
                        );
                        path_line(
                            ui,
                            "自定义词",
                            &relative_display_path(&custom_words_path()),
                            &f,
                        );
                    });

                    ui.row().gap(8).flex_wrap().children(|ui| {
                        if ui
                            .button("生成备份快照")
                            .icon(IconName::Save)
                            .primary()
                            .small()
                            .clicked()
                        {
                            match export_backup_snapshot(&app.state, &app.custom_words) {
                                Ok(path) => {
                                    ui.toast(format_args!(
                                        "已备份至 {}",
                                        relative_display_path(&path)
                                    ))
                                    .success();
                                }
                                Err(e) => {
                                    ui.toast(format_args!("备份失败：{e}")).danger();
                                }
                            }
                        }
                        if ui
                            .button("重置学习进度…")
                            .icon(IconName::Trash)
                            .danger()
                            .small()
                            .clicked()
                        {
                            ui.open_dialog("confirm_reset_all");
                        }
                    });
                },
            );
                });
            });
        });
    });

    let reset_dlg = ui
        .alert_dialog(
            "confirm_reset_all",
            "确认清空所有单词的学习记录与打卡历史吗？",
        )
        .description("将重置 SM-2 复习进度与打卡统计，自定义词条不会被删除。")
        .cancel("取消")
        .confirm("确认重置")
        .danger();

    if reset_dlg.confirmed() {
        app.reset_all_learning_progress();
        ui.toast("已重置学习进度").warning();
    }

    if need_retheme {
        let (light, dark) = app.build_themes();
        ui.set_themes(light, dark);
    }
    if need_save {
        app.save_state_quiet();
    }
}

fn path_line(ui: &mut Ui<'_>, label: &str, path: &str, f: &FuiTokens) {
    ui.row()
        .w_fill()
        .justify_between()
        .items_center()
        .children(|ui| {
            ui.text(label).text_size(11.5).text_color(f.text_secondary);
            ui.text(path)
                .text_size(11.5)
                .mono()
                .text_color(f.text_primary);
        });
}
