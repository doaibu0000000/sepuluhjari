use crate::app::state::AppState;
use crate::domain::course::{Course, CourseLevel, ErrorBehavior, Lesson, LessonViewMode};
use crate::domain::metrics::{LessonResult, OverallRating};
use crate::domain::profile::{AppTab, LanguageCode, StudentProfile};
use crate::domain::typing_engine::KeyOutcome;
use crate::infra::storage;
use crate::presentation::components::canvas::show_canvas;
use crate::presentation::components::hint_bar::show_hint_bar;
use crate::presentation::components::keyboard_view::show_keyboard;
use crate::presentation::components::titlebar::{TitleBarAction, show_titlebar};
use crate::presentation::components::toolbar::{ToolbarAction, ToolbarPopup, show_toolbar};
use crate::presentation::dialogs::about_dialog::show_about_dialog;
use crate::presentation::dialogs::course_wizard::{CourseWizardAction, show_course_wizard_dialog};
use crate::presentation::dialogs::options_dialog::{OptionsTab, show_options_dialog};
use crate::presentation::dialogs::result_dialog::{
    ResultAction, ResultBarPopup, ResultTab, show_result_view,
};
use crate::presentation::dialogs::student_dialog::{StudentDialogAction, show_student_dialog};
use crate::presentation::views::editor_view::{EditorAction, show_editor_view};
use crate::presentation::views::statistics_view::{StatsAction, show_statistics_view};
use chrono::Utc;
use egui::{Color32, Key, Margin, ViewportCommand};
use std::collections::HashSet;
use std::time::Instant;

/// Mediator / Controller coordinating frame updates, RapidTyping global shortcuts,
/// typing FSM dispatch (with universal Backspace!), and UI presentation.
pub struct SepuluhJariApp {
    pub state: AppState,
}

impl SepuluhJariApp {
    pub fn new(app_icon_tex: Option<egui::TextureHandle>) -> Self {
        Self {
            state: AppState::initialize(app_icon_tex),
        }
    }

