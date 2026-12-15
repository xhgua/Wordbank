//! 应用主控制器与 `cpui::App` 实现：协调 Fragments UI `AppShell`（可折叠侧轨 + 顶栏 + 主工作区）、SM-2 背词状态、特训出题器与本地持久化。

use std::time::{Duration, Instant};

use cpui::{
    App, Appearance, FontWeight, IconName, Locale, Motion, Rect, Shortcut, Sizing, Sort, Style,
    Theme, Ui, Window,
};
use rand::prelude::{IndexedRandom, SliceRandom};

use crate::fui::{self, FuiTone};
use crate::lexicon::builtin_words;
use crate::models::{DailyStat, DeckLevel, SrsRecord, StudyRating, UserState, WordEntry};
use crate::srs::{
    apply_study_rating, build_study_queue, compute_overview_metrics, today_str,
    word_matches_deck_filter,
};
use crate::storage::{
    export_backup_snapshot, load_custom_words, load_user_state, relative_display_path,
    save_custom_words, save_user_state,
};
use crate::tts;
use crate::views;

/// 6 款 Fragments UI 品牌预设（与 `fui::FUI_BRAND_PRESETS` 一一对应）
pub const ACCENT_PALETTE: [(u32, &str); 6] = [
    (0x3d5ae8, "Fragments Indigo 官方钴蓝"),
    (0x1b1916, "Mono Ink 极简纯墨"),
    (0x0d9488, "Emerald Sage 翡翠青松"),
    (0x6d4aff, "Iris Violet 鸢尾紫"),
    (0xd9480f, "Terracotta 陶土暖橙"),
    (0x475569, "Classic Slate 岩板蓝灰"),
];

/// 左侧主导航页面（聚焦 4 大核心功能 + 设置）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavPage {
    #[default]
    Flashcards,
    Practice,
    Lexicon,
    Dashboard,
    Settings,
}

/// 四选一 / 语境完形题目结构
#[derive(Debug, Clone)]
pub struct ChoiceQuestion {
    pub target_idx: usize,
    pub options: [usize; 4],
    pub correct_pos: usize,
    pub chosen: Option<usize>,
}

/// 背词撤销快照（支持 Ctrl+Z / Backspace 精准回退上一张卡片与 SM-2 记录）
#[derive(Debug, Clone)]
pub struct FlashcardUndo {
    pub word_id: String,
    pub prev_record: Option<SrsRecord>,
    pub today_key: String,
    pub prev_daily: Option<DailyStat>,
    pub prev_queue: Vec<usize>,
    pub prev_completed: usize,
}

/// 新增/编辑自定义词条表单缓存
#[derive(Debug, Clone, Default)]
pub struct NewWordForm {
    pub word: String,
    pub phonetic: String,
    pub meaning_zh: String,
    pub morphology: String,
    pub example_en: String,
    pub example_zh: String,
}

pub struct WordbankApp {
    pub page: NavPage,
    pub locale_initialized: bool,

    /// 内置词库 + 用户自定义词库合并视图
    pub words: Vec<WordEntry>,
    pub custom_words: Vec<WordEntry>,
    pub state: UserState,

    /// 智能背词会话状态
    pub flashcard_queue: Vec<usize>,
    pub flashcard_revealed: bool,
    pub flashcard_revealed_at: Option<Instant>,
    pub flashcard_completed_in_session: usize,
    pub flashcard_note_open: bool,
    pub flashcard_undo: Vec<FlashcardUndo>,

    /// 快速复习状态（词义四选一 / 拼写默写 + 回合制结算）
    pub practice_tab: usize,
    pub practice_combo: u32,
    pub practice_answered: u32,
    pub practice_correct: u32,
    pub practice_round_size: usize,
    pub practice_round_done: usize,
    pub practice_round_correct: usize,
    pub practice_round_wrong_ids: Vec<String>,
    pub practice_round_finished: bool,
    pub practice_focus_pool: Vec<usize>,
    pub quiz_reverse_zh_to_en: bool,
    pub quiz_question: Option<ChoiceQuestion>,
    pub spelling_target_idx: Option<usize>,
    pub spelling_input: String,
    pub spelling_show_hint: bool,
    pub spelling_result: Option<bool>,

    /// 词库与生词本页面状态
    pub lexicon_query: String,
    pub lexicon_deck_filter: usize,
    pub lexicon_stage_filter: usize,
    pub lexicon_selected_row: Option<usize>,
    pub lexicon_sort: Option<Sort>,
    pub selected_lexicon_word_id: Option<String>,
    pub editing_custom_word_id: Option<String>,
    pub new_word_form: NewWordForm,
    pub batch_import_text: String,
}

