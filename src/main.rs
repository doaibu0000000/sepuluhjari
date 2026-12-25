#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod courses;
mod hands;
mod keyboard;
mod model;
mod sound;
mod storage;
mod typing_engine;
mod ui;

use crate::courses::builtin_courses;
use crate::hands::HandAnimState;
use crate::keyboard::{KeyCap, build_main_keys, build_numpad_keys, resolve_key_guide};
use crate::model::{
    AppTab, Course, CourseLevel, ErrorBehavior, Lesson, LessonResult, LessonViewMode,
    PersistedState, StudentProfile,
};
use crate::sound::SoundEngine;
use crate::typing_engine::{KeyOutcome, TypingSession};
use crate::ui::canvas::show_canvas;
use crate::ui::editor_view::{EditorAction, EditorState, show_editor_view};
use crate::ui::hint_bar::{HintBarAction, show_hint_bar};
use crate::ui::keyboard_view::show_keyboard;
use crate::ui::options_modal::{OptionsAction, show_options_dialog};
use crate::ui::result_view::{ResultAction, ResultTab, show_result_overlay};
use crate::ui::statistics_view::{StatsAction, StatsChartMode, show_statistics_view};
use crate::ui::titlebar::{OptionsDialogKind, TitleBarAction, show_titlebar};
use crate::ui::toolbar::{ToolbarAction, ToolbarPopup, show_toolbar};
use chrono::Utc;
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Key, Margin, ViewportCommand};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

const ICON_PNG_BYTES: &[u8] = include_bytes!("../assets/icon.png");

struct SepuluhJariApp {
    persisted: PersistedState,
    builtin: Vec<Course>,
    main_keys: Vec<KeyCap>,
    numpad_keys: Vec<KeyCap>,
    sound: SoundEngine,

    active_tab: AppTab,
    menu_open: bool,
    toolbar_popup: ToolbarPopup,
    active_dialog: Option<OptionsDialogKind>,
    new_student_buf: String,

    session: TypingSession,
    hand_anim: HandAnimState,
    latest_result: Option<LessonResult>,
    result_tab: ResultTab,
    stats_chart_mode: StatsChartMode,
    editor: EditorState,

    app_icon_tex: Option<egui::TextureHandle>,
    start_instant: Instant,
    last_frame_instant: Instant,
}

