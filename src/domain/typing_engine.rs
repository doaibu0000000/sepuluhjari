use crate::domain::course::{Course, ErrorBehavior, Lesson};
use crate::domain::metrics::{KeyStat, LessonResult, evaluate_rating};
use chrono::Utc;
use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharStatus {
    Pending,
    Correct,
    Error,
    Delayed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOutcome {
    None,
    Correct { is_space: bool },
    Wrong,
    BackspaceStep,
    Completed,
}

/// Deterministic Finite State Machine governing RapidTyping 5.5 typing mechanics,
/// including universal Backspace correction across ALL courses, single-char slowdown tracking,
/// and per-key error/delay telemetry.
#[derive(Debug, Clone)]
pub struct TypingSession {
    pub chars: Vec<char>,
    pub states: Vec<CharStatus>,
    pub cursor: usize,
    /// Experienced mode: user made an error and must press Back Space first
    pub awaiting_backspace: bool,
    /// Current cursor cell displays in red until corrected or cleared with Backspace
    pub active_has_error: bool,
    pub started: bool,
    pub paused: bool,
    pub elapsed_sec: f32,
    pub char_elapsed_ms: f32,
    pub last_tick: Option<Instant>,
    pub last_key_instant: Option<Instant>,
    pub total_keystrokes: u32,
    pub error_keystrokes: u32,
    pub delayed_chars: usize,
    pub key_stats: HashMap<String, KeyStat>,
    pub last_wrong_key_id: Option<(&'static str, Instant)>,
    pub last_ok_key_id: Option<(&'static str, Instant)>,
    pub mascot_hop_until: Option<Instant>,
    pub current_char_slowdown_played: bool,
}

impl TypingSession {
    pub fn new(text: &str) -> Self {
        let chars: Vec<char> = text.chars().collect();
        let len = chars.len();
        Self {
            chars,
            states: vec![CharStatus::Pending; len],
            cursor: 0,
            awaiting_backspace: false,
            active_has_error: false,
            started: false,
            paused: false,
            elapsed_sec: 0.0,
            char_elapsed_ms: 0.0,
            last_tick: None,
            last_key_instant: None,
            total_keystrokes: 0,
            error_keystrokes: 0,
            delayed_chars: 0,
            key_stats: HashMap::new(),
            last_wrong_key_id: None,
            last_ok_key_id: None,
            mascot_hop_until: None,
            current_char_slowdown_played: false,
        }
    }

    pub fn expected_char(&self) -> Option<char> {
        self.chars.get(self.cursor).copied()
    }

    pub fn progress_fraction(&self) -> f32 {
        if self.chars.is_empty() {
            0.0
        } else {
            (self.cursor as f32 / self.chars.len() as f32).clamp(0.0, 1.0)
        }
    }

    pub fn char_timer_fraction(&self, limit_ms: u64) -> f32 {
        if !self.started || limit_ms == 0 {
            return 1.0;
        }
        (1.0 - self.char_elapsed_ms / limit_ms as f32).clamp(0.0, 1.0)
    }

    pub fn tick(&mut self, char_limit_ms: u64) -> bool {
        let now = Instant::now();
        let mut slowdown_triggered = false;

        if self.started && !self.paused && self.cursor < self.chars.len() {
            if let Some(prev) = self.last_tick {
                let dt = now.duration_since(prev).as_secs_f32().min(0.25);
                self.elapsed_sec += dt;
                self.char_elapsed_ms += dt * 1000.0;
                if char_limit_ms > 0
                    && self.char_elapsed_ms >= char_limit_ms as f32
                    && !self.current_char_slowdown_played
                {
                    self.current_char_slowdown_played = true;
                    slowdown_triggered = true;
                }
            }
            self.last_tick = Some(now);
        } else {
            self.last_tick = None;
        }

        if let Some((_, ts)) = self.last_wrong_key_id {
            if now.duration_since(ts).as_millis() > 220 {
                self.last_wrong_key_id = None;
            }
        }
        if let Some((_, ts)) = self.last_ok_key_id {
            if now.duration_since(ts).as_millis() > 110 {
                self.last_ok_key_id = None;
            }
        }
        slowdown_triggered
    }

    pub fn live_wpm(&self) -> f32 {
        if self.elapsed_sec < 0.4 {
            return 0.0;
        }
        ((self.cursor as f32 / 5.0) / (self.elapsed_sec / 60.0)).max(0.0)
    }

    pub fn live_cpm(&self) -> f32 {
        if self.elapsed_sec < 0.4 {
            return 0.0;
        }
        (self.cursor as f32 / (self.elapsed_sec / 60.0)).max(0.0)
    }

    pub fn live_kpm(&self) -> f32 {
        if self.elapsed_sec < 0.4 {
            return 0.0;
        }
        (self.total_keystrokes as f32 / (self.elapsed_sec / 60.0)).max(0.0)
    }

    pub fn live_net_wpm(&self) -> f32 {
        if self.elapsed_sec < 0.4 {
            return 0.0;
        }
        let err_chars = self.states.iter().filter(|&&s| s == CharStatus::Error).count() as f32;
        (((self.cursor as f32 - err_chars).max(0.0) / 5.0) / (self.elapsed_sec / 60.0)).max(0.0)
    }

    pub fn live_accuracy_pct(&self) -> f32 {
        if self.total_keystrokes == 0 {
            return 100.0;
        }
        let ok = self.total_keystrokes.saturating_sub(self.error_keystrokes);
        (ok as f32 * 100.0 / self.total_keystrokes as f32).clamp(0.0, 100.0)
    }

    pub fn live_errors_pct(&self) -> f32 {
        100.0 - self.live_accuracy_pct()
    }

    pub fn live_slowdown_pct(&self) -> f32 {
        if self.cursor == 0 {
            return 0.0;
        }
        (self.delayed_chars as f32 * 100.0 / self.cursor as f32).clamp(0.0, 100.0)
    }

    /// Universal RapidTyping 5.5 Backspace handler:
    /// Works across ALL courses (unless `disable_backspace` is explicitly turned on):
    /// 1. If paused -> resumes.
    /// 2. If `awaiting_backspace` (Experienced) -> clears error prompt on current char.
    /// 3. If `active_has_error` (Intro/Beginner) -> clears red state on current char.
    /// 4. Otherwise if `cursor > 0` -> steps backward 1 character so user can retype cleanly!
    pub fn handle_backspace(&mut self, disable_backspace: bool) -> KeyOutcome {
        if disable_backspace {
            return KeyOutcome::None;
        }
        if self.paused {
            self.paused = false;
            return KeyOutcome::None;
        }

        let now = Instant::now();
        self.last_ok_key_id = Some(("Backspace", now));

        if self.awaiting_backspace {
            self.awaiting_backspace = false;
            self.active_has_error = false;
            if self.cursor < self.states.len() {
                self.states[self.cursor] = CharStatus::Pending;
            }
            self.char_elapsed_ms = 0.0;
            return KeyOutcome::BackspaceStep;
        }

        if self.active_has_error {
            self.active_has_error = false;
            if self.cursor < self.states.len() {
                self.states[self.cursor] = CharStatus::Pending;
            }
            return KeyOutcome::BackspaceStep;
        }

        if self.cursor > 0 {
            self.cursor -= 1;
            self.states[self.cursor] = CharStatus::Pending;
            self.active_has_error = false;
            self.char_elapsed_ms = 0.0;
            self.current_char_slowdown_played = false;
            return KeyOutcome::BackspaceStep;
        }

        KeyOutcome::None
    }

    pub fn handle_char(
        &mut self,
        typed: char,
        error_behavior: ErrorBehavior,
        char_limit_ms: u64,
        pressed_key_id: Option<&'static str>,
    ) -> KeyOutcome {
        if self.cursor >= self.chars.len() {
            return KeyOutcome::None;
        }
        if self.paused {
            self.paused = false;
            return KeyOutcome::None;
        }

        let now = Instant::now();
        if !self.started {
            self.started = true;
            self.last_tick = Some(now);
            self.last_key_instant = Some(now);
        }

        if self.awaiting_backspace {
            self.total_keystrokes += 1;
            self.error_keystrokes += 1;
            if let Some(id) = pressed_key_id {
                self.last_wrong_key_id = Some((id, now));
            }
            return KeyOutcome::Wrong;
        }

        let target = self.chars[self.cursor];
        let delay_ms = self
            .last_key_instant
            .map(|t| now.duration_since(t).as_millis() as u64)
            .unwrap_or(0);
        let was_delayed =
            char_limit_ms > 0 && self.cursor > 0 && self.char_elapsed_ms >= char_limit_ms as f32;

        self.total_keystrokes += 1;
        let stat = self.key_stats.entry(target.to_string()).or_default();

        if typed == target {
            stat.hits += 1;
            stat.total_delay_ms += delay_ms;
            if was_delayed {
                stat.delays += 1;
                self.delayed_chars += 1;
            }

            self.states[self.cursor] = if self.active_has_error {
                CharStatus::Error
            } else if was_delayed {
                CharStatus::Delayed
            } else {
                CharStatus::Correct
            };

            self.active_has_error = false;
            self.cursor += 1;
            self.char_elapsed_ms = 0.0;
            self.current_char_slowdown_played = false;
            self.last_key_instant = Some(now);

            if let Some(id) = pressed_key_id {
                self.last_ok_key_id = Some((id, now));
            }
            if self.cursor % 4 == 0 {
                self.mascot_hop_until = Some(now + Duration::from_millis(260));
            }

            if self.cursor >= self.chars.len() {
                KeyOutcome::Completed
            } else {
                KeyOutcome::Correct { is_space: typed == ' ' }
            }
        } else {
            stat.errors += 1;
            self.error_keystrokes += 1;
            if let Some(id) = pressed_key_id {
                self.last_wrong_key_id = Some((id, now));
            }

            match error_behavior {
                ErrorBehavior::TypeRightChar => {
                    self.active_has_error = true;
                    KeyOutcome::Wrong
                }
                ErrorBehavior::CorrectWithBksp => {
                    self.active_has_error = true;
                    self.awaiting_backspace = true;
                    self.states[self.cursor] = CharStatus::Error;
                    KeyOutcome::Wrong
                }
                ErrorBehavior::ContinueOnError => {
                    self.states[self.cursor] = CharStatus::Error;
                    self.active_has_error = false;
                    self.cursor += 1;
                    self.char_elapsed_ms = 0.0;
                    self.current_char_slowdown_played = false;
                    self.last_key_instant = Some(now);
                    if self.cursor >= self.chars.len() {
                        KeyOutcome::Completed
                    } else {
                        KeyOutcome::Wrong
                    }
                }
            }
        }
    }

    pub fn build_result(&self, student_id: &str, course: &Course, lesson: &Lesson) -> LessonResult {
        let secs = self.elapsed_sec.max(1.0);
        let mins = secs / 60.0;
        let total_chars = self.chars.len().max(1);
        let error_chars = self.states.iter().filter(|&&s| s == CharStatus::Error).count();
        let correct_chars = total_chars.saturating_sub(error_chars);

        let wpm = (total_chars as f32 / 5.0) / mins;
        let net_wpm = ((correct_chars as f32 / 5.0) / mins).max(0.0);
        let cpm = total_chars as f32 / mins;
        let kpm = self.total_keystrokes as f32 / mins;

        let accuracy_pct = self.live_accuracy_pct();
        let errors_pct = 100.0 - accuracy_pct;
        let slowdown_pct =
            (self.delayed_chars as f32 * 100.0 / total_chars as f32).clamp(0.0, 100.0);

        let (overall_pct, rating) =
            evaluate_rating(net_wpm, accuracy_pct, course.goal_wpm, course.max_error_pct);

        LessonResult {
            id: format!("res-{}", Utc::now().timestamp_millis()),
            student_id: student_id.to_string(),
            course_id: course.id.clone(),
            course_name: course.name.clone(),
            lesson_id: lesson.id.clone(),
            lesson_label: lesson.display_label(),
            timestamp: Utc::now().timestamp(),
            duration_sec: secs,
            total_chars,
            correct_chars,
            error_chars,
            total_keystrokes: self.total_keystrokes,
            error_keystrokes: self.error_keystrokes,
            delayed_chars: self.delayed_chars,
            wpm,
            net_wpm,
            cpm,
            kpm,
            accuracy_pct,
            errors_pct,
            slowdown_pct,
            overall_pct,
            rating,
            key_stats: self.key_stats.clone(),
        }
    }
}