impl WordbankApp {
    pub fn new() -> Self {
        let state = load_user_state();
        let custom_words = load_custom_words();
        let mut words = builtin_words();
        for cw in &custom_words {
            if let Some(existing) = words.iter_mut().find(|w| w.id == cw.id) {
                *existing = cw.clone();
            } else {
                words.push(cw.clone());
            }
        }

        let first_id = words.first().map(|w| w.id.clone());
        let mut app = Self {
            page: NavPage::Flashcards,
            locale_initialized: false,
            words,
            custom_words,
            state,
            flashcard_queue: Vec::new(),
            flashcard_revealed: false,
            flashcard_revealed_at: None,
            flashcard_completed_in_session: 0,
            flashcard_note_open: false,
            flashcard_undo: Vec::new(),
            practice_tab: 0,
            practice_combo: 0,
            practice_answered: 0,
            practice_correct: 0,
            practice_round_size: 10,
            practice_round_done: 0,
            practice_round_correct: 0,
            practice_round_wrong_ids: Vec::new(),
            practice_round_finished: false,
            practice_focus_pool: Vec::new(),
            quiz_reverse_zh_to_en: false,
            quiz_question: None,
            spelling_target_idx: None,
            spelling_input: String::new(),
            spelling_show_hint: false,
            spelling_result: None,
            lexicon_query: String::new(),
            lexicon_deck_filter: 0,
            lexicon_stage_filter: 0,
            lexicon_selected_row: Some(0),
            lexicon_sort: None,
            selected_lexicon_word_id: first_id,
            editing_custom_word_id: None,
            new_word_form: NewWordForm::default(),
            batch_import_text: String::new(),
        };
        app.rebuild_flashcard_queue();
        app.reset_all_practice_questions();
        app
    }

    /// 根据当前外观配置生成 (Light Theme, Dark Theme)
    pub fn build_themes(&self) -> (Theme, Theme) {
        let s = &self.state.settings;
        let size = (s.font_size as f32).clamp(12.0, 20.0);
        let surface_radius = (s.radius as f32).clamp(4.0, 16.0);
        fui::build_cpui_themes(s.accent_index, size, surface_radius, s.compact)
    }

    pub fn initial_appearance(&self) -> Appearance {
        match self.state.settings.appearance_index {
            1 => Appearance::Light,
            2 => Appearance::Dark,
            _ => Appearance::System,
        }
    }

    pub fn save_state_quiet(&self) {
        let _ = save_user_state(&self.state);
    }

    /// 重建今日智能背词队列
    pub fn rebuild_flashcard_queue(&mut self) {
        let today = today_str();
        self.flashcard_queue = build_study_queue(
            &self.words,
            &self.state,
            self.state.settings.active_deck_filter,
            &today,
        );
        self.flashcard_revealed = false;
        self.flashcard_completed_in_session = 0;
    }

    /// 将指定单词插到背词队列首位并立刻跳转至智能背词页
    pub fn jump_to_flashcard_word(&mut self, word_id: &str) {
        if let Some(idx) = self.words.iter().position(|w| w.id == word_id) {
            if self.flashcard_queue.is_empty() {
                self.rebuild_flashcard_queue();
            }
            self.flashcard_queue.retain(|&i| i != idx);
            self.flashcard_queue.insert(0, idx);
            self.flashcard_revealed = false;
            self.page = NavPage::Flashcards;
        }
    }

    pub fn shuffle_flashcard_queue(&mut self) {
        let mut rng = rand::rng();
        self.flashcard_queue.shuffle(&mut rng);
        self.flashcard_revealed = false;
    }

    /// 完成本轮后主动再加练 N 个词
    pub fn load_bonus_flashcard_batch(&mut self, batch_size: usize) {
        let filter = self.state.settings.active_deck_filter;
        let mut candidates: Vec<usize> = self
            .words
            .iter()
            .enumerate()
            .filter(|(_, w)| word_matches_deck_filter(w, filter, &self.state.records))
            .map(|(i, _)| i)
            .collect();

        // 优先排未学词与错误次数高的词
        candidates.sort_by_key(|&i| {
            let rec = self.state.records.get(&self.words[i].id);
            match rec {
                None => (0, 0),
                Some(r) if r.total_reviews == 0 => (0, 0),
                Some(r) => (1, u32::MAX - r.lapses),
            }
        });

        self.flashcard_queue = candidates.into_iter().take(batch_size).collect();
        self.flashcard_revealed = false;
        self.flashcard_completed_in_session = 0;
    }

    /// 翻开当前词卡（记录翻面时刻以防连按 Space 误判，并按设置自动朗读）
    pub fn reveal_flashcard(&mut self) {
        if !self.flashcard_revealed {
            self.flashcard_revealed = true;
            self.flashcard_revealed_at = Some(Instant::now());
            if self.state.settings.auto_speak
                && let Some(&idx) = self.flashcard_queue.first()
                && let Some(w) = self.words.get(idx)
            {
                tts::speak(&w.word);
            }
        }
    }

    /// 翻面后 260ms 冷却防误触，避免习惯性连按两下空格直接跳过新词
    pub fn can_space_rate_flashcard(&self) -> bool {
        self.flashcard_revealed_at
            .is_none_or(|t| t.elapsed() >= Duration::from_millis(260))
    }