impl SepuluhJariApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_windows_fonts(&cc.egui_ctx);

        let mut visuals = egui::Visuals::light();
        visuals.window_corner_radius = CornerRadius::same(4);
        cc.egui_ctx.set_visuals(visuals);

        let app_icon_tex = load_egui_icon(&cc.egui_ctx);

        let persisted = storage::load_state();
        let builtin = builtin_courses();
        let all_courses = merge_courses(&builtin, &persisted);
        let editor = EditorState::from_courses(&all_courses);

        let initial_text = find_active_lesson(&all_courses, &persisted)
            .1
            .text
            .clone();

        Self {
            persisted,
            builtin,
            main_keys: build_main_keys(),
            numpad_keys: build_numpad_keys(),
            sound: SoundEngine::new(),
            active_tab: AppTab::Lesson,
            menu_open: false,
            toolbar_popup: ToolbarPopup::None,
            active_dialog: None,
            new_student_buf: String::new(),
            session: TypingSession::new(&initial_text),
            hand_anim: HandAnimState::default(),
            latest_result: None,
            result_tab: ResultTab::Results,
            stats_chart_mode: StatsChartMode::Wpm,
            editor,
            app_icon_tex,
            start_instant: Instant::now(),
            last_frame_instant: Instant::now(),
        }
    }

    fn all_courses(&self) -> Vec<Course> {
        merge_courses(&self.builtin, &self.persisted)
    }

    fn active_student_name(&self) -> String {
        self.persisted
            .students
            .iter()
            .find(|s| s.id == self.persisted.active_student_id)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "agung".into())
    }

    fn restart_lesson(&mut self, courses: &[Course]) {
        let (_, lesson) = find_active_lesson(courses, &self.persisted);
        self.session = TypingSession::new(&lesson.text);
        self.latest_result = None;
        self.result_tab = ResultTab::Results;
    }

    fn persist(&self) {
        storage::save_state(&self.persisted);
    }

    fn next_lesson_ids(&self, courses: &[Course]) -> Option<(String, String)> {
        let c_idx = courses
            .iter()
            .position(|c| c.id == self.persisted.active_course_id)
            .unwrap_or(0);
        let course = &courses[c_idx];
        let l_idx = course
            .lessons
            .iter()
            .position(|l| l.id == self.persisted.active_lesson_id)
            .unwrap_or(0);
        if l_idx + 1 < course.lessons.len() {
            return Some((course.id.clone(), course.lessons[l_idx + 1].id.clone()));
        }
        if c_idx + 1 < courses.len() && !courses[c_idx + 1].lessons.is_empty() {
            return Some((
                courses[c_idx + 1].id.clone(),
                courses[c_idx + 1].lessons[0].id.clone(),
            ));
        }
        None
    }

    fn handle_typing_input(&mut self, ctx: &egui::Context, course: &Course, lesson: &Lesson) {
        if self.active_tab != AppTab::Lesson
            || self.latest_result.is_some()
            || self.active_dialog.is_some()
            || self.menu_open
            || !matches!(self.toolbar_popup, ToolbarPopup::None)
        {
            return;
        }

        let events = ctx.input(|i| i.events.clone());
        let mut completed = false;

        for ev in events {
            match ev {
                egui::Event::Key {
                    key: Key::R,
                    pressed: true,
                    modifiers,
                    ..
                } if modifiers.ctrl || modifiers.command => {
                    self.session = TypingSession::new(&lesson.text);
                    return;
                }
                egui::Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => {
                    if self.session.started {
                        self.session.paused = !self.session.paused;
                    }
                    return;
                }
                egui::Event::Key {
                    key: Key::Backspace,
                    pressed: true,
                    ..
                } => {
                    let out = self.session.handle_backspace(course.error_behavior);
                    if out == KeyOutcome::BackspaceFixed {
                        self.sound.play_key(false, self.persisted.settings.sound_enabled, self.persisted.settings.sound_volume);
                    }
                }
                egui::Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } => {
                    if self.session.expected_char() == Some('\n') || self.session.awaiting_backspace {
                        let out = self.session.handle_char(
                            '\n',
                            course.error_behavior,
                            self.persisted.settings.char_delay_limit_ms,
                            Some("Enter"),
                        );
                        self.dispatch_outcome(out, &mut completed);
                    }
                }
                egui::Event::Key {
                    key: Key::Tab,
                    pressed: true,
                    ..
                } => {
                    if self.session.expected_char() == Some('\t') || self.session.awaiting_backspace {
                        let out = self.session.handle_char(
                            '\t',
                            course.error_behavior,
                            self.persisted.settings.char_delay_limit_ms,
                            Some("Tab"),
                        );
                        self.dispatch_outcome(out, &mut completed);
                    }
                }
                egui::Event::Text(text) => {
                    for ch in text.chars() {
                        if ch.is_control() {
                            continue;
                        }
                        let key_id = self.char_to_key_id(ch, lesson.is_numpad);
                        let out = self.session.handle_char(
                            ch,
                            course.error_behavior,
                            self.persisted.settings.char_delay_limit_ms,
                            key_id,
                        );
                        self.dispatch_outcome(out, &mut completed);
                        if completed {
                            break;
                        }
                    }
                }
                _ => {}
            }
            if completed {
                break;
            }
        }

        if completed {
            let res = self.session.build_result(&self.persisted.active_student_id, course, lesson);
            let is_good = matches!(
                res.rating,
                crate::model::OverallRating::Good | crate::model::OverallRating::Excellent
            );
            self.sound.play_result(
                is_good,
                self.persisted.settings.sound_enabled,
                self.persisted.settings.sound_volume,
            );
            self.persisted.results.push(res.clone());
            self.latest_result = Some(res);
            self.result_tab = ResultTab::Results;
            self.persist();
        }
    }

    fn dispatch_outcome(&self, outcome: KeyOutcome, completed: &mut bool) {
        let en = self.persisted.settings.sound_enabled;
        let vol = self.persisted.settings.sound_volume;
        match outcome {
            KeyOutcome::Correct { is_space } => self.sound.play_key(is_space, en, vol),
            KeyOutcome::Wrong => self.sound.play_error(en, vol),
            KeyOutcome::Completed => *completed = true,
            KeyOutcome::BackspaceFixed | KeyOutcome::None => {}
        }
    }

    fn char_to_key_id(&self, ch: char, prefer_numpad: bool) -> Option<&'static str> {
        if prefer_numpad {
            if let Some(nk) = self.numpad_keys.iter().find(|k| k.ch == Some(ch)) {
                return Some(nk.id);
            }
        }
        self.main_keys
            .iter()
            .find(|k| k.ch == Some(ch) || k.shift_ch == Some(ch))
            .map(|k| k.id)
    }
}

