use crate::domain::profile::LanguageCode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OverallRating {
    CouldBeBetter,
    Ok,
    Good,
    Excellent,
}

impl OverallRating {
    pub fn label(self, lang: LanguageCode) -> &'static str {
        match (self, lang) {
            (Self::CouldBeBetter, LanguageCode::En) => "Could be better",
            (Self::Ok, LanguageCode::En) => "OK",
            (Self::Good, LanguageCode::En) => "Good",
            (Self::Excellent, LanguageCode::En) => "Excellent",
            (Self::CouldBeBetter, LanguageCode::Id) => "Perlu Latihan Lagi",
            (Self::Ok, LanguageCode::Id) => "Cukup",
            (Self::Good, LanguageCode::Id) => "Bagus",
            (Self::Excellent, LanguageCode::Id) => "Luar Biasa",
        }
    }

    pub fn stars(self) -> u8 {
        match self {
            Self::CouldBeBetter => 0,
            Self::Ok => 1,
            Self::Good => 2,
            Self::Excellent => 3,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KeyStat {
    pub hits: u32,
    pub errors: u32,
    pub delays: u32,
    pub total_delay_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LessonResult {
    pub id: String,
    pub student_id: String,
    pub course_id: String,
    pub course_name: String,
    pub lesson_id: String,
    pub lesson_label: String,
    pub timestamp: i64,
    pub duration_sec: f32,
    pub total_chars: usize,
    pub correct_chars: usize,
    pub error_chars: usize,
    pub total_keystrokes: u32,
    pub error_keystrokes: u32,
    pub delayed_chars: usize,
    pub wpm: f32,
    pub net_wpm: f32,
    pub cpm: f32,
    pub kpm: f32,
    pub accuracy_pct: f32,
    pub errors_pct: f32,
    pub slowdown_pct: f32,
    pub overall_pct: f32,
    pub rating: OverallRating,
    pub key_stats: HashMap<String, KeyStat>,
}

/// Evaluates RapidTyping 5.5 exact `Rates\Default\1-1.xml` rating thresholds.
pub fn evaluate_rating(
    net_wpm: f32,
    accuracy_pct: f32,
    goal_wpm: u32,
    max_error_pct: f32,
) -> (f32, OverallRating) {
    let goal = goal_wpm.max(1) as f32;
    let overall_pct = ((net_wpm / goal) * 100.0).clamp(0.0, 100.0);
    let rating = if accuracy_pct >= (100.0 - max_error_pct) && overall_pct >= 100.0 {
        OverallRating::Excellent
    } else if accuracy_pct >= (100.0 - max_error_pct - 2.0) && overall_pct >= 75.0 {
        OverallRating::Good
    } else if accuracy_pct >= 85.0 && overall_pct >= 50.0 {
        OverallRating::Ok
    } else {
        OverallRating::CouldBeBetter
    };
    (overall_pct, rating)
}