    /// 记录撤销快照（最多保留 30 步）
    fn push_flashcard_undo(&mut self, word_id: &str, today: &str) {
        if self.flashcard_undo.len() >= 30 {
            self.flashcard_undo.remove(0);
        }
        self.flashcard_undo.push(FlashcardUndo {
            word_id: word_id.to_string(),
            prev_record: self.state.records.get(word_id).cloned(),
            today_key: today.to_string(),
            prev_daily: self.state.daily_history.get(today).cloned(),
            prev_queue: self.flashcard_queue.clone(),
            prev_completed: self.flashcard_completed_in_session,
        });
    }

    /// 撤销上一次背词评分或斩词（Ctrl+Z / Backspace）
    pub fn undo_last_flashcard(&mut self) -> bool {
        let Some(entry) = self.flashcard_undo.pop() else {
            return false;
        };
        if let Some(rec) = entry.prev_record {
            self.state.records.insert(entry.word_id, rec);
        } else {
            self.state.records.remove(&entry.word_id);
        }
        if let Some(stat) = entry.prev_daily {
            self.state.daily_history.insert(entry.today_key, stat);
        } else {
            self.state.daily_history.remove(&entry.today_key);
        }
        self.flashcard_queue = entry.prev_queue;
        self.flashcard_completed_in_session = entry.prev_completed;
        self.flashcard_revealed = true;
        self.flashcard_revealed_at = Some(Instant::now());
        self.flashcard_note_open = false;
        self.save_state_quiet();
        true
    }

    /// 对当前背词卡片进行 SM-2 评分
    pub fn rate_current_flashcard(&mut self, rating: StudyRating) {
        let Some(&word_idx) = self.flashcard_queue.first() else {
            return;
        };
        let Some(word_id) = self.words.get(word_idx).map(|w| w.id.clone()) else {
            return;
        };

        let today = today_str();
        self.push_flashcard_undo(&word_id, &today);
        apply_study_rating(&mut self.state, &word_id, rating, &today);

        self.flashcard_queue.remove(0);
        if rating == StudyRating::Again {
            // 遗忘词汇插入队列稍后位置（3张卡之后）确保当场强化巩固！
            let insert_at = self.flashcard_queue.len().min(3);
            self.flashcard_queue.insert(insert_at, word_idx);
        } else {
            self.flashcard_completed_in_session += 1;
        }

        self.flashcard_revealed = false;
        self.flashcard_revealed_at = None;
        self.flashcard_note_open = false;
        self.save_state_quiet();

        if self.state.settings.auto_speak
            && let Some(&next_idx) = self.flashcard_queue.first()
            && let Some(w) = self.words.get(next_idx)
        {
            tts::speak(&w.word);
        }
    }

    /// 一键标熟 / 斩词（直接进入 Mastered，60 天后再复查；同样支持 Ctrl+Z 撤销）
    pub fn mark_current_flashcard_mastered(&mut self) {
        let Some(&word_idx) = self.flashcard_queue.first() else {
            return;
        };
        let Some(word_id) = self.words.get(word_idx).map(|w| w.id.clone()) else {
            return;
        };

        let today = today_str();
        self.push_flashcard_undo(&word_id, &today);

        let rec = self.state.records.entry(word_id).or_default();
        let was_new = rec.total_reviews == 0;
        rec.total_reviews = rec.total_reviews.saturating_add(1);
        rec.repetitions = rec.repetitions.max(4);
        rec.interval_days = rec.interval_days.max(60);
        rec.ease_factor = rec.ease_factor.max(2.6);
        rec.last_studied = Some(today.clone());
        rec.due_date = chrono::NaiveDate::parse_from_str(&today, "%Y-%m-%d")
            .ok()
            .and_then(|d| d.checked_add_days(chrono::Days::new(60)))
            .map_or_else(|| today.clone(), |d| d.format("%Y-%m-%d").to_string());

        let stat = self.state.daily_history.entry(today).or_default();
        if was_new {
            stat.new_learned += 1;
        } else {
            stat.reviewed += 1;
        }

        self.flashcard_queue.remove(0);
        self.flashcard_completed_in_session += 1;
        self.flashcard_revealed = false;
        self.flashcard_revealed_at = None;
        self.flashcard_note_open = false;
        self.save_state_quiet();
    }

    /// 切换生词本星标收藏
    pub fn toggle_star(&mut self, word_id: &str) -> bool {
        let rec = self.state.records.entry(word_id.to_string()).or_default();
        rec.starred = !rec.starred;
        let now_starred = rec.starred;
        self.save_state_quiet();
        now_starred
    }

    /// 更新个人助记笔记
    pub fn update_user_note(&mut self, word_id: &str, note: String) {
        let rec = self.state.records.entry(word_id.to_string()).or_default();
        rec.user_note = note;
        self.save_state_quiet();
    }

    /// 重置单个单词进度（保留收藏与个人笔记）
    pub fn reset_single_word_progress(&mut self, word_id: &str) {
        if let Some(rec) = self.state.records.get_mut(word_id) {
            let starred = rec.starred;
            let note = rec.user_note.clone();
            *rec = SrsRecord {
                starred,
                user_note: note,
                ..SrsRecord::default()
            };
            self.save_state_quiet();
        }
    }

