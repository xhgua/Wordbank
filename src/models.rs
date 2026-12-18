//! 核心数据模型：词条、SM-2 记忆记录、每日统计、学习设置与阅读写作素材。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// 词书/考试等级分类
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DeckLevel {
    #[default]
    Cet4,
    Cet6,
    Academic,
    NewEngUnit1,
    NewEngUnit2,
    NewEngUnit3,
    NewEngUnit4,
    NewEngUnit5,
    NewEngUnit6,
    NewEngUnit7,
    NewEngUnit8,
    Custom,
}

impl DeckLevel {
    pub fn short_label(self) -> &'static str {
        match self {
            DeckLevel::Cet4 => "CET-4",
            DeckLevel::Cet6 => "CET-6",
            DeckLevel::Academic => "学术高频",
            DeckLevel::NewEngUnit1 => "新工科 U1",
            DeckLevel::NewEngUnit2 => "新工科 U2",
            DeckLevel::NewEngUnit3 => "新工科 U3",
            DeckLevel::NewEngUnit4 => "新工科 U4",
            DeckLevel::NewEngUnit5 => "新工科 U5",
            DeckLevel::NewEngUnit6 => "新工科 U6",
            DeckLevel::NewEngUnit7 => "新工科 U7",
            DeckLevel::NewEngUnit8 => "新工科 U8",
            DeckLevel::Custom => "自定义",
        }
    }
}

/// 单词结构体（内置词条与自定义词条通用）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordEntry {
    /// 唯一标识（通常为小写单词文本）
    pub id: String,
    /// 单词拼写
    pub word: String,
    /// 音标（如 `/əˈbændən/`）
    pub phonetic: String,
    /// 词性与中文核心释义
    pub meaning_zh: String,
    /// 英文释义（培养英文语感）
    pub meaning_en: String,
    /// 词根词缀与巧记助记
    pub morphology: String,
    /// 真题高频搭配（以 ` · ` 或分号分隔）
    pub collocations: String,
    /// 真题语境英文例句
    pub example_en: String,
    /// 例句中文译文
    pub example_zh: String,
    /// 近义词 / 易混词提示
    pub confusables: String,
    /// 所属词书等级
    pub deck: DeckLevel,
    /// 主题分类标签（如 "科技与创新"、"社会与文化"）
    pub topic: String,
}

impl WordEntry {
    /// 将例句中的目标单词或词组（含常见词尾变形及括号缩写）挖空，用于语境猜词与完形拼写训练
    pub fn blanked_example(&self) -> String {
        // 去掉类似 "artificial intelligence (AI)" 中的括号缩写部分，提取核心词/词组
        let base_word = self
            .word
            .split('(')
            .next()
            .unwrap_or(&self.word)
            .trim();
        let target = base_word.to_lowercase();

        // 1. 多词词组：按不区分大小写的连续子串挖空（支持末尾复数 s）
        if target.contains(' ') {
            let lower_ex = self.example_en.to_lowercase();
            if let Some(pos) = lower_ex.find(&target) {
                let mut end = pos + target.len();
                let bytes = self.example_en.as_bytes();
                while end < bytes.len() && bytes[end].is_ascii_alphabetic() {
                    end += 1;
                }
                return format!(
                    "{}______{}",
                    &self.example_en[..pos],
                    &self.example_en[end..]
                );
            }
        }

        // 2. 单词（含连字符复合词）：按词干前缀匹配挖空
        let stem = if target.len() > 4 && (target.ends_with('e') || target.ends_with('y')) {
            &target[..target.len() - 1]
        } else {
            target.as_str()
        };

        self.example_en
            .split_whitespace()
            .map(|token| {
                let clean: String = token
                    .chars()
                    .filter(|c| c.is_alphabetic() || *c == '-')
                    .collect::<String>()
                    .to_lowercase();
                if clean == target
                    || (target.starts_with('-') && clean.ends_with(&target))
                    || (stem.len() >= 4 && clean.starts_with(stem) && clean.len() <= stem.len() + 4)
                {
                    let prefix_punct: String = token
                        .chars()
                        .take_while(|c| !c.is_alphabetic())
                        .collect();
                    let suffix_punct: String = token
                        .chars()
                        .rev()
                        .take_while(|c| !c.is_alphabetic())
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect();
                    format!("{prefix_punct}______{suffix_punct}")
                } else {
                    token.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// 单词掌握阶段
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MasteryStage {
    #[default]
    New,
    Learning,
    Reviewing,
    Mastered,
}

impl MasteryStage {
    pub fn label(self) -> &'static str {
        match self {
            MasteryStage::New => "未学习",
            MasteryStage::Learning => "初识学习",
            MasteryStage::Reviewing => "巩固复习",
            MasteryStage::Mastered => "已掌握",
        }
    }
}

/// 背词自评等级（对应快捷键 1 / 2 / 3 / 4）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyRating {
    /// 1 - 完全忘记 / 答错
    Again,
    /// 2 - 印象模糊 / 较难
    Hard,
    /// 3 - 认识 / 正常掌握
    Good,
    /// 4 - 非常熟悉 / 秒答
    Easy,
}

/// 单个词条的间隔重复（SM-2）与个人学习记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SrsRecord {
    /// 连续正确复习次数
    pub repetitions: u32,
    /// 当前复习间隔（天）
    pub interval_days: u32,
    /// 难度系数（默认 2.5，最低 1.3）
    pub ease_factor: f32,
    /// 下次待复习日期（YYYY-MM-DD）
    pub due_date: String,
    /// 最近一次学习日期（YYYY-MM-DD）
    pub last_studied: Option<String>,
    /// 累计学习次数
    pub total_reviews: u32,
    /// 累计遗忘/答错次数
    pub lapses: u32,
    /// 是否加入生词本（收藏星标）
    pub starred: bool,
    /// 个人助记笔记
    pub user_note: String,
}

impl Default for SrsRecord {
    fn default() -> Self {
        Self {
            repetitions: 0,
            interval_days: 0,
            ease_factor: 2.5,
            due_date: String::new(),
            last_studied: None,
            total_reviews: 0,
            lapses: 0,
            starred: false,
            user_note: String::new(),
        }
    }
}

impl SrsRecord {
    pub fn stage(&self) -> MasteryStage {
        if self.total_reviews == 0 {
            MasteryStage::New
        } else if self.repetitions <= 1 || self.interval_days < 3 {
            MasteryStage::Learning
        } else if self.interval_days < 14 {
            MasteryStage::Reviewing
        } else {
            MasteryStage::Mastered
        }
    }

    pub fn is_due(&self, today: &str) -> bool {
        self.total_reviews > 0 && !self.due_date.is_empty() && self.due_date.as_str() <= today
    }
}

/// 每日学习打卡统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DailyStat {
    /// 当日新学单词数
    pub new_learned: u32,
    /// 当日复习单词人次
    pub reviewed: u32,
    /// 当日特训答题数
    pub practice_count: u32,
    /// 当日特训正确数
    pub practice_correct: u32,
}

impl DailyStat {
    pub fn total_activity(&self) -> u32 {
        self.new_learned + self.reviewed + self.practice_count
    }
}

/// 背词卡片出题方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CardPromptMode {
    #[default]
    EnToZh,
    ZhToEn,
    ContextSentence,
}

