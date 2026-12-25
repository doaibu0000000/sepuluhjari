use crate::data::i18n::tr;
use crate::domain::profile::{LanguageCode, StudentProfile};
use crate::presentation::dialogs::chrome::show_rapid_dialog;
use crate::presentation::theme::rapid_button;
use egui::Vec2;

pub enum StudentDialogAction {
    None,
    SelectStudent(String),
    AddStudent(String),
    DeleteStudent(String),
}

#[allow(clippy::too_many_arguments)]
pub fn show_student_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    students: &[StudentProfile],
    active_student_id: &str,
    new_name: &mut String,
    accent: [u8; 3],
    lang: LanguageCode,
    app_icon: Option<&egui::TextureHandle>,
) -> StudentDialogAction {
    if !*open {
        return StudentDialogAction::None;
    }
    let mut should_close = false;

    let (action_opt, x_closed) = show_rapid_dialog(
        ctx,
        "rt_student_dialog",
        tr(lang, "Login — Select Student", "Profil Siswa"),
        accent,
        Vec2::new(430.0, 355.0),
        app_icon,
        |ui| {
            let mut act = StudentDialogAction::None;
            ui.strong(tr(lang, "Select student profile:", "Pilih profil siswa:"));
            ui.add_space(6.0);

            egui::ScrollArea::vertical().max_height(155.0).show(ui, |ui| {
                for st in students {
                    ui.horizontal(|ui| {
                        let sel = st.id == active_student_id;
                        if ui.selectable_label(sel, egui::RichText::new(&st.name).size(14.0).strong()).clicked() {
                            act = StudentDialogAction::SelectStudent(st.id.clone());
                        }
                        if students.len() > 1 && !sel {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("🗑").clicked() {
                                    act = StudentDialogAction::DeleteStudent(st.id.clone());
                                }
                            });
                        }
                    });
                }
            });

            ui.separator();
            ui.strong(tr(lang, "Add new student:", "Tambah siswa baru:"));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(new_name)
                        .desired_width(250.0)
                        .hint_text(tr(lang, "Student name...", "Nama siswa...")),
                );
                if ui.add(rapid_button(tr(lang, "Add", "Tambah"), true)).clicked() {
                    if !new_name.trim().is_empty() {
                        act = StudentDialogAction::AddStudent(new_name.trim().to_string());
                        new_name.clear();
                    }
                }
            });

            act
        },
        |ui, _| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_sized([92.0, 30.0], rapid_button("OK", true)).clicked() {
                    should_close = true;
                }
            });
        },
    );

    if x_closed || should_close {
        *open = false;
    }
    action_opt.unwrap_or(StudentDialogAction::None)
}