    /// 重置全部学习进度（保留自定义词库与主题设置）
    pub fn reset_all_learning_progress(&mut self) {
        self.state.records.clear();
        self.state.daily_history.clear();
        self.practice_combo = 0;
        self.practice_answered = 0;
        self.practice_correct = 0;
        self.rebuild_flashcard_queue();
        self.reset_all_practice_questions();
        self.save_state_quiet();
    }

    // ==================== 自定义词条管理 ====================

    fn rebuild_merged_words(&mut self) {
        let mut merged = builtin_words();
        for cw in &self.custom_words {
            if let Some(existing) = merged.iter_mut().find(|w| w.id == cw.id) {
                *existing = cw.clone();
            } else {
                merged.push(cw.clone());
            }
        }
        self.words = merged;
    }

    /// 打开新增自定义词表单
    pub fn open_new_custom_word(&mut self) {
        self.editing_custom_word_id = None;
        self.new_word_form = NewWordForm::default();
    }

    /// 打开编辑已有自定义词表单
    pub fn open_edit_custom_word(&mut self, word_id: &str) {
        if let Some(w) = self.custom_words.iter().find(|w| w.id == word_id) {
            self.editing_custom_word_id = Some(w.id.clone());
            self.new_word_form = NewWordForm {
                word: w.word.clone(),
                phonetic: w.phonetic.clone(),
                meaning_zh: w.meaning_zh.clone(),
                morphology: w.morphology.clone(),
                example_en: w.example_en.clone(),
                example_zh: w.example_zh.clone(),
            };
        }
    }

    pub fn submit_new_custom_word(&mut self) -> Result<String, &'static str> {
        let word = self.new_word_form.word.trim().to_string();
        let meaning_zh = self.new_word_form.meaning_zh.trim().to_string();
        if word.is_empty() {
            return Err("请输入英文单词拼写");
        }
        if meaning_zh.is_empty() {
            return Err("请输入中文释义");
        }

        let id = word.to_lowercase();
        let phonetic = if self.new_word_form.phonetic.trim().is_empty() {
            "/自定义/".to_string()
        } else {
            self.new_word_form.phonetic.trim().to_string()
        };
        let morphology = if self.new_word_form.morphology.trim().is_empty() {
            "自定义扩充词条".to_string()
        } else {
            self.new_word_form.morphology.trim().to_string()
        };
        let example_en = if self.new_word_form.example_en.trim().is_empty() {
            format!("Please use \"{word}\" in an academic sentence.")
        } else {
            self.new_word_form.example_en.trim().to_string()
        };
        let example_zh = if self.new_word_form.example_zh.trim().is_empty() {
            "自定义语境例句。".to_string()
        } else {
            self.new_word_form.example_zh.trim().to_string()
        };

        let entry = WordEntry {
            id: id.clone(),
            word: word.clone(),
            phonetic,
            meaning_zh,
            meaning_en: "Custom learner entry.".to_string(),
            morphology,
            collocations: String::new(),
            example_en,
            example_zh,
            confusables: String::new(),
            deck: DeckLevel::Custom,
            topic: "个人扩展".to_string(),
        };

        if let Some(old_id) = self.editing_custom_word_id.take()
            && old_id != id
        {
            self.custom_words.retain(|w| w.id != old_id);
        }