impl eframe::App for SepuluhJariApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame_instant).as_secs_f32().clamp(0.001, 0.1);
        self.last_frame_instant = now;
        let anim_time = self.start_instant.elapsed().as_secs_f64();

        let courses = self.all_courses();
        let (active_course, active_lesson) = {
            let (c, l) = find_active_lesson(&courses, &self.persisted);
            (c.clone(), l.clone())
        };

        // Tick typing timer & single-char yellow bar
        if self.active_tab == AppTab::Lesson && self.latest_result.is_none() {
            if self.session.tick(self.persisted.settings.char_delay_limit_ms) {
                self.sound.play_slowdown(
                    self.persisted.settings.sound_enabled,
                    self.persisted.settings.sound_volume,
                );
            }
            self.handle_typing_input(&ctx, &active_course, &active_lesson);
        }

        // Smooth continuous repaint for clock, single-char bar, animated hands & clouds
        ctx.request_repaint_after(std::time::Duration::from_millis(16));

        let accent = self.persisted.settings.titlebar_accent;
        let frame_col = Color32::from_rgb(accent[0], accent[1], accent[2]);

        // ===== 1. TOP DARK TITLEBAR (45px, exact RapidTyping 5.5!) =====
        let student_name = self.active_student_name();
        let tb_action = egui::Panel::top("rt_titlebar")
            .exact_size(45.0)
            .frame(egui::Frame::NONE.fill(frame_col))
            .show(ui, |ui| {
                show_titlebar(
                    ui,
                    self.active_tab,
                    &student_name,
                    accent,
                    self.persisted.settings.language,
                    &mut self.menu_open,
                    self.app_icon_tex.as_ref(),
                )
            })
            .inner;

        match tb_action {
            TitleBarAction::SelectTab(tab) => {
                self.active_tab = tab;
                self.toolbar_popup = ToolbarPopup::None;
                if tab == AppTab::Editor {
                    self.editor.load_lesson(&active_course.id, &active_lesson);
                }
            }
            TitleBarAction::OpenDialog(kind) => {
                self.active_dialog = Some(kind);
            }
            TitleBarAction::Exit => {
                self.persist();
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            TitleBarAction::None => {}
        }

        // Outer 7px RapidTyping charcoal window frame border around remaining content!
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(frame_col).inner_margin(Margin {
                left: 7,
                right: 7,
                top: 0,
                bottom: 7,
            }))
            .show(ui, |ui| {
                match self.active_tab {
                    AppTab::Lesson => {
                        let completed_ids: HashSet<String> = self
                            .persisted
                            .results
                            .iter()
                            .filter(|r| r.student_id == self.persisted.active_student_id)
                            .map(|r| r.lesson_id.clone())
                            .collect();

                        // Lesson Toolbar (42px)
                        let toolbar_act = egui::Panel::top("rt_lesson_toolbar")
                            .exact_size(42.0)
                            .frame(egui::Frame::NONE)
                            .show(ui, |ui| {
                                show_toolbar(
                                    ui,
                                    &courses,
                                    &active_course,
                                    &active_lesson,
                                    &completed_ids,
                                    &self.session,
                                    &self.persisted.settings,
                                    &mut self.toolbar_popup,
                                )
                            })
                            .inner;

                        match toolbar_act {
                            ToolbarAction::SelectCourse(cid) => {
                                if let Some(c) = courses.iter().find(|c| c.id == cid) {
                                    self.persisted.active_course_id = c.id.clone();
                                    if let Some(first) = c.lessons.first() {
                                        self.persisted.active_lesson_id = first.id.clone();
                                    }
                                    self.restart_lesson(&courses);
                                    self.persist();
                                }
                            }
                            ToolbarAction::SelectLesson(lid) => {
                                self.persisted.active_lesson_id = lid;
                                self.restart_lesson(&courses);
                                self.persist();
                            }
                            ToolbarAction::AddMoreCourses => {
                                self.active_tab = AppTab::Editor;
                            }
                            ToolbarAction::TogglePause => {
                                if self.session.started {
                                    self.session.paused = !self.session.paused;
                                } else {
                                    self.session.started = true;
                                    self.session.paused = false;
                                }
                            }
                            ToolbarAction::Restart => {
                                self.restart_lesson(&courses);
                            }
                            ToolbarAction::SetSpeedUnit(u) => {
                                self.persisted.settings.speed_unit = u;
                                self.persist();
                            }
                            ToolbarAction::SetAccuracyUnit(u) => {
                                self.persisted.settings.accuracy_unit = u;
                                self.persist();
                            }
                            ToolbarAction::SetTimeMode(m) => {
                                self.persisted.settings.time_mode = m;
                                self.persist();
                            }
                            ToolbarAction::None => {}
                        }

                        // Resolve active key guide (including Shift & Back Space!)
                        let guide = resolve_key_guide(
                            &self.main_keys,
                            &self.numpad_keys,
                            self.session.expected_char(),
                            active_lesson.is_numpad,
                            self.session.awaiting_backspace,
                        );

                        // Bottom Keyboard Dock (responsive height ~235px)
                        if self.persisted.settings.show_keyboard {
                            let kb_h = (ui.available_height() * 0.34).clamp(215.0, 275.0);
                            egui::Panel::bottom("rt_keyboard_dock")
                                .exact_size(kb_h)
                                .frame(egui::Frame::NONE)
                                .show(ui, |ui| {
                                    show_keyboard(
                                        ui,
                                        &self.main_keys,
                                        &self.numpad_keys,
                                        guide.as_ref(),
                                        &self.session,
                                        &self.persisted.settings,
                                        &mut self.hand_anim,
                                        dt,
                                    );
                                });
                        }

                        // Finger Hint Bar (42px white bar directly above keyboard)
                        let hint_act = egui::Panel::bottom("rt_hint_bar")
                            .exact_size(42.0)
                            .frame(egui::Frame::NONE)
                            .show(ui, |ui| {
                                show_hint_bar(
                                    ui,
                                    &active_course,
                                    &self.session,
                                    guide.as_ref(),
                                    &self.persisted.settings,
                                )
                            })
                            .inner;
                        if matches!(hint_act, HintBarAction::ToggleSound) {
                            self.persisted.settings.sound_enabled = !self.persisted.settings.sound_enabled;
                            self.persist();
                        }

                        // Scenic Main Typing Canvas fills remaining central space
                        egui::CentralPanel::default()
                            .frame(egui::Frame::NONE)
                            .show(ui, |ui| {
                                if show_canvas(
                                    ui,
                                    &active_course,
                                    &self.session,
                                    &self.persisted.settings,
                                    anim_time,
                                ) {
                                    self.session.paused = false;
                                }
                            });
                    }
                    AppTab::Statistics => {
                        let student_results: Vec<LessonResult> = self
                            .persisted
                            .results
                            .iter()
                            .filter(|r| r.student_id == self.persisted.active_student_id)
                            .cloned()
                            .collect();
                        let st_act = show_statistics_view(
                            ui,
                            &student_name,
                            &student_results,
                            self.persisted.settings.language,
                            &mut self.stats_chart_mode,
                        );
                        match st_act {
                            StatsAction::ClearHistory => {
                                let sid = self.persisted.active_student_id.clone();
                                self.persisted.results.retain(|r| r.student_id != sid);
                                self.persist();
                            }
                            StatsAction::ExportCsv => {
                                if let Some(path) = rfd::FileDialog::new()
                                    .set_file_name("sepuluh_jari_statistics.csv")
                                    .add_filter("CSV", &["csv"])
                                    .save_file()
                                {
                                    let _ = storage::export_results_csv(&student_results, &path);
                                }
                            }
                            StatsAction::None => {}
                        }
                    }
                    AppTab::Editor => {
                        let ed_act = show_editor_view(
                            ui,
                            &courses,
                            &mut self.editor,
                            self.persisted.settings.language,
                        );
                        match ed_act {
                            EditorAction::SaveLesson {
                                course_id,
                                lesson,
                                is_custom_course,
                            } => {
                                if is_custom_course {
                                    if let Some(c) = self.persisted.custom_courses.iter_mut().find(|c| c.id == course_id) {
                                        if let Some(l) = c.lessons.iter_mut().find(|l| l.id == lesson.id) {
                                            *l = lesson;
                                        }
                                    }
                                } else {
                                    self.persisted.edited_lessons.insert(lesson.id.clone(), lesson);
                                }
                                self.persist();
                            }
                            EditorAction::AddCourse(name) => {
                                let cid = format!("custom-course-{}", Utc::now().timestamp_millis());
                                let lid = format!("custom-lesson-{}", Utc::now().timestamp_millis());
                                let first_lesson = Lesson {
                                    id: lid.clone(),
                                    section: "Custom".into(),
                                    name: "Lesson 1".into(),
                                    text: "f j d k a s l ; latihan mengetik sepuluh jari".into(),
                                    is_numpad: false,
                                    is_custom: true,
                                };
                                self.persisted.custom_courses.push(Course {
                                    id: cid.clone(),
                                    name,
                                    description: "User custom course".into(),
                                    level: CourseLevel::Beginner,
                                    view_mode: LessonViewMode::OneLineStaticCursor,
                                    error_behavior: ErrorBehavior::TypeRightChar,
                                    goal_wpm: 30,
                                    max_error_pct: 5.0,
                                    max_slowdown_pct: 10.0,
                                    show_speed_in_toolbar: true,
                                    show_accuracy_in_toolbar: true,
                                    base_position_hint: true,
                                    duration_limit_sec: 120,
                                    lessons: vec![first_lesson.clone()],
                                    is_custom: true,
                                });
                                self.editor.load_lesson(&cid, &first_lesson);
                                self.persist();
                            }
                            EditorAction::AddLesson { course_id, name, text } => {
                                let target_cid = if self.persisted.custom_courses.iter().any(|c| c.id == course_id) {
                                    course_id
                                } else if let Some(existing) = self.persisted.custom_courses.first() {
                                    existing.id.clone()
                                } else {
                                    let cid = format!("custom-course-{}", Utc::now().timestamp_millis());
                                    self.persisted.custom_courses.push(Course {
                                        id: cid.clone(),
                                        name: "Custom Course".into(),
                                        description: "User custom course".into(),
                                        level: CourseLevel::Beginner,
                                        view_mode: LessonViewMode::OneLineStaticCursor,
                                        error_behavior: ErrorBehavior::TypeRightChar,
                                        goal_wpm: 30,
                                        max_error_pct: 5.0,
                                        max_slowdown_pct: 10.0,
                                        show_speed_in_toolbar: true,
                                        show_accuracy_in_toolbar: true,
                                        base_position_hint: true,
                                        duration_limit_sec: 120,
                                        lessons: Vec::new(),
                                        is_custom: true,
                                    });
                                    cid
                                };
                                let new_l = Lesson {
                                    id: format!("custom-lesson-{}", Utc::now().timestamp_millis()),
                                    section: "Custom".into(),
                                    name,
                                    text,
                                    is_numpad: false,
                                    is_custom: true,
                                };
                                if let Some(c) = self.persisted.custom_courses.iter_mut().find(|c| c.id == target_cid) {
                                    c.lessons.push(new_l.clone());
                                }
                                self.editor.load_lesson(&target_cid, &new_l);
                                self.persist();
                            }
                            EditorAction::ImportTxt => {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("Text files", &["txt"])
                                    .pick_file()
                                {
                                    if let Ok(content) = std::fs::read_to_string(&path) {
                                        let cleaned = content.replace("\r\n", "\n").trim().to_string();
                                        if !cleaned.is_empty() {
                                            let title = path
                                                .file_stem()
                                                .and_then(|s| s.to_str())
                                                .unwrap_or("Imported Lesson")
                                                .to_string();
                                            let target_cid = if let Some(c) = self.persisted.custom_courses.first() {
                                                c.id.clone()
                                            } else {
                                                let cid = format!("custom-course-{}", Utc::now().timestamp_millis());
                                                self.persisted.custom_courses.push(Course {
                                                    id: cid.clone(),
                                                    name: "Imported Courses".into(),
                                                    description: "Imported text lessons".into(),
                                                    level: CourseLevel::Advanced,
                                                    view_mode: LessonViewMode::MultiLineText,
                                                    error_behavior: ErrorBehavior::CorrectWithBksp,
                                                    goal_wpm: 40,
                                                    max_error_pct: 4.0,
                                                    max_slowdown_pct: 8.0,
                                                    show_speed_in_toolbar: true,
                                                    show_accuracy_in_toolbar: true,
                                                    base_position_hint: false,
                                                    duration_limit_sec: 240,
                                                    lessons: Vec::new(),
                                                    is_custom: true,
                                                });
                                                cid
                                            };
                                            let new_l = Lesson {
                                                id: format!("custom-lesson-{}", Utc::now().timestamp_millis()),
                                                section: "Imported".into(),
                                                name: title,
                                                text: cleaned,
                                                is_numpad: false,
                                                is_custom: true,
                                            };
                                            if let Some(c) = self.persisted.custom_courses.iter_mut().find(|c| c.id == target_cid) {
                                                c.lessons.push(new_l.clone());
                                            }
                                            self.editor.load_lesson(&target_cid, &new_l);
                                            self.persist();
                                        }
                                    }
                                }
                            }
                            EditorAction::DeleteCourse(cid) => {
                                self.persisted.custom_courses.retain(|c| c.id != cid);
                                if self.persisted.active_course_id == cid {
                                    self.persisted.active_course_id = self.builtin[0].id.clone();
                                    self.persisted.active_lesson_id = self.builtin[0].lessons[0].id.clone();
                                }
                                self.persist();
                            }
                            EditorAction::DeleteLesson { course_id, lesson_id } => {
                                if let Some(c) = self.persisted.custom_courses.iter_mut().find(|c| c.id == course_id) {
                                    c.lessons.retain(|l| l.id != lesson_id);
                                }
                                self.persist();
                            }
                            EditorAction::PracticeNow { course_id, lesson_id } => {
                                self.persisted.active_course_id = course_id;
                                self.persisted.active_lesson_id = lesson_id;
                                let updated_courses = self.all_courses();
                                self.restart_lesson(&updated_courses);
                                self.active_tab = AppTab::Lesson;
                                self.persist();
                            }
                            EditorAction::None => {}
                        }
                    }
                }
            });

        // ===== LESSON RESULTS MODAL OVERLAY =====
        if let Some(res) = self.latest_result.clone() {
            let next_ids = self.next_lesson_ids(&courses);
            let res_act = show_result_overlay(
                &ctx,
                &res,
                next_ids.is_some(),
                self.persisted.settings.language,
                &mut self.result_tab,
            );
            match res_act {
                ResultAction::TryAgain => {
                    self.restart_lesson(&courses);
                }
                ResultAction::GoOn => {
                    if let Some((cid, lid)) = next_ids {
                        self.persisted.active_course_id = cid;
                        self.persisted.active_lesson_id = lid;
                        self.restart_lesson(&courses);
                        self.persist();
                    }
                }
                ResultAction::ViewStatistics => {
                    self.latest_result = None;
                    self.active_tab = AppTab::Statistics;
                }
                ResultAction::None => {}
            }
        }

        // ===== OPTIONS DIALOG =====
        let prev_settings_json = serde_json::to_string(&self.persisted.settings).ok();
        let opt_act = show_options_dialog(
            &ctx,
            &mut self.active_dialog,
            &mut self.persisted.settings,
            &self.persisted.students,
            &self.persisted.active_student_id,
            &mut self.new_student_buf,
            &self.sound,
            self.app_icon_tex.as_ref(),
        );
        match opt_act {
            OptionsAction::SelectStudent(sid) => {
                self.persisted.active_student_id = sid;
                self.persist();
            }
            OptionsAction::AddStudent(name) => {
                let sid = format!("student-{}", Utc::now().timestamp_millis());
                self.persisted.students.push(StudentProfile {
                    id: sid.clone(),
                    name,
                    group: "Default".into(),
                    created_at: Utc::now().timestamp(),
                });
                self.persisted.active_student_id = sid;
                self.persist();
            }
            OptionsAction::None => {
                if serde_json::to_string(&self.persisted.settings).ok() != prev_settings_json {
                    self.persist();
                }
            }
        }
    }
}

