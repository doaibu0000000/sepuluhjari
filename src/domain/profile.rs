use crate::domain::course::{Course, Lesson};
use crate::domain::metrics::LessonResult;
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
    Light,
    BlankPaper,
    Marine,
    Dark,
    Animation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyboardColorScheme {
    FiveColours,
    TwoColours,
    OneColour,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudentProfile {
    pub id: String,
    pub name: String,
    pub group: String,
    pub created_at: i64,
}

fn default_language_id() -> u32 {
    1033 // English USA (`Resources\Language\All\English-USA.xml`)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub language: LanguageCode,
    #[serde(default = "default_language_id")]
    pub language_id: u32,
    pub wallpaper: WallpaperTheme,
    pub keyboard_scheme: KeyboardColorScheme,
    pub titlebar_accent: [u8; 3],
    pub show_keyboard: bool,
    pub show_hands: bool,
    pub show_numpad: bool,
    pub show_base_position: bool,
    pub show_id_courses: bool,
    pub sound_enabled: bool,
    pub sound_volume: f32,
    pub lesson_font_size: f32,
    pub speed_unit: SpeedUnit,
    pub accuracy_unit: AccuracyUnit,
    pub time_mode: TimeDisplayMode,
    pub char_delay_limit_ms: u64,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            language: LanguageCode::En,
            language_id: default_language_id(),
            wallpaper: WallpaperTheme::Light,
            keyboard_scheme: KeyboardColorScheme::FiveColours,
            titlebar_accent: [0x36, 0x36, 0x36],
            show_keyboard: true,
            show_hands: true,
            show_numpad: true,
            show_base_position: true,
            show_id_courses: false,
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