    fn process_keyboard_events(&mut self, ctx: &egui::Context, courses: &[Course], course: &Course, lesson: &Lesson) {
        let events = ctx.input(|i| i.events.clone());

        // Handle Enter/Esc/Up/Down/Tab on full-window Results screen (`0x140064ac0`)
        if self.state.latest_result.is_some() {
            let has_next = self.state.adjacent_lesson(courses, 1).is_some();
            for ev in events {
                if let egui::Event::Key { key, pressed: true, .. } = ev {
                    match key {
                        Key::Escape => {
                            self.state.restart_lesson(courses);
                            return;
                        }
                        Key::ArrowUp | Key::ArrowDown | Key::Tab if has_next => {
                            self.state.result_go_next = !self.state.result_go_next;
                            return;
                        }
                        Key::Enter => {
                            if self.state.result_go_next && has_next {
                                if let Some((cid, lid)) = self.state.adjacent_lesson(courses, 1) {
                                    self.state.persisted.active_course_id = cid;
                                    self.state.persisted.active_lesson_id = lid;
                                    self.state.restart_lesson(courses);
                                    self.state.persist();
                                }
                            } else {
                                self.state.restart_lesson(courses);
                            }
                            return;
                        }
                        _ => {}
                    }
                }
            }
            return;
        }

        // Global shortcuts (work even when popups aren't open, unless typing in a modal/editor text field)
        let in_text_editor = self.state.active_tab == AppTab::Editor || self.state.has_modal_open();
        for ev in &events {
            if let egui::Event::Key { key, pressed: true, modifiers, .. } = ev {
                if modifiers.ctrl || modifiers.command {
                    match key {
                        Key::Num1 => { self.state.active_tab = AppTab::Lesson; self.state.toolbar_popup = ToolbarPopup::None; return; }
                        Key::Num2 => { self.state.active_tab = AppTab::Statistics; self.state.toolbar_popup = ToolbarPopup::None; return; }
                        Key::Num3 => {
                            self.state.active_tab = AppTab::Editor;
                            self.state.toolbar_popup = ToolbarPopup::None;
                            self.state.editor.load_lesson(&course.id, lesson);
                            return;
                        }
                        Key::O => { self.state.options_dialog = Some(OptionsTab::Keyboard); return; }
                        Key::K => {
                            self.state.persisted.settings.show_keyboard = !self.state.persisted.settings.show_keyboard;
                            self.state.persist();
                            return;
                        }
                        Key::L => { self.state.student_dialog_open = true; return; }
                        Key::R if self.state.active_tab == AppTab::Lesson && !in_text_editor => {
                            self.state.restart_lesson(courses);
                            return;
                        }
                        _ => {}
                    }
                } else {
                    match key {
                        Key::F1 => { self.state.about_dialog_open = true; return; }
                        Key::F5 if self.state.active_tab == AppTab::Lesson && !in_text_editor => {
                            if self.state.session.started {
                                self.state.session.paused = !self.state.session.paused;
                            } else {
                                self.state.session.started = true;
                            }
                            return;
                        }
                        Key::F6 if self.state.active_tab == AppTab::Lesson && !in_text_editor => {
                            if let Some((cid, lid)) = self.state.adjacent_lesson(courses, -1) {
                                self.state.persisted.active_course_id = cid;
                                self.state.persisted.active_lesson_id = lid;
                                self.state.restart_lesson(courses);
                                self.state.persist();
                            }
                            return;
                        }
                        Key::F7 if self.state.active_tab == AppTab::Lesson && !in_text_editor => {
                            if let Some((cid, lid)) = self.state.adjacent_lesson(courses, 1) {
                                self.state.persisted.active_course_id = cid;
                                self.state.persisted.active_lesson_id = lid;
                                self.state.restart_lesson(courses);
                                self.state.persist();
                            }
                            return;
                        }
                        Key::F8 if self.state.active_tab == AppTab::Lesson && !in_text_editor => {
                            self.state.restart_lesson(courses);
                            return;
                        }
                        Key::F9 => {
                            self.state.persisted.settings.show_keyboard = !self.state.persisted.settings.show_keyboard;
                            self.state.persist();
                            return;
                        }
                        Key::F11 => {
                            let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_max));
                            return;
                        }
                        _ => {}
                    }
                }
            }
        }

        // Active typing input on Current Lesson tab
        if self.state.active_tab != AppTab::Lesson
            || self.state.has_modal_open()
            || self.state.menu_open
            || self.state.volume_popup_open
            || !matches!(self.state.toolbar_popup, ToolbarPopup::None)
        {
            return;
        }

        let mut completed = false;
        let sound_en = self.state.persisted.settings.sound_enabled;
        let sound_vol = self.state.persisted.settings.sound_volume;
        let limit_ms = self.state.persisted.settings.char_delay_limit_ms;

        for ev in events {
            match ev {
                egui::Event::Key { key: Key::Escape, pressed: true, .. } => {
                    if self.state.session.started {
                        self.state.session.paused = !self.state.session.paused;
                    }
                }
                // Universal RapidTyping 5.5 Backspace (works in ALL courses!)
                egui::Event::Key { key: Key::Backspace, pressed: true, .. } => {
                    let out = self.state.session.handle_backspace(course.disable_backspace);
                    if out == KeyOutcome::BackspaceStep {
                        self.state.audio.play_key(false, sound_en, sound_vol);
                    }
                }
                egui::Event::Key { key: Key::Enter, pressed: true, .. } => {
                    if self.state.session.expected_char() == Some('\n') || self.state.session.awaiting_backspace {
                        let out = self.state.session.handle_char('\n', course.error_behavior, limit_ms, Some("Enter"));
                        self.handle_outcome(out, &mut completed);
                    }
                }
                egui::Event::Key { key: Key::Tab, pressed: true, .. } => {
                    if self.state.session.expected_char() == Some('\t') || self.state.session.awaiting_backspace {
                        let out = self.state.session.handle_char('\t', course.error_behavior, limit_ms, Some("Tab"));
                        self.handle_outcome(out, &mut completed);
                    }
                }
                egui::Event::Text(text) => {
                    for ch in text.chars() {
                        if ch.is_control() {
                            continue;
                        }
                        let key_id = self.state.layout.char_to_key_id(ch, lesson.is_numpad);
                        let out = self.state.session.handle_char(ch, course.error_behavior, limit_ms, key_id);
                        self.handle_outcome(out, &mut completed);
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
            let res = self.state.session.build_result(&self.state.persisted.active_student_id, course, lesson);
            let is_good = matches!(res.rating, OverallRating::Good | OverallRating::Excellent);
            self.state.audio.play_result(is_good, sound_en, sound_vol);
            self.state.result_go_next = !matches!(res.rating, OverallRating::CouldBeBetter);
            self.state.persisted.results.push(res.clone());
            self.state.latest_result = Some(res);
            self.state.result_tab = ResultTab::NextStep;
            self.state.result_bar_popup = ResultBarPopup::None;
            self.state.persist();
        }
    }

    fn handle_outcome(&self, outcome: KeyOutcome, completed: &mut bool) {
        let en = self.state.persisted.settings.sound_enabled;
        let vol = self.state.persisted.settings.sound_volume;
        match outcome {
            KeyOutcome::Correct { is_space } => self.state.audio.play_key(is_space, en, vol),
            KeyOutcome::Wrong => self.state.audio.play_error(en, vol),
            KeyOutcome::Completed => *completed = true,
            KeyOutcome::BackspaceStep | KeyOutcome::None => {}
        }
    }

    fn import_txt_lesson(&mut self) {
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
                    let target_cid = if let Some(c) = self.state.persisted.custom_courses.first() {
                        c.id.clone()
                    } else {
                        let cid = format!("custom-course-{}", Utc::now().timestamp_millis());
                        self.state.persisted.custom_courses.push(Course {
                            id: cid.clone(),
                            name: "Imported Courses".into(),
                            description: "Imported text lessons".into(),
                            language_group: "custom".into(),
                            level: CourseLevel::Advanced,
                            view_mode: LessonViewMode::MultiLineText,
                            error_behavior: ErrorBehavior::ContinueOnError,
                            disable_backspace: false,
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
                    if let Some(c) = self.state.persisted.custom_courses.iter_mut().find(|c| c.id == target_cid) {
                        c.lessons.push(new_l.clone());
                    }
                    self.state.editor.load_lesson(&target_cid, &new_l);
                    self.state.persist();
                }
            }
        }
    }

    fn create_custom_course(&mut self, name: String) -> (String, Lesson) {
        let cid = format!("custom-course-{}", Utc::now().timestamp_millis());
        let lid = format!("custom-lesson-{}", Utc::now().timestamp_millis());
        let first_lesson = Lesson {
            id: lid,
            section: "Custom".into(),
            name: "Lesson 1".into(),
            text: "f j d k a s l ; practice ten fingers smoothly every day".into(),
            is_numpad: false,
            is_custom: true,
        };
        self.state.persisted.custom_courses.push(Course {
            id: cid.clone(),
            name,
            description: "User custom course".into(),
            language_group: "custom".into(),
            level: CourseLevel::Beginner,
            view_mode: LessonViewMode::OneLineStaticCursor,
            error_behavior: ErrorBehavior::TypeRightChar,
            disable_backspace: false,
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
        self.state.persist();
        (cid, first_lesson)
    }
}

impl eframe::App for SepuluhJariApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let now = Instant::now();
        let dt = now.duration_since(self.state.last_frame_instant).as_secs_f32().clamp(0.001, 0.1);
        self.state.last_frame_instant = now;
        let anim_time = self.state.start_instant.elapsed().as_secs_f64();

        let courses = self.state.courses();
        let (active_course, active_lesson) = {
            let (c, l) = AppState::find_active(&courses, &self.state.persisted);
            (c.clone(), l.clone())
        };

        if self.state.active_tab == AppTab::Lesson
            && self.state.latest_result.is_none()
            && matches!(self.state.toolbar_popup, ToolbarPopup::None)
            && !self.state.menu_open
            && !self.state.has_modal_open()
        {
            if self.state.session.tick(self.state.persisted.settings.char_delay_limit_ms) {
                self.state.audio.play_slowdown(
                    self.state.persisted.settings.sound_enabled,
                    self.state.persisted.settings.sound_volume,
                );
            }
        } else {
            self.state.session.last_tick = None;
        }
        self.process_keyboard_events(&ctx, &courses, &active_course, &active_lesson);

        ctx.request_repaint_after(std::time::Duration::from_millis(16));

        let accent = self.state.persisted.settings.titlebar_accent;
        let frame_col = Color32::from_rgb(accent[0], accent[1], accent[2]);
        let student_name = self.state.active_student_name();

        let results_open = self.state.latest_result.is_some();

        // 1. Dark RapidTyping 45px Titlebar (hides tabs & ≡ menu when Results screen is active!)
        let tb_act = egui::Panel::top("rt_titlebar")
            .exact_size(45.0)
            .frame(egui::Frame::NONE.fill(frame_col))
            .show(ui, |ui| {
                show_titlebar(
                    ui,
                    self.state.active_tab,
                    &student_name,
                    accent,
                    self.state.persisted.settings.language,
                    self.state.persisted.settings.language_id,
                    &mut self.state.menu_open,
                    &mut self.state.menu_lang_hovered,
                    results_open,
                    self.state.app_icon_tex.as_ref(),
                )
            })
            .inner;

        match tb_act {
            TitleBarAction::SelectTab(tab) => {
                self.state.active_tab = tab;
                self.state.toolbar_popup = ToolbarPopup::None;
                if tab == AppTab::Editor {
                    self.state.editor.load_lesson(&active_course.id, &active_lesson);
                }
            }
            TitleBarAction::OpenOptions(tab) => {
                self.state.options_dialog = Some(tab);
            }
            TitleBarAction::SelectLanguage(lid) => {
                self.state.persisted.settings.language_id = lid;
                self.state.persisted.settings.language = if lid == 1057 {
                    LanguageCode::Id
                } else {
                    LanguageCode::En
                };
                self.state.persist();
            }
            TitleBarAction::OpenHelp => {
                let _ = std::process::Command::new("explorer")
                    .arg("https://github.com/doaibu0000000/sepuluhjari#readme")
                    .spawn();
            }
            TitleBarAction::OpenHomePage => {
                let _ = std::process::Command::new("explorer")
                    .arg("https://github.com/doaibu0000000/sepuluhjari")
                    .spawn();
            }
            TitleBarAction::OpenUpdate => {
                let _ = std::process::Command::new("explorer")
                    .arg("https://github.com/doaibu0000000/sepuluhjari/releases")
                    .spawn();
            }
            TitleBarAction::OpenStudents => {
                self.state.student_dialog_open = true;
            }
            TitleBarAction::OpenAbout => {
                self.state.about_dialog_open = true;
            }
            TitleBarAction::Exit => {
                self.state.persist();
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            TitleBarAction::None => {}
        }

        // 2. Outer 7px Charcoal Frame around Workspace (bottom=0 in Results mode since Results has its own dark 52px Go on bar!)
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(frame_col).inner_margin(Margin {
                left: 7,
                right: 7,
                top: 0,
                bottom: if results_open { 0 } else { 7 },
            }))
            .show(ui, |ui| {
                if let Some(res) = self.state.latest_result.clone() {
                    let next_ids = self.state.adjacent_lesson(&courses, 1);
                    let act = show_result_view(
                        ui,
                        &res,
                        &active_course,
                        next_ids.is_some(),
                        accent,
                        &mut self.state.persisted.settings,
                        &mut self.state.result_tab,
                        &mut self.state.result_go_next,
                        &mut self.state.result_bar_popup,
                        self.state.app_icon_tex.as_ref(),
                    );
                    match act {
                        ResultAction::TryAgain => self.state.restart_lesson(&courses),
                        ResultAction::GoOn => {
                            if let Some((cid, lid)) = next_ids {
                                self.state.persisted.active_course_id = cid;
                                self.state.persisted.active_lesson_id = lid;
                                self.state.restart_lesson(&courses);
                                self.state.persist();
                            }
                        }
                        ResultAction::ViewStatistics => {
                            self.state.latest_result = None;
                            self.state.result_bar_popup = ResultBarPopup::None;
                            self.state.active_tab = AppTab::Statistics;
                        }
                        ResultAction::SettingsChanged => self.state.persist(),
                        ResultAction::None => {}
                    }
                    return;
                }

                match self.state.active_tab {
                AppTab::Lesson => {
                    let completed_ids: HashSet<String> = self
                        .state
                        .persisted
                        .results
                        .iter()
                        .filter(|r| r.student_id == self.state.persisted.active_student_id)
                        .map(|r| r.lesson_id.clone())
                        .collect();

                    let toolbar_act = egui::Panel::top("rt_lesson_toolbar")
                        .exact_size(46.0)
                        .frame(egui::Frame::NONE)
                        .show(ui, |ui| {
                            show_toolbar(
                                ui,
                                &courses,
                                &active_course,
                                &active_lesson,
                                &completed_ids,
                                &self.state.session,
                                &self.state.persisted.settings,
                                &mut self.state.toolbar_popup,
                            )
                        })
                        .inner;

                    match toolbar_act {
                        ToolbarAction::SelectCourse(cid) => {
                            if let Some(c) = courses.iter().find(|c| c.id == cid) {
                                self.state.persisted.active_course_id = c.id.clone();
                                if let Some(first) = c.lessons.first() {
                                    self.state.persisted.active_lesson_id = first.id.clone();
                                }
                                self.state.restart_lesson(&courses);
                                self.state.persist();
                            }
                        }
                        ToolbarAction::SelectLesson(lid) => {
                            self.state.persisted.active_lesson_id = lid;
                            self.state.restart_lesson(&courses);
                            self.state.persist();
                        }
                        ToolbarAction::OpenAddCoursesDialog => {
                            self.state.course_wizard_open = true;
                        }
                        ToolbarAction::TogglePause => {
                            if self.state.session.started {
                                self.state.session.paused = !self.state.session.paused;
                            } else {
                                self.state.session.started = true;
                                self.state.session.paused = false;
                            }
                        }
                        ToolbarAction::Restart => {
                            self.state.restart_lesson(&courses);
                        }
                        ToolbarAction::SetSpeedUnit(u) => {
                            self.state.persisted.settings.speed_unit = u;
                            self.state.persist();
                        }
                        ToolbarAction::SetAccuracyUnit(u) => {
                            self.state.persisted.settings.accuracy_unit = u;
                            self.state.persist();
                        }
                        ToolbarAction::SetTimeMode(m) => {
                            self.state.persisted.settings.time_mode = m;
                            self.state.persist();
                        }
                        ToolbarAction::None => {}
                    }

                    let guide = self.state.layout.resolve_guide(
                        self.state.session.expected_char(),
                        active_lesson.is_numpad,
                        self.state.session.awaiting_backspace,
                    );

                    if self.state.persisted.settings.show_keyboard {
                        let kb_h = (ui.available_height() * 0.37).clamp(225.0, 320.0);
                        egui::Panel::bottom("rt_keyboard_dock")
                            .exact_size(kb_h)
                            .frame(egui::Frame::NONE)
                            .show(ui, |ui| {
                                show_keyboard(
                                    ui,
                                    &self.state.layout,
                                    guide.as_ref(),
                                    &self.state.session,
                                    &self.state.persisted.settings,
                                    &mut self.state.hand_anim,
                                    dt,
                                );
                            });
                    }

                    let vol_changed = egui::Panel::bottom("rt_hint_bar")
                        .exact_size(42.0)
                        .frame(egui::Frame::NONE)
                        .show(ui, |ui| {
                            show_hint_bar(
                                ui,
                                &active_course,
                                &self.state.session,
                                guide.as_ref(),
                                &mut self.state.persisted.settings,
                                &mut self.state.volume_popup_open,
                            )
                        })
                        .inner;
                    if vol_changed {
                        self.state.persist();
                    }

                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ui, |ui| {
                            if show_canvas(
                                ui,
                                &active_course,
                                &self.state.session,
                                &self.state.persisted.settings,
                                anim_time,
                            ) {
                                self.state.session.paused = false;
                            }
                        });
                }
                AppTab::Statistics => {
                    let student_results: Vec<LessonResult> = self
                        .state
                        .persisted
                        .results
                        .iter()
                        .filter(|r| r.student_id == self.state.persisted.active_student_id)
                        .cloned()
                        .collect();
                    let st_act = show_statistics_view(
                        ui,
                        &student_name,
                        &student_results,
                        self.state.persisted.settings.language,
                        &mut self.state.stats_chart_mode,
                    );
                    match st_act {
                        StatsAction::ClearHistory => {
                            let sid = self.state.persisted.active_student_id.clone();
                            self.state.persisted.results.retain(|r| r.student_id != sid);
                            self.state.persist();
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
                        &mut self.state.editor,
                        self.state.persisted.settings.language,
                    );
                    match ed_act {
                        EditorAction::SaveLesson { course_id, lesson, is_custom_course } => {
                            if is_custom_course {
                                if let Some(c) = self.state.persisted.custom_courses.iter_mut().find(|c| c.id == course_id) {
                                    if let Some(l) = c.lessons.iter_mut().find(|l| l.id == lesson.id) {
                                        *l = lesson;
                                    }
                                }
                            } else {
                                self.state.persisted.edited_lessons.insert(lesson.id.clone(), lesson);
                            }
                            self.state.persist();
                        }
                        EditorAction::AddCourse(name) => {
                            let (cid, first) = self.create_custom_course(name);
                            self.state.editor.load_lesson(&cid, &first);
                        }
                        EditorAction::AddLesson { course_id, name, text } => {
                            let target_cid = if self.state.persisted.custom_courses.iter().any(|c| c.id == course_id) {
                                course_id
                            } else if let Some(existing) = self.state.persisted.custom_courses.first() {
                                existing.id.clone()
                            } else {
                                self.create_custom_course("Custom Course".into()).0
                            };
                            let new_l = Lesson {
                                id: format!("custom-lesson-{}", Utc::now().timestamp_millis()),
                                section: "Custom".into(),
                                name,
                                text,
                                is_numpad: false,
                                is_custom: true,
                            };
                            if let Some(c) = self.state.persisted.custom_courses.iter_mut().find(|c| c.id == target_cid) {
                                c.lessons.push(new_l.clone());
                            }
                            self.state.editor.load_lesson(&target_cid, &new_l);
                            self.state.persist();
                        }
                        EditorAction::ImportTxt => self.import_txt_lesson(),
                        EditorAction::DeleteCourse(cid) => {
                            self.state.persisted.custom_courses.retain(|c| c.id != cid);
                            if self.state.persisted.active_course_id == cid {
                                self.state.persisted.active_course_id = "en-1-intro".into();
                                self.state.persisted.active_lesson_id = "en1-b1".into();
                            }
                            self.state.persist();
                        }
                        EditorAction::DeleteLesson { course_id, lesson_id } => {
                            if let Some(c) = self.state.persisted.custom_courses.iter_mut().find(|c| c.id == course_id) {
                                c.lessons.retain(|l| l.id != lesson_id);
                            }
                            self.state.persist();
                        }
                        EditorAction::PracticeNow { course_id, lesson_id } => {
                            self.state.persisted.active_course_id = course_id;
                            self.state.persisted.active_lesson_id = lesson_id;
                            let updated = self.state.courses();
                            self.state.restart_lesson(&updated);
                            self.state.active_tab = AppTab::Lesson;
                            self.state.persist();
                        }
                        EditorAction::None => {}
                    }
                }
                }
            });

        // 3. RapidTyping-Framed Dialogs
        if show_options_dialog(
            &ctx,
            &mut self.state.options_dialog,
            &mut self.state.persisted.settings,
            &self.state.audio,
            self.state.app_icon_tex.as_ref(),
        ) {
            self.state.persist();
        }

        match show_course_wizard_dialog(
            &ctx,
            &mut self.state.course_wizard_open,
            &mut self.state.persisted.settings,
            &mut self.state.new_course_buf,
            self.state.app_icon_tex.as_ref(),
        ) {
            CourseWizardAction::ToggleIdCourses => self.state.persist(),
            CourseWizardAction::CreateCustomCourse(name) => {
                let (cid, first) = self.create_custom_course(name);
                self.state.persisted.active_course_id = cid;
                self.state.persisted.active_lesson_id = first.id;
                let updated = self.state.courses();
                self.state.restart_lesson(&updated);
                self.state.persist();
            }
            CourseWizardAction::ImportTxtCourse => {
                self.import_txt_lesson();
                self.state.active_tab = AppTab::Editor;
            }
            CourseWizardAction::OpenEditor => {
                self.state.active_tab = AppTab::Editor;
                self.state.editor.load_lesson(&active_course.id, &active_lesson);
            }
            CourseWizardAction::None => {}
        }

        match show_student_dialog(
            &ctx,
            &mut self.state.student_dialog_open,
            &self.state.persisted.students,
            &self.state.persisted.active_student_id,
            &mut self.state.new_student_buf,
            accent,
            self.state.persisted.settings.language,
            self.state.app_icon_tex.as_ref(),
        ) {
            StudentDialogAction::SelectStudent(sid) => {
                self.state.persisted.active_student_id = sid;
                self.state.persist();
            }
            StudentDialogAction::AddStudent(name) => {
                let sid = format!("student-{}", Utc::now().timestamp_millis());
                self.state.persisted.students.push(StudentProfile {
                    id: sid.clone(),
                    name,
                    group: "Default".into(),
                    created_at: Utc::now().timestamp(),
                });
                self.state.persisted.active_student_id = sid;
                self.state.persist();
            }
            StudentDialogAction::DeleteStudent(sid) => {
                self.state.persisted.students.retain(|s| s.id != sid);
                self.state.persisted.results.retain(|r| r.student_id != sid);
                self.state.persist();
            }
            StudentDialogAction::None => {}
        }

        show_about_dialog(
            &ctx,
            &mut self.state.about_dialog_open,
            accent,
            self.state.persisted.settings.language,
            self.state.app_icon_tex.as_ref(),
        );
    }
}