fn merge_courses(builtin: &[Course], persisted: &PersistedState) -> Vec<Course> {
    let mut out: Vec<Course> = builtin
        .iter()
        .map(|c| {
            let mut cc = c.clone();
            for l in &mut cc.lessons {
                if let Some(edited) = persisted.edited_lessons.get(&l.id) {
                    *l = edited.clone();
                }
            }
            cc
        })
        .collect();
    out.extend(persisted.custom_courses.iter().cloned());
    out
}

fn find_active_lesson<'a>(courses: &'a [Course], persisted: &PersistedState) -> (&'a Course, &'a Lesson) {
    let c = courses
        .iter()
        .find(|c| c.id == persisted.active_course_id)
        .unwrap_or(&courses[0]);
    let l = c
        .lessons
        .iter()
        .find(|l| l.id == persisted.active_lesson_id)
        .unwrap_or(&c.lessons[0]);
    (c, l)
}

/// Loads Windows native `courbd.ttf` (Courier New Bold) for Monospace lesson text
/// and `segoeui.ttf`/`arial.ttf` for Proportional UI/Keyboard text — matching RapidTyping `Font.xml`!
fn install_windows_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    if let Ok(courbd) = std::fs::read("C:\\Windows\\Fonts\\courbd.ttf") {
        fonts.font_data.insert("courbd".into(), Arc::new(FontData::from_owned(courbd)));
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "courbd".into());
    }

    for path in ["C:\\Windows\\Fonts\\segoeui.ttf", "C:\\Windows\\Fonts\\arial.ttf"] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert("win_ui".into(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "win_ui".into());
            break;
        }
    }

    ctx.set_fonts(fonts);
}

fn load_window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(ICON_PNG_BYTES).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    })
}

fn load_egui_icon(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let img = image::load_from_memory(ICON_PNG_BYTES).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let color_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
    Some(ctx.load_texture("sepuluh_jari_icon", color_img, egui::TextureOptions::LINEAR))
}

fn main() -> eframe::Result<()> {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Sepuluh Jari 5.5")
        .with_inner_size([1020.0, 815.0])
        .with_min_inner_size([880.0, 680.0])
        .with_decorations(false);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Sepuluh Jari 5.5",
        options,
        Box::new(|cc| Ok(Box::new(SepuluhJariApp::new(cc)))),
    )
}