        if let Some(ex) = self.custom_words.iter_mut().find(|w| w.id == id) {
            *ex = entry;
        } else {
            self.custom_words.push(entry);
        }
        let _ = save_custom_words(&self.custom_words);
        self.rebuild_merged_words();
        self.rebuild_flashcard_queue();
        self.selected_lexicon_word_id = Some(id);
        self.new_word_form = NewWordForm::default();
        Ok(word)
    }

    pub fn import_custom_words(&mut self, entries: Vec<WordEntry>) -> usize {
        let count = entries.len();
        for entry in entries {
            if let Some(ex) = self.custom_words.iter_mut().find(|w| w.id == entry.id) {
                *ex = entry;
            } else {
                self.custom_words.push(entry);
            }
        }
        let _ = save_custom_words(&self.custom_words);
        self.rebuild_merged_words();
        self.rebuild_flashcard_queue();
        count
    }

    pub fn delete_custom_word(&mut self, word_id: &str) {
        self.custom_words.retain(|w| w.id != word_id);
        let _ = save_custom_words(&self.custom_words);
        self.rebuild_merged_words();
        self.selected_lexicon_word_id = self.words.first().map(|w| w.id.clone());
        self.rebuild_flashcard_queue();
    }

    // ==================== 多维强化特训出题逻辑 ====================

    fn active_candidate_indices(&self) -> Vec<usize> {
        if !self.practice_focus_pool.is_empty() {
            return self.practice_focus_pool.clone();
        }
        let filter = self.state.settings.active_deck_filter;
        let filtered: Vec<usize> = self
            .words
            .iter()
            .enumerate()
            .filter(|(_, w)| word_matches_deck_filter(w, filter, &self.state.records))
            .map(|(i, _)| i)
            .collect();
        if filtered.len() >= 4 {
            filtered
        } else {
            (0..self.words.len()).collect()
        }
    }

    pub fn restart_practice_round(&mut self) {
        self.practice_round_done = 0;
        self.practice_round_correct = 0;
        self.practice_round_wrong_ids.clear();
        self.practice_round_finished = false;
        self.practice_focus_pool.clear();
        self.reset_all_practice_questions();
    }

    /// 针对本组答错词一键开启专项重练回合
    pub fn retry_practice_wrong_words(&mut self) {
        let wrong_indices: Vec<usize> = self
            .practice_round_wrong_ids
            .iter()
            .filter_map(|id| self.words.iter().position(|w| &w.id == id))
            .collect();
        self.practice_round_done = 0;
        self.practice_round_correct = 0;
        self.practice_round_wrong_ids.clear();
        self.practice_round_finished = false;
        self.practice_focus_pool = wrong_indices;
        if !self.practice_focus_pool.is_empty() && self.practice_round_size > 0 {
            self.practice_round_size = self.practice_focus_pool.len().max(1);
        }
        self.reset_all_practice_questions();
    }

    pub fn reset_all_practice_questions(&mut self) {
        self.quiz_question = None;
        self.spelling_target_idx = None;
        self.ensure_practice_question();
    }

    pub fn ensure_practice_question(&mut self) {
        if self.quiz_question.is_none() {
            self.next_quiz_question();
        }
        if self.spelling_target_idx.is_none() {
            self.next_spelling_question();
        }
    }

    fn build_choice_question(&self) -> Option<ChoiceQuestion> {
        let pool = self.active_candidate_indices();
        if pool.is_empty() || self.words.len() < 4 {
            return None;
        }
        let mut rng = rand::rng();
        let target_idx = *pool.choose(&mut rng)?;

        let mut distractor_pool: Vec<usize> =
            (0..self.words.len()).filter(|&i| i != target_idx).collect();
        distractor_pool.shuffle(&mut rng);

        let mut opts = [
            target_idx,
            distractor_pool[0],
            distractor_pool[1],
            distractor_pool[2],
        ];
        opts.shuffle(&mut rng);
        let correct_pos = opts.iter().position(|&i| i == target_idx).unwrap_or(0);

        Some(ChoiceQuestion {
            target_idx,
            options: opts,
            correct_pos,
            chosen: None,
        })
    }

    pub fn next_quiz_question(&mut self) {
        if self.practice_round_size > 0 && self.practice_round_done >= self.practice_round_size {
            self.practice_round_finished = true;
            return;
        }
        self.quiz_question = self.build_choice_question();
    }

    pub fn answer_quiz(&mut self, opt_pos: usize) {
        let Some(mut q) = self.quiz_question.clone() else {
            return;
        };
        if q.chosen.is_some() {
            return;
        }
        q.chosen = Some(opt_pos);
        let is_correct = opt_pos == q.correct_pos;
        self.quiz_question = Some(q.clone());
        self.record_practice_outcome(q.target_idx, is_correct);
    }

    pub fn next_spelling_question(&mut self) {
        if self.practice_round_size > 0 && self.practice_round_done >= self.practice_round_size {
            self.practice_round_finished = true;
            return;
        }
        let pool = self.active_candidate_indices();
        let mut rng = rand::rng();
        self.spelling_target_idx = pool.choose(&mut rng).copied();
        self.spelling_input.clear();
        self.spelling_show_hint = false;
        self.spelling_result = None;
    }

    /// 拼错后允许原地清空重试一次以加深肌肉记忆（不重复扣分）
    pub fn retry_current_spelling(&mut self) {
        self.spelling_input.clear();
        self.spelling_result = None;
    }

    pub fn check_spelling(&mut self) {
        let Some(idx) = self.spelling_target_idx else {
            return;
        };
        if self.spelling_result.is_some() {
            return;
        }
        let expected = self.words[idx].word.trim().to_lowercase();
        let typed = self.spelling_input.trim().to_lowercase();
        let ok = !typed.is_empty() && typed == expected;
        self.spelling_result = Some(ok);
        self.record_practice_outcome(idx, ok);
    }

    pub fn reveal_spelling_answer(&mut self) {
        let Some(idx) = self.spelling_target_idx else {
            return;
        };
        if self.spelling_result.is_none() {
            self.spelling_result = Some(false);
            self.record_practice_outcome(idx, false);
        }
    }

    fn record_practice_outcome(&mut self, word_idx: usize, is_correct: bool) {
        self.practice_answered += 1;
        self.practice_round_done += 1;
        if is_correct {
            self.practice_correct += 1;
            self.practice_round_correct += 1;
            self.practice_combo += 1;
        } else {
            self.practice_combo = 0;
            if let Some(w) = self.words.get(word_idx)
                && !self.practice_round_wrong_ids.contains(&w.id)
            {
                self.practice_round_wrong_ids.push(w.id.clone());
            }
        }

        let today = today_str();
        let stat = self.state.daily_history.entry(today.clone()).or_default();
        stat.practice_count += 1;
        if is_correct {
            stat.practice_correct += 1;
        } else if let Some(w) = self.words.get(word_idx) {
            // 特训答错自动关联到 SM-2 引擎，确保回到背词页面时重点巩固！
            apply_study_rating(&mut self.state, &w.id, StudyRating::Again, &today);
        }
        self.save_state_quiet();
    }
}

