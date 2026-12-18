//! SM-2 增强型间隔重复记忆引擎、每日学习队列生成、连续打卡与统计计算。

use std::collections::BTreeMap;

use chrono::{Duration, Local, NaiveDate};

use crate::models::{
    DailyStat, DeckLevel, MasteryStage, SrsRecord, StudyRating, UserState, WordEntry,
};

pub fn today_str() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn add_days_str(base_ymd: &str, days: i64) -> String {
    let base = NaiveDate::parse_from_str(base_ymd, "%Y-%m-%d")
        .unwrap_or_else(|_| Local::now().date_naive());
    (base + Duration::days(days)).format("%Y-%m-%d").to_string()
}

/// 根据用户评分更新单个单词的 SM-2 记忆参数，并记录今日打卡数据
pub fn apply_study_rating(
    state: &mut UserState,
    word_id: &str,
    rating: StudyRating,
    today: &str,
) -> SrsRecord {
    let is_first_time = state
        .records
        .get(word_id)
        .is_none_or(|r| r.total_reviews == 0);

    let rec = state.records.entry(word_id.to_string()).or_default();
    rec.total_reviews += 1;
    rec.last_studied = Some(today.to_string());

    match rating {
        StudyRating::Again => {
            rec.lapses += 1;
            rec.repetitions = 0;
            rec.interval_days = 0; // 当日需要重新巩固，次日再复习
            rec.ease_factor = (rec.ease_factor - 0.20).max(1.30);
            rec.due_date = today.to_string();
        }
        StudyRating::Hard => {
            if rec.repetitions == 0 {
                rec.repetitions = 1;
                rec.interval_days = 1;
            } else {
                rec.interval_days = ((rec.interval_days as f32 * 1.2).round() as u32).max(1);
            }
            rec.ease_factor = (rec.ease_factor - 0.15).max(1.30);
            rec.due_date = add_days_str(today, i64::from(rec.interval_days));
        }
        StudyRating::Good => {
            rec.repetitions += 1;
            rec.interval_days = match rec.repetitions {
                1 => 1,
                2 => 3,
                3 => 7,
                _ => ((rec.interval_days as f32 * rec.ease_factor).round() as u32).max(4),
            };
            rec.due_date = add_days_str(today, i64::from(rec.interval_days));
        }
        StudyRating::Easy => {
            rec.repetitions += 1;
            rec.ease_factor = (rec.ease_factor + 0.15).min(3.20);
            rec.interval_days = match rec.repetitions {
                1 => 3,
                2 => 7,
                _ => ((rec.interval_days as f32 * rec.ease_factor * 1.3).round() as u32).max(8),
            };
            rec.due_date = add_days_str(today, i64::from(rec.interval_days));
        }
    }

    let snapshot = rec.clone();

    let stat = state.daily_history.entry(today.to_string()).or_default();
    if is_first_time {
        stat.new_learned += 1;
    } else {
        stat.reviewed += 1;
    }

    snapshot
}

/// 预览各评分对应的下次复习时间文案，显示在背词按钮上帮助建立记忆预期
pub fn preview_next_intervals(rec: Option<&SrsRecord>) -> [String; 4] {
    let default_rec = SrsRecord::default();
    let r = rec.unwrap_or(&default_rec);

    let hard_days = if r.repetitions == 0 {
        1
    } else {
        ((r.interval_days as f32 * 1.2).round() as u32).max(1)
    };
    let good_days = match r.repetitions + 1 {
        1 => 1,
        2 => 3,
        3 => 7,
        _ => ((r.interval_days as f32 * r.ease_factor).round() as u32).max(4),
    };
    let easy_days = match r.repetitions + 1 {
        1 => 3,
        2 => 7,
        _ => ((r.interval_days as f32 * (r.ease_factor + 0.15) * 1.3).round() as u32).max(8),
    };

    [
        "本轮重现".to_string(),
        format!("{hard_days}天后"),
        format!("{good_days}天后"),
        format!("{easy_days}天后"),
    ]
}

