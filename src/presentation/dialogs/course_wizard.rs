use crate::data::i18n::tr;
use crate::domain::profile::AppSettings;
use crate::presentation::dialogs::chrome::show_rapid_dialog;
use crate::presentation::theme::rapid_button;
use egui::Vec2;

pub enum CourseWizardAction {
    None,
    ToggleIdCourses,
    CreateCustomCourse(String),
    ImportTxtCourse,
    OpenEditor,
}

#[allow(clippy::too_many_arguments)]
pub fn show_course_wizard_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    settings: &mut AppSettings,
    new_course_name: &mut String,
    app_icon: Option<&egui::TextureHandle>,
) -> CourseWizardAction {
    if !*open {
        return CourseWizardAction::None;
    }

    let lang = settings.language;
    let accent = settings.titlebar_accent;

    let (res_opt, x_closed) = show_rapid_dialog(
        ctx,
        "rt_add_courses_dialog",
        tr(lang, "Add more courses", "Tambah Kursus Lainnya"),
        accent,
        Vec2::new(490.0, 360.0),
        app_icon,
        |ui| {
            let mut act = CourseWizardAction::None;
            let mut close_now = false;
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);

            ui.strong(tr(lang, "Built-in Course Packs", "Paket Kursus Bawaan"));
            ui.label("✓  English Pack (EN 1. Introduction — EN 5. Testing)");
            if ui
                .checkbox(
                    &mut settings.show_id_courses,
                    tr(
                        lang,
                        "Enable Bahasa Indonesia Pack (ID 1. Pengenalan, ID 2. Lancar & Mahir)",
                        "Aktifkan Paket Bahasa Indonesia (ID 1. Pengenalan, ID 2. Lancar & Mahir)",
                    ),
                )
                .changed()
            {
                act = CourseWizardAction::ToggleIdCourses;
            }

            ui.separator();
            ui.strong(tr(lang, "Create Custom Course", "Buat Kursus Kustom"));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(new_course_name)
                        .desired_width(275.0)
                        .hint_text(tr(lang, "Course name...", "Nama kursus baru...")),
                );
                if ui.add(rapid_button(tr(lang, "Create", "Buat"), true)).clicked() {
                    let name = if new_course_name.trim().is_empty() {
                        "Custom Course".to_string()
                    } else {
                        new_course_name.trim().to_string()
                    };
                    new_course_name.clear();
                    act = CourseWizardAction::CreateCustomCourse(name);
                    close_now = true;
                }
            });

            ui.separator();
            ui.strong(tr(lang, "Import Text File (.txt)", "Impor Teks Pelajaran (.txt)"));
            ui.horizontal(|ui| {
                if ui.add(rapid_button(tr(lang, "Import .txt as Lesson...", "Impor .txt sebagai Pelajaran..."), false)).clicked() {
                    act = CourseWizardAction::ImportTxtCourse;
                    close_now = true;
                }
                if ui.add(rapid_button(tr(lang, "Open Lesson Editor", "Buka Editor Pelajaran"), false)).clicked() {
                    act = CourseWizardAction::OpenEditor;
                    close_now = true;
                }
            });

            (act, close_now)
        },
        |ui, (_, close_now)| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_sized([92.0, 30.0], rapid_button("Close", false)).clicked() {
                    *close_now = true;
                }
            });
        },
    );

    let (act, close_now) = res_opt.unwrap_or((CourseWizardAction::None, false));
    if x_closed || close_now {
        *open = false;
    }
    act
}