/// 界面个性化与学习计划设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    /// 每日新学目标词数
    pub daily_new_goal: u32,
    /// 每日最大复习词数
    pub daily_review_limit: u32,
    /// 当前选择的词书范围：0=全部, 1=CET-4, 2=CET-6, 3=学术高频, 4=生词本, 5=高频错词
    pub active_deck_filter: usize,
    /// 默认背词卡片模式
    pub card_mode: CardPromptMode,
    /// 正面是否显示音标提示
    pub show_phonetic_on_front: bool,
    /// 切词或翻面时自动朗读发音
    #[serde(default)]
    pub auto_speak: bool,
    /// 外观模式：0=跟随系统, 1=浅色, 2=深色
    pub appearance_index: usize,
    /// 旧版 CPUI 中性色索引，仅为兼容历史配置保留；Fragments UI 固定使用暖感纸墨基底
    pub base_color_index: usize,
    /// Fragments UI 品牌强调色预设索引（0..6）
    pub accent_index: usize,
    /// 界面字号（13..=18）
    pub font_size: f64,
    /// 界面表面圆角（6..=16），控件与指示器圆角按 Fragments 比例自动派生
    pub radius: u32,
    /// 紧凑布局开关
    pub compact: bool,
    /// 侧边栏折叠为 56px 图标轨（Fragments AppShell Rail Collapse）
    #[serde(default)]
    pub sidebar_collapsed: bool,
    /// 主题配置版本：0 表示旧版 CPUI 主题，首次加载时迁移到 Fragments UI 的 12px 表面圆角
    #[serde(default)]
    pub theme_revision: u32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            daily_new_goal: 20,
            daily_review_limit: 60,
            active_deck_filter: 0,
            card_mode: CardPromptMode::EnToZh,
            show_phonetic_on_front: true,
            auto_speak: false,
            appearance_index: 0,
            base_color_index: 1, // Slate 书卷蓝灰
            accent_index: 0,     // Fragments Indigo
            font_size: 14.0,
            radius: 12,
            compact: false,
            sidebar_collapsed: false,
            theme_revision: 1,
        }
    }
}

/// 持久化在 `./data/user_state.json` 的完整用户状态
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserState {
    pub settings: AppSettings,
    /// key: word.id -> SrsRecord
    pub records: BTreeMap<String, SrsRecord>,
    /// key: YYYY-MM-DD -> DailyStat
    pub daily_history: BTreeMap<String, DailyStat>,
    /// 写作练笔草稿（保留字段以兼容已有本地存档）
    #[serde(default)]
    pub writing_draft: String,
}