/// 按所选词书范围筛选词条
/// filter_idx: 0=全部, 1=CET-4, 2=CET-6, 3=学术高频, 4=生词本, 5=高频错词, 6=自定义词库, 7..=14=新工科 U1..U8
pub fn word_matches_deck_filter(
    word: &WordEntry,
    filter_idx: usize,
    records: &BTreeMap<String, SrsRecord>,
) -> bool {
    match filter_idx {
        1 => word.deck == DeckLevel::Cet4,
        2 => word.deck == DeckLevel::Cet6,
        3 => word.deck == DeckLevel::Academic,
        4 => records.get(&word.id).is_some_and(|r| r.starred),
        5 => records.get(&word.id).is_some_and(|r| r.lapses > 0),
        6 => word.deck == DeckLevel::Custom,
        7 => word.deck == DeckLevel::NewEngUnit1,
        8 => word.deck == DeckLevel::NewEngUnit2,
        9 => word.deck == DeckLevel::NewEngUnit3,
        10 => word.deck == DeckLevel::NewEngUnit4,
        11 => word.deck == DeckLevel::NewEngUnit5,
        12 => word.deck == DeckLevel::NewEngUnit6,
        13 => word.deck == DeckLevel::NewEngUnit7,
        14 => word.deck == DeckLevel::NewEngUnit8,
        _ => true,
    }
}

/// 构建今日智能背词队列（先排到期需复习词，再补足今日新词配额）
pub fn build_study_queue(
    words: &[WordEntry],
    state: &UserState,
    filter_idx: usize,
    today: &str,
) -> Vec<usize> {
    let today_stat = state.daily_history.get(today).cloned().unwrap_or_default();
    let remaining_new = state
        .settings
        .daily_new_goal
        .saturating_sub(today_stat.new_learned) as usize;
    let review_cap = state.settings.daily_review_limit as usize;

    let mut due_indices: Vec<(usize, u32, String)> = Vec::new();
    let mut new_indices: Vec<usize> = Vec::new();
    let mut fallback_indices: Vec<usize> = Vec::new();

    for (idx, w) in words.iter().enumerate() {
        if !word_matches_deck_filter(w, filter_idx, &state.records) {
            continue;
        }
        match state.records.get(&w.id) {
            Some(rec) if rec.total_reviews > 0 => {
                if rec.is_due(today) {
                    due_indices.push((idx, rec.lapses, rec.due_date.clone()));
                } else if filter_idx == 4 || filter_idx == 5 {
                    // 生词本或错词专项模式下，即使未到期也允许强化训练
                    fallback_indices.push(idx);
                }
            }
            _ => {
                new_indices.push(idx);
            }
        }
    }

    // 错题次数多、到期更早的优先复习
    due_indices.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.cmp(&b.2)));

    let mut queue: Vec<usize> = due_indices
        .into_iter()
        .take(review_cap)
        .map(|(idx, _, _)| idx)
        .collect();

    if filter_idx == 4 || filter_idx == 5 {
        // 专项突破模式：包含范围内所有到期词 + 新词 + 专项词
        queue.extend(new_indices.into_iter().take(remaining_new.max(15)));
        for idx in fallback_indices {
            if !queue.contains(&idx) && queue.len() < 40 {
                queue.push(idx);
            }
        }
    } else {
        let quota = if queue.is_empty() && remaining_new == 0 {
            // 若今日目标已完成但用户主动再学一组，默认提供 10 个新词加练
            10
        } else {
            remaining_new
        };
        queue.extend(new_indices.into_iter().take(quota));
    }

    queue
}

/// 统计概览指标
#[derive(Debug, Clone, Default)]
pub struct OverviewMetrics {
    pub total_words: usize,
    pub new_count: usize,
    pub learning_count: usize,
    pub reviewing_count: usize,
    pub mastered_count: usize,
    pub due_today_count: usize,
    pub starred_count: usize,
    pub lapsed_count: usize,
    pub streak_days: u32,
    pub today_stat: DailyStat,
}

