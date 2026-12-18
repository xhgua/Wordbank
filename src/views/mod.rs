//! 视图子模块导出与词书/掌握阶段到 Fragments 语义色的映射。

pub mod dashboard;
pub mod flashcard;
pub mod lexicon_view;
pub mod practice;
pub mod settings;

use crate::fui::FuiTone;
use crate::models::{DeckLevel, MasteryStage};

pub const DECK_FILTER_OPTIONS: [(usize, &str); 9] = [
    (0, "全部词库"),
    (1, "CET-4 四级核心"),
    (2, "CET-6 六级进阶"),
    (3, "学术/考研高频"),
    (7, "新工科大学英语 Unit1"),
    (8, "新工科大学英语 Unit2"),
    (4, "生词本 (星标收藏)"),
    (5, "高频错词攻坚"),
    (6, "自定义扩展词库"),
];

pub fn deck_fui_tone(deck: DeckLevel) -> FuiTone {
    match deck {
        DeckLevel::Cet4 => FuiTone::Accent,
        DeckLevel::Cet6 => FuiTone::Warning,
        DeckLevel::Academic => FuiTone::Success,
        DeckLevel::NewEngUnit1 | DeckLevel::NewEngUnit2 => FuiTone::Accent,
        DeckLevel::Custom => FuiTone::Neutral,
    }
}

pub fn stage_fui_tone(stage: MasteryStage) -> FuiTone {
    match stage {
        MasteryStage::New => FuiTone::Neutral,
        MasteryStage::Learning => FuiTone::Warning,
        MasteryStage::Reviewing => FuiTone::Accent,
        MasteryStage::Mastered => FuiTone::Success,
    }
}