/// 侧边栏折叠态宽度：macOS 一体标题栏下需完整容纳左上角三色交通灯，避免纵向分界线切过绿灯；
/// Windows / Linux 与 macOS 全屏下保持紧凑的 56px 图标轨。
pub(crate) fn collapsed_rail_width(traffic_lights_right: f32) -> f32 {
    if traffic_lights_right > 0.0 {
        traffic_lights_right.max(76.0)
    } else {
        56.0
    }
}

/// 计算右侧顶栏左侧内边距：当 macOS 交通灯区域超出当前侧边栏宽度（如侧栏折叠时）动态避让，
/// 确保折叠按钮与页面标题绝不被左上角红黄绿按钮遮挡；其余情况保持标准 14px 左边距。
pub(crate) fn top_bar_left_padding(traffic_lights_right: f32, rail_w: f32) -> f32 {
    const BASE_PAD: f32 = 14.0;
    const HAIRLINE_W: f32 = 1.0;
    const CLEARANCE: f32 = 8.0;
    if traffic_lights_right <= 0.0 {
        return BASE_PAD;
    }
    let min_x = traffic_lights_right + CLEARANCE;
    let right_origin_x = rail_w + HAIRLINE_W;
    (min_x - right_origin_x).max(BASE_PAD)
}

/// 顶部标题栏页面名称
fn page_breadcrumb(page: NavPage) -> &'static str {
    match page {
        NavPage::Flashcards => "背单词",
        NavPage::Practice => "快速复习",
        NavPage::Lexicon => "词库",
        NavPage::Dashboard => "统计",
        NavPage::Settings => "设置",
    }
}