pub fn compute_overview_metrics(
    words: &[WordEntry],
    state: &UserState,
    today: &str,
) -> OverviewMetrics {
    let mut m = OverviewMetrics {
        total_words: words.len(),
        today_stat: state.daily_history.get(today).cloned().unwrap_or_default(),
        streak_days: compute_streak_days(&state.daily_history, today),
        ..OverviewMetrics::default()
    };

    for w in words {
        match state.records.get(&w.id) {
            None => m.new_count += 1,
            Some(rec) => {
                match rec.stage() {
                    MasteryStage::New => m.new_count += 1,
                    MasteryStage::Learning => m.learning_count += 1,
                    MasteryStage::Reviewing => m.reviewing_count += 1,
                    MasteryStage::Mastered => m.mastered_count += 1,
                }
                if rec.is_due(today) {
                    m.due_today_count += 1;
                }
                if rec.starred {
                    m.starred_count += 1;
                }
                if rec.lapses > 0 {
                    m.lapsed_count += 1;
                }
            }
        }
    }

    m
}

/// 计算连续学习打卡天数（若今日尚未打卡但昨日已打卡，仍保留昨日起的连续天数）
pub fn compute_streak_days(history: &BTreeMap<String, DailyStat>, today: &str) -> u32 {
    let Ok(today_date) = NaiveDate::parse_from_str(today, "%Y-%m-%d") else {
        return 0;
    };

    let has_activity = |d: NaiveDate| -> bool {
        let key = d.format("%Y-%m-%d").to_string();
        history.get(&key).is_some_and(|s| s.total_activity() > 0)
    };

    let mut cursor = if has_activity(today_date) {
        today_date
    } else if has_activity(today_date - Duration::days(1)) {
        today_date - Duration::days(1)
    } else {
        return 0;
    };

    let mut streak = 0;
    while has_activity(cursor) {
        streak += 1;
        cursor -= Duration::days(1);
    }
    streak
}

/// 获取最近 N 天的每日活跃度序列（从最早到今天），用于绘制热力图与趋势柱状图
pub fn recent_daily_activities(
    history: &BTreeMap<String, DailyStat>,
    today: &str,
    days: usize,
) -> Vec<(String, u32)> {
    let base =
        NaiveDate::parse_from_str(today, "%Y-%m-%d").unwrap_or_else(|_| Local::now().date_naive());
    let mut out = Vec::with_capacity(days);
    for offset in (0..days).rev() {
        let d = base - Duration::days(offset as i64);
        let key = d.format("%Y-%m-%d").to_string();
        let count = history.get(&key).map_or(0, DailyStat::total_activity);
        out.push((key, count));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sm2_progression_and_lapse() {
        let mut state = UserState::default();
        let today = "2026-12-14";

        // 首次认识 -> 间隔 1 天
        let r1 = apply_study_rating(&mut state, "sustain", StudyRating::Good, today);
        assert_eq!(r1.repetitions, 1);
        assert_eq!(r1.interval_days, 1);
        assert_eq!(r1.due_date, "2026-12-15");

        // 第二次认识 -> 间隔 3 天
        let r2 = apply_study_rating(&mut state, "sustain", StudyRating::Good, "2026-12-15");
        assert_eq!(r2.repetitions, 2);
        assert_eq!(r2.interval_days, 3);
        assert_eq!(r2.due_date, "2026-12-18");

        // 遗忘 -> 重置连续次数，计入错题本
        let r3 = apply_study_rating(&mut state, "sustain", StudyRating::Again, "2026-12-18");
        assert_eq!(r3.repetitions, 0);
        assert_eq!(r3.interval_days, 0);
        assert_eq!(r3.lapses, 1);
    }

    #[test]
    fn test_streak_calculation() {
        let mut history = BTreeMap::new();
        history.insert(
            "2026-12-12".to_string(),
            DailyStat {
                new_learned: 10,
                ..Default::default()
            },
        );
        history.insert(
            "2026-12-13".to_string(),
            DailyStat {
                reviewed: 15,
                ..Default::default()
            },
        );
        // 12-14 尚未学习但昨日已打卡，连续天数应保持为 2
        assert_eq!(compute_streak_days(&history, "2026-12-14"), 2);

        history.insert(
            "2026-12-14".to_string(),
            DailyStat {
                new_learned: 5,
                ..Default::default()
            },
        );
        assert_eq!(compute_streak_days(&history, "2026-12-14"), 3);
    }
}
