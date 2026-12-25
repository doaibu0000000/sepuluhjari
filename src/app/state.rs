use crate::data::merge_all_courses;
use crate::domain::course::{Course, Lesson};
use crate::domain::keyboard::KeyboardLayout;
use crate::domain::metrics::LessonResult;
use crate::domain::profile::{AppTab, PersistedState};
use crate::domain::typing_engine::TypingSession;
use crate::infra::audio::AudioAdapter;
use crate::infra::storage;
use crate::presentation::components::hands_overlay::HandAnimState;
use crate::presentation::components::toolbar::ToolbarPopup;
use crate::presentation::dialogs::options_dialog::OptionsTab;
use crate::presentation::dialogs::result_dialog::{ResultBarPopup, ResultTab};
use crate::presentation::views::editor_view::EditorState;
use crate::presentation::views::statistics_view::StatsChartMode;
use std::time::Instant;

/// Central application state (MVU Store) holding persisted user data, active typing FSM,
/// animation state, and transient dialog/popup states.
pub struct AppState {
    pub persisted: PersistedState,
    pub layout: KeyboardLayout,
    pub audio: AudioAdapter,

    pub active_tab: AppTab,
    pub menu_open: bool,
    pub menu_lang_hovered: bool,
    pub volume_popup_open: bool,
    pub toolbar_popup: ToolbarPopup,

    pub options_dialog: Option<OptionsTab>,
    pub course_wizard_open: bool,
    pub student_dialog_open: bool,
    pub about_dialog_open: bool,

    pub new_student_buf: String,
    pub new_course_buf: String,

    pub session: TypingSession,
    pub hand_anim: HandAnimState,
    pub latest_result: Option<LessonResult>,
    pub result_tab: ResultTab,
    pub result_go_next: bool,
    pub result_bar_popup: ResultBarPopup,
    pub stats_chart_mode: StatsChartMode,
    pub editor: EditorState,

    pub app_icon_tex: Option<egui::TextureHandle>,
    pub start_instant: Instant,
    pub last_frame_instant: Instant,
}

impl AppState {
    pub fn initialize(app_icon_tex: Option<egui::TextureHandle>) -> Self {
        let persisted = storage::load_state();
        let all = merge_all_courses(&persisted);
        let editor = EditorState::from_courses(&all);
        let initial_text = Self::find_active(&all, &persisted).1.text.clone();

        Self {
            persisted,
            layout: KeyboardLayout::ansi_104(),
            audio: AudioAdapter::new(),
            active_tab: AppTab::Lesson,
            menu_open: false,
            menu_lang_hovered: false,
            volume_popup_open: false,
            toolbar_popup: ToolbarPopup::None,
            options_dialog: None,
            course_wizard_open: false,
            student_dialog_open: false,
            about_dialog_open: false,
            new_student_buf: String::new(),
            new_course_buf: String::new(),
            session: TypingSession::new(&initial_text),
            hand_anim: HandAnimState::default(),
            latest_result: None,
            result_tab: ResultTab::NextStep,
            result_go_next: true,
            result_bar_popup: ResultBarPopup::None,
            stats_chart_mode: StatsChartMode::Wpm,
            editor,
            app_icon_tex,
            start_instant: Instant::now(),
            last_frame_instant: Instant::now(),
        }
    }

    pub fn courses(&self) -> Vec<Course> {
        merge_all_courses(&self.persisted)
    }

    pub fn find_active<'a>(courses: &'a [Course], persisted: &PersistedState) -> (&'a Course, &'a Lesson) {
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

    pub fn active_student_name(&self) -> String {
        self.persisted
            .students
            .iter()
            .find(|s| s.id == self.persisted.active_student_id)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "agung".into())
    }

    pub fn has_modal_open(&self) -> bool {
        self.latest_result.is_some()
            || self.options_dialog.is_some()
            || self.course_wizard_open
            || self.student_dialog_open
            || self.about_dialog_open
    }

    pub fn persist(&self) {
        storage::save_state(&self.persisted);
    }

    pub fn restart_lesson(&mut self, courses: &[Course]) {
        let (_, lesson) = Self::find_active(courses, &self.persisted);
        self.session = TypingSession::new(&lesson.text);
        self.latest_result = None;
        self.result_tab = ResultTab::NextStep;
        self.result_go_next = true;
        self.result_bar_popup = ResultBarPopup::None;
    }

    pub fn adjacent_lesson(&self, courses: &[Course], delta: isize) -> Option<(String, String)> {
        let mut flat: Vec<(String, String)> = Vec::new();
        for c in courses {
            for l in &c.lessons {
                flat.push((c.id.clone(), l.id.clone()));
            }
        }
        let pos = flat
            .iter()
            .position(|(cid, lid)| *cid == self.persisted.active_course_id && *lid == self.persisted.active_lesson_id)?;
        let next = pos as isize + delta;
        if next >= 0 && (next as usize) < flat.len() {
            Some(flat[next as usize].clone())
        } else {
            None
        }
    }
}