impl App for WordbankApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if !self.locale_initialized {
            ui.set_locale(Locale::zh_cn());
            self.locale_initialized = true;
        }

        // 全局工作区快捷键：Ctrl+1/2/F/S 与 Ctrl+B 折叠侧边栏
        if ui.shortcut_pressed(Shortcut::command('1')) {
            self.page = NavPage::Flashcards;
        } else if ui.shortcut_pressed(Shortcut::command('2')) {
            self.page = NavPage::Practice;
        } else if ui.shortcut_pressed(Shortcut::command('f'))
            || ui.shortcut_pressed(Shortcut::command('k'))
        {
            self.page = NavPage::Lexicon;
        } else if ui.shortcut_pressed(Shortcut::command('b')) {
            self.state.settings.sidebar_collapsed = !self.state.settings.sidebar_collapsed;
            self.save_state_quiet();
        } else if ui.shortcut_pressed(Shortcut::command('s'))
            && let Ok(path) = export_backup_snapshot(&self.state, &self.custom_words)
        {
            ui.toast(format_args!(
                "已保存本地备份：{}",
                relative_display_path(&path)
            ))
            .success();
        }

        let today = today_str();
        let metrics = compute_overview_metrics(&self.words, &self.state, &today);
        let f = fui::FuiTokens::of(ui);
        let collapsed = self.state.settings.sidebar_collapsed;
        let focused = ui.window_focused();
        #[cfg(not(target_os = "macos"))]
        let maximized = ui.window_maximized();
        let bar_insets = ui.title_bar_insets();
        let has_mac_traffic_lights = bar_insets.left > 0.0;
        let top_bar_h = bar_insets.height.max(44.0);
        let traffic_row_h = bar_insets.height.max(32.0);
        let brand_row_h = if has_mac_traffic_lights {
            38.0
        } else {
            top_bar_h
        };

        // 侧栏展开/折叠丝滑缓动（macOS 交通灯模式下收起至可完整容纳三灯的宽度，避免分界线切过绿灯）
        let min_rail_w = collapsed_rail_width(bar_insets.left);
        let sidebar_t = ui.animate_with(
            "sidebar_open",
            if collapsed { 0.0 } else { 1.0 },
            fui::motion_smooth(),
        );
        let rail_w = min_rail_w + (196.0 - min_rail_w) * sidebar_t;
        let show_labels = sidebar_t > 0.35;
        let label_alpha = ((sidebar_t - 0.35) / 0.65).clamp(0.0, 1.0);
        let right_top_pl = top_bar_left_padding(bar_insets.left, rail_w);

        // 整窗根布局：左侧柔和微色调侧轨（无多余十字交叉边框）+ 右侧纯净画布与轻盈无框顶栏
        ui.row().fill().bg(f.bg_primary).children(|ui| {
            // 1. 左侧柔和底色侧轨（通顶到底，去掉割裂的水平横线与十字交点）
            ui.container(
                Style::column()
                    .w(rail_w)
                    .h_fill()
                    .bg(f.bg_sidebar),
            )
            .children(|ui| {
                // macOS 一体标题栏下顶部留出交通灯专属可拖拽行，避免展开或折叠时与品牌图标重叠
                if has_mac_traffic_lights {
                    ui.container(Style::row().w_fill().h(traffic_row_h))
                        .drag_window();
                }

                // 品牌行：macOS 下移至交通灯下方并左对齐，Windows / 全屏下与顶栏齐平 44px
                let brand_slot = if show_labels {
                    Style::row()
                        .w_fill()
                        .h(brand_row_h)
                        .pl(16)
                        .pr(12)
                        .gap(10)
                        .items_center()
                } else {
                    Style::row()
                        .w_fill()
                        .h(brand_row_h)
                        .justify_center()
                        .items_center()
                };
                ui.container(brand_slot).drag_window().children(|ui| {
                    let (_, icon_resp) = ui
                        .row()
                        .items_center()
                        .children_with_response(|ui| {
                            fui::brand_glyph(ui);
                        });
                    if icon_resp.clicked() {
                        let r = icon_resp.rect();
                        ui.show_window_menu(r.x, r.bottom() + 4.0);
                    }
                    if show_labels {
                        let title_col = if focused {
                            f.text_primary
                        } else {
                            f.text_secondary
                        };
                        ui.text("Wordbank")
                            .text_size(14.5)
                            .font_weight(FontWeight(650))
                            .text_color(title_col.alpha(label_alpha));
                    }
                });

                // 导航项与底部目标（顶部 4 项带丝滑纵向滑动激活胶囊动画）
                ui.column()
                    .fill()
                    .px(if show_labels { 10 } else { 8 })
                    .pt(6)
                    .pb(12)
                    .gap(4)
                    .children(|ui| {
                        const NAV_ITEM_H: f32 = 34.0;
                        const NAV_GAP: f32 = 4.0;
                        const NAV_STRIDE: f32 = NAV_ITEM_H + NAV_GAP;
                        const NAV_TOTAL_H: f32 = NAV_ITEM_H * 4.0 + NAV_GAP * 3.0;

                        let active_top_idx: Option<usize> = match self.page {
                            NavPage::Flashcards => Some(0),
                            NavPage::Practice => Some(1),
                            NavPage::Lexicon => Some(2),
                            NavPage::Dashboard => Some(3),
                            NavPage::Settings => None,
                        };
                        let last_idx = ui.local("nav_last_idx", || 0usize);
                        let target_idx = if let Some(i) = active_top_idx {
                            if i != last_idx {
                                ui.local_mut("nav_last_idx", || 0usize, |v| *v = i);
                            }
                            i
                        } else {
                            last_idx
                        };

                        let slide_norm = ui.animate_with(
                            "nav_slide_norm",
                            target_idx as f32 / 3.0,
                            Motion::new(0.28).cubic_bezier(0.22, 1.0, 0.36, 1.0),
                        );
                        let pill_vis = ui.animate_with(
                            "nav_pill_vis",
                            if active_top_idx.is_some() { 1.0 } else { 0.0 },
                            fui::motion_snappy(),
                        );
                        let slide_y = slide_norm * 3.0 * NAV_STRIDE;

                        ui.stack().w_fill().h(NAV_TOTAL_H).children(|ui| {
                            // 底层：随选项切换丝滑滑动的激活胶囊卡片 + 左侧 2px 强调色条
                            ui.canvas(Sizing::FILL, NAV_TOTAL_H).paint(move |p| {
                                if pill_vis > 0.01 {
                                    let (w, _) = p.size();
                                    p.rounded(
                                        Rect::new(0.0, slide_y, w, NAV_ITEM_H),
                                        f.radius_control,
                                        f.bg_active.alpha(f.bg_active.a * pill_vis),
                                    );
                                    if show_labels {
                                        p.rounded(
                                            Rect::new(8.0, slide_y + 10.0, 2.0, 14.0),
                                            1.0,
                                            f.accent.alpha(pill_vis * label_alpha),
                                        );
                                    }
                                }
                            });

                            // 顶层：4 个交互导航项
                            ui.column().w_fill().gap(NAV_GAP).children(|ui| {
                                if fui::sidebar_nav_item_sliding(
                                    ui,
                                    self.page == NavPage::Flashcards,
                                    !show_labels,
                                    IconName::Layers,
                                    "背单词",
                                    Some(self.flashcard_queue.len()),
                                )
                                .clicked()
                                {
                                    self.page = NavPage::Flashcards;
                                }
                                if fui::sidebar_nav_item_sliding(
                                    ui,
                                    self.page == NavPage::Practice,
                                    !show_labels,
                                    IconName::Zap,
                                    "快速复习",
                                    None,
                                )
                                .clicked()
                                {
                                    self.page = NavPage::Practice;
                                }
                                if fui::sidebar_nav_item_sliding(
                                    ui,
                                    self.page == NavPage::Lexicon,
                                    !show_labels,
                                    IconName::Bookmark,
                                    "词库",
                                    Some(metrics.starred_count),
                                )
                                .clicked()
                                {
                                    self.page = NavPage::Lexicon;
                                }
                                if fui::sidebar_nav_item_sliding(
                                    ui,
                                    self.page == NavPage::Dashboard,
                                    !show_labels,
                                    IconName::Home,
                                    "统计",
                                    None,
                                )
                                .clicked()
                                {
                                    self.page = NavPage::Dashboard;
                                }
                            });
                        });

                        ui.spacer();

                        if show_labels {
                            let ratio = if self.state.settings.daily_new_goal == 0 {
                                1.0
                            } else {
                                (f64::from(metrics.today_stat.new_learned)
                                    / f64::from(self.state.settings.daily_new_goal))
                                .min(1.0) as f32
                            };
                            ui.column().w_fill().px(8).pb(6).gap(6).children(|ui| {
                                ui.row()
                                    .w_fill()
                                    .justify_between()
                                    .items_center()
                                    .children(|ui| {
                                        ui.text("今日目标")
                                            .text_size(11)
                                            .text_color(f.text_tertiary.alpha(label_alpha));
                                        ui.text(format_args!(
                                            "{} / {}",
                                            metrics.today_stat.new_learned,
                                            self.state.settings.daily_new_goal
                                        ))
                                        .text_size(11)
                                        .mono()
                                        .font_weight(FontWeight(600))
                                        .text_color(f.text_secondary.alpha(label_alpha));
                                    });
                                fui::slim_progress(ui, ratio, FuiTone::Accent);
                            });
                        }

                        if fui::sidebar_nav_item(
                            ui,
                            self.page == NavPage::Settings,
                            !show_labels,
                            IconName::Settings,
                            "设置",
                            None,
                        )
                        .clicked()
                        {
                            self.page = NavPage::Settings;
                        }
                    });
            });

            // 唯一一条极淡的纵向分界线，与左侧微底色自然融合
            fui::hairline_v(ui);

            // 2. 右侧纯净主工作区：无框通透顶栏（可拖拽）+ 活动视图
            ui.column().fill().bg(f.bg_primary).children(|ui| {
                ui.row()
                    .w_fill()
                    .h(top_bar_h)
                    .pl(right_top_pl)
                    .pr(bar_insets.right)
                    .justify_between()
                    .items_center()
                    .drag_window()
                    .children(|ui| {
                        ui.row().gap(10).items_center().children(|ui| {
                            let sb_icon = if collapsed {
                                IconName::SidebarCollapsed
                            } else {
                                IconName::Sidebar
                            };
                            #[cfg(target_os = "macos")]
                            let sb_tip = "折叠/展开侧边栏 (⌘B)";
                            #[cfg(not(target_os = "macos"))]
                            let sb_tip = "折叠/展开侧边栏 (Ctrl+B)";
                            if fui::icon_action_btn(
                                ui,
                                "toggle_rail",
                                sb_icon,
                                sb_tip,
                                collapsed,
                            ) {
                                self.state.settings.sidebar_collapsed =
                                    !self.state.settings.sidebar_collapsed;
                                self.save_state_quiet();
                            }

                            ui.text(page_breadcrumb(self.page))
                                .text_size(13)
                                .font_weight(FontWeight(550))
                                .text_color(if focused {
                                    f.text_secondary
                                } else {
                                    f.text_tertiary
                                });
                        });

                        ui.row().gap(0).items_center().children(|ui| {
                            ui.row().gap(6).pr(8).items_center().children(|ui| {
                                let theme_icon = if f.is_dark {
                                    IconName::Sun
                                } else {
                                    IconName::Moon
                                };
                                let theme_tip = if f.is_dark {
                                    "切换至明亮主题"
                                } else {
                                    "切换至暗夜主题"
                                };
                                if fui::icon_action_btn(
                                    ui,
                                    "toggle_theme",
                                    theme_icon,
                                    theme_tip,
                                    false,
                                ) {
                                    if f.is_dark {
                                        self.state.settings.appearance_index = 1;
                                        ui.set_appearance(Appearance::Light);
                                    } else {
                                        self.state.settings.appearance_index = 2;
                                        ui.set_appearance(Appearance::Dark);
                                    }
                                    self.save_state_quiet();
                                }
                            });

                            #[cfg(not(target_os = "macos"))]
                            {
                                if fui::window_control_btn(
                                    ui,
                                    fui::WindowControlKind::Minimize,
                                    "最小化",
                                    !focused,
                                ) {
                                    ui.minimize_window();
                                }
                                let max_kind = if maximized {
                                    fui::WindowControlKind::Restore
                                } else {
                                    fui::WindowControlKind::Maximize
                                };
                                let max_tip = if maximized { "还原窗口" } else { "最大化" };
                                if fui::window_control_btn(ui, max_kind, max_tip, !focused) {
                                    ui.set_window_maximized(!maximized);
                                }
                                if fui::window_control_btn(
                                    ui,
                                    fui::WindowControlKind::Close,
                                    "关闭 Wordbank",
                                    !focused,
                                ) {
                                    ui.request_close();
                                }
                            }
                        });
                    });

                ui.column().fill().children(|ui| match self.page {
                    NavPage::Flashcards => views::flashcard::show(self, ui),
                    NavPage::Practice => views::practice::show(self, ui),
                    NavPage::Lexicon => views::lexicon_view::show(self, ui),
                    NavPage::Dashboard => views::dashboard::show(self, ui),
                    NavPage::Settings => views::settings::show(self, ui),
                });
            });
        });
    }

    fn close_requested(&mut self, _window: Window) -> bool {
        self.save_state_quiet();
        true
    }
}
