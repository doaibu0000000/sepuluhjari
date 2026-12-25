use serde::{Deserialize, Serialize};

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
    OneLineStaticCursor,
    OneLineMovingCursor,
    MultiLineText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErrorBehavior {
    /// Introduction & Beginner: cursor stays red until correct key or Backspace
    TypeRightChar,
    /// Experienced: error highlights red and prompts Back Space before continuing
    CorrectWithBksp,
    /// Advanced & Testing: error marks red and advances cursor; Backspace can always go back & fix
    ContinueOnError,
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
    pub language_group: String, // "en", "id", or "custom"
    pub level: CourseLevel,
    pub view_mode: LessonViewMode,
    pub error_behavior: ErrorBehavior,
    pub disable_backspace: bool,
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
