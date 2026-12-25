use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppTab {
    Lesson,
    Statistics,
    Editor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LanguageCode {
    En,
    Id,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WallpaperTheme {
    Light,      // Classic RapidTyping 5.5 Sky + Clouds + Sun + Purple Mascot + Tree (#E0F3FF -> #FFFAC6)
    BlankPaper, // Clean white paper (#FFFFFF)
    Marine,     // Ocean blue gradient (#B1C4E9 -> #1845A0)
    Dark,       // Deep night sky (#000080 -> #000000)
    Animation,  // Animated drifting clouds & water bubbles (#7DBAF7 -> #008080)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyboardColorScheme {
    FiveColours, // Exact RapidTyping 8C01 five-zone colors
    TwoColours,  // Left hand blue/orange vs Right hand green/yellow
    OneColour,   // Classic silver/neutral uniform keycaps
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CourseLevel {
    Introduction,
    Beginner,
    Experienced,
    Advanced,
    Testing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LessonViewMode {
    OneLineStaticCursor, // Introduction & Beginner: cursor fixed ~36%, strip scrolls left
    OneLineMovingCursor, // Experienced: cursor box advances across the visible line
    MultiLineText,       // Advanced & Testing: full wrapped paragraphs with Tab → and Enter ↵
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorBehavior {
    TypeRightChar,    // Introduction & Beginner: cursor stays red until correct key typed
    CorrectWithBksp,  // Experienced & Advanced: marks red and prompts Back Space!
    ContinueOnError,  // Testing: marks red and advances smoothly
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeedUnit {
    Wpm,
    Cpm,
    Kpm,
    NetWpm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccuracyUnit {
    AccuracyPct,
    ErrorsPct,
    SlowdownPct,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeDisplayMode {
    Remaining,
    Elapsed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OverallRating {
    CouldBeBetter,
    Ok,
    Good,
    Excellent,
}

impl OverallRating {
    pub fn label(&self, lang: LanguageCode) -> &'static str {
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

    pub fn stars(&self) -> u8 {
        match self {
            Self::CouldBeBetter => 0,
            Self::Ok => 1,
            Self::Good => 2,
            Self::Excellent => 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub section: String,
    pub name: String,
    pub text: String,
    pub is_numpad: bool,
    pub is_custom: bool,
}

impl Lesson {
    pub fn display_label(&self) -> String {
        if self.section.is_empty() {
            self.name.clone()
        } else {
            format!("{} - {}", self.section, self.name)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Course {
    pub id: String,
    pub name: String,
    pub description: String,
    pub level: CourseLevel,
    pub view_mode: LessonViewMode,
    pub error_behavior: ErrorBehavior,
    pub goal_wpm: u32,
    pub max_error_pct: f32,
    pub max_slowdown_pct: f32,
    pub show_speed_in_toolbar: bool,
    pub show_accuracy_in_toolbar: bool,
    pub base_position_hint: bool,
    pub duration_limit_sec: u32,
    pub lessons: Vec<Lesson>,
    pub is_custom: bool,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentProfile {
    pub id: String,
    pub name: String,
    pub group: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub language: LanguageCode,
    pub wallpaper: WallpaperTheme,
    pub keyboard_scheme: KeyboardColorScheme,
    pub titlebar_accent: [u8; 3],
    pub show_keyboard: bool,
    pub show_hands: bool,
    pub show_numpad: bool,
    pub show_base_position: bool,
    pub sound_enabled: bool,
    pub sound_volume: f32,
    pub lesson_font_size: f32,
    pub speed_unit: SpeedUnit,
    pub accuracy_unit: AccuracyUnit,
    pub time_mode: TimeDisplayMode,
    pub char_delay_limit_ms: u64, // Single-character yellow bar budget
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: LanguageCode::En,
            wallpaper: WallpaperTheme::Light,
            keyboard_scheme: KeyboardColorScheme::FiveColours,
            titlebar_accent: [0x36, 0x36, 0x36],
            show_keyboard: true,
            show_hands: true,
            show_numpad: true,
            show_base_position: true,
            sound_enabled: true,
            sound_volume: 0.75,
            lesson_font_size: 54.0,
            speed_unit: SpeedUnit::Wpm,
            accuracy_unit: AccuracyUnit::AccuracyPct,
            time_mode: TimeDisplayMode::Remaining,
            char_delay_limit_ms: 1500,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedState {
    pub version: u32,
    pub active_student_id: String,
    pub students: Vec<StudentProfile>,
    pub active_course_id: String,
    pub active_lesson_id: String,
    pub settings: AppSettings,
    pub results: Vec<LessonResult>,
    pub custom_courses: Vec<Course>,
    pub edited_lessons: HashMap<String, Lesson>,
}
