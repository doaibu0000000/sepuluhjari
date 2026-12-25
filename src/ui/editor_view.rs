use crate::model::{Course, LanguageCode, Lesson};
use egui::{Color32, CornerRadius, Stroke, Ui, Vec2};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct EditorState {
    pub selected_course_id: String,
    pub selected_lesson_id: String,
    pub draft_section: String,
    pub draft_name: String,
    pub draft_text: String,
    pub draft_is_numpad: bool,
    pub new_course_name: String,
    pub status_msg: Option<String>,
}

impl EditorState {
    pub fn from_courses(courses: &[Course]) -> Self {
        let c = &courses[0];
        let l = &c.lessons[0];
        Self {
            selected_course_id: c.id.clone(),
            selected_lesson_id: l.id.clone(),
            draft_section: l.section.clone(),
            draft_name: l.name.clone(),
            draft_text: l.text.clone(),
            draft_is_numpad: l.is_numpad,
            new_course_name: String::new(),
            status_msg: None,
        }
    }

    pub fn load_lesson(&mut self, course_id: &str, lesson: &Lesson) {
        self.selected_course_id = course_id.to_string();
        self.selected_lesson_id = lesson.id.clone();
        self.draft_section = lesson.section.clone();
        self.draft_name = lesson.name.clone();
        self.draft_text = lesson.text.clone();
        self.draft_is_numpad = lesson.is_numpad;
        self.status_msg = None;
    }
}

pub enum EditorAction {
    None,
    SaveLesson {
        course_id: String,
        lesson: Lesson,
        is_custom_course: bool,
    },
    AddCourse(String),
    AddLesson {
        course_id: String,
        name: String,
        text: String,
    },
    ImportTxt,
    DeleteCourse(String),
    DeleteLesson {
        course_id: String,
        lesson_id: String,
    },
    PracticeNow {
        course_id: String,
        lesson_id: String,
    },
}

pub fn show_editor_view(
    ui: &mut Ui,
    courses: &[Course],
    ed: &mut EditorState,
    lang: LanguageCode,
) -> EditorAction {
    let mut action = EditorAction::None;

    let active_course = courses
        .iter()
        .find(|c| c.id == ed.selected_course_id)
        .unwrap_or(&courses[0]);
    let active_lesson = active_course
        .lessons
        .iter()
        .find(|l| l.id == ed.selected_lesson_id)
        .unwrap_or(&active_course.lessons[0]);

    egui::Frame::NONE
        .fill(Color32::from_rgb(0xF3, 0xF5, 0xF8))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            // Top Header Toolbar
            ui.horizontal(|ui| {
                ui.heading(
                    egui::RichText::new(if lang == LanguageCode::En {
                        "Lesson Editor"
                    } else {
                        "Editor Pelajaran"
                    })
                    .strong()
                    .size(18.0),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let practice_lbl = if lang == LanguageCode::En { "▶  Practice Now" } else { "▶  Latih Sekarang" };
                    if ui
                        .add(
                            egui::Button::new(egui::RichText::new(practice_lbl).color(Color32::WHITE).strong())
                                .fill(Color32::from_rgb(0x2E, 0xA0, 0x3C)),
                        )
                        .clicked()
                    {
                        action = EditorAction::PracticeNow {
                            course_id: active_course.id.clone(),
                            lesson_id: active_lesson.id.clone(),
                        };
                    }
                    if ui.button(if lang == LanguageCode::En { "Import .txt..." } else { "Impor .txt..." }).clicked() {
                        action = EditorAction::ImportTxt;
                    }
                });
            });
            ui.add_space(10.0);

            // 3-Pane RapidTyping Editor Layout (Left Tree | Center Text Editor | Right Char Frequency Table)
            let avail = ui.available_rect_before_wrap();
            let left_w = 270.0;
            let right_w = 185.0;
            let mid_w = (avail.width() - left_w - right_w - 20.0).max(260.0);

            ui.horizontal_top(|ui| {
                // LEFT PANE: Course & Lesson Tree
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0xDC, 0xE1, 0xE7)))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(left_w - 16.0);
                        ui.set_min_height(avail.height() - 20.0);

                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut ed.new_course_name)
                                    .desired_width(145.0)
                                    .hint_text(if lang == LanguageCode::En { "New course..." } else { "Kursus baru..." }),
                            );
                            if ui.button("+ Course").clicked() {
                                let name = if ed.new_course_name.trim().is_empty() {
                                    "Custom Course".to_string()
                                } else {
                                    ed.new_course_name.trim().to_string()
                                };
                                ed.new_course_name.clear();
                                action = EditorAction::AddCourse(name);
                            }
                        });
                        if ui.button(if lang == LanguageCode::En { "+ New Lesson in Selected Course" } else { "+ Pelajaran Baru" }).clicked() {
                            action = EditorAction::AddLesson {
                                course_id: active_course.id.clone(),
                                name: format!("Lesson {}", active_course.lessons.len() + 1),
                                text: "f j d k a s l ; practice typing with ten fingers smoothly".into(),
                            };
                        }
                        ui.separator();

                        egui::ScrollArea::vertical().id_salt("ed_tree_scroll").show(ui, |ui| {
                            for c in courses {
                                ui.horizontal(|ui| {
                                    let header = egui::RichText::new(&c.name).strong().size(13.0);
                                    if ui.selectable_label(c.id == active_course.id, header).clicked() {
                                        if let Some(first) = c.lessons.first() {
                                            ed.load_lesson(&c.id, first);
                                        }
                                    }
                                    if c.is_custom {
                                        if ui.small_button("🗑").clicked() {
                                            action = EditorAction::DeleteCourse(c.id.clone());
                                        }
                                    }
                                });
                                ui.indent(&c.id, |ui| {
                                    for l in &c.lessons {
                                        ui.horizontal(|ui| {
                                            let sel = l.id == active_lesson.id && c.id == active_course.id;
                                            if ui.selectable_label(sel, l.display_label()).clicked() {
                                                ed.load_lesson(&c.id, l);
                                            }
                                            if c.is_custom && c.lessons.len() > 1 {
                                                if ui.small_button("×").clicked() {
                                                    action = EditorAction::DeleteLesson {
                                                        course_id: c.id.clone(),
                                                        lesson_id: l.id.clone(),
                                                    };
                                                }
                                            }
                                        });
                                    }
                                });
                                ui.add_space(4.0);
                            }
                        });
                    });

                ui.add_space(4.0);

                // CENTER PANE: Lesson Form & Monospace Editor
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0xDC, 0xE1, 0xE7)))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(mid_w - 24.0);
                        ui.set_min_height(avail.height() - 20.0);

                        ui.horizontal(|ui| {
                            ui.label(if lang == LanguageCode::En { "Section:" } else { "Bagian:" });
                            ui.add(egui::TextEdit::singleline(&mut ed.draft_section).desired_width(140.0));
                            ui.label(if lang == LanguageCode::En { "Name:" } else { "Nama:" });
                            ui.add(egui::TextEdit::singleline(&mut ed.draft_name).desired_width(170.0));
                            ui.checkbox(&mut ed.draft_is_numpad, "Numpad");
                        });

                        ui.add_space(6.0);
                        let chars_n = ed.draft_text.chars().count();
                        let words_n = ed.draft_text.split_whitespace().count();
                        let lines_n = ed.draft_text.lines().count().max(1);
                        ui.label(
                            egui::RichText::new(format!(
                                "Characters: {chars_n}   •   Words: {words_n}   •   Lines: {lines_n}"
                            ))
                            .size(12.0)
                            .color(Color32::from_rgb(0x57, 0x60, 0x6A)),
                        );
                        ui.add_space(4.0);

                        egui::ScrollArea::vertical().id_salt("ed_text_scroll").max_height(avail.height() - 155.0).show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut ed.draft_text)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(14),
                            );
                        });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let save_lbl = if lang == LanguageCode::En { "Save Changes" } else { "Simpan Perubahan" };
                            if ui
                                .add(
                                    egui::Button::new(egui::RichText::new(save_lbl).color(Color32::WHITE).strong())
                                        .fill(Color32::from_rgb(0x1E, 0x7E, 0xD8)),
                                )
                                .clicked()
                            {
                                let updated = Lesson {
                                    id: active_lesson.id.clone(),
                                    section: ed.draft_section.trim().to_string(),
                                    name: if ed.draft_name.trim().is_empty() {
                                        active_lesson.name.clone()
                                    } else {
                                        ed.draft_name.trim().to_string()
                                    },
                                    text: ed.draft_text.clone(),
                                    is_numpad: ed.draft_is_numpad,
                                    is_custom: active_lesson.is_custom,
                                };
                                ed.status_msg = Some(
                                    if lang == LanguageCode::En { "Saved!" } else { "Tersimpan!" }.into(),
                                );
                                action = EditorAction::SaveLesson {
                                    course_id: active_course.id.clone(),
                                    lesson: updated,
                                    is_custom_course: active_course.is_custom,
                                };
                            }
                            if let Some(msg) = &ed.status_msg {
                                ui.colored_label(Color32::from_rgb(0x16, 0x80, 0x34), format!("✓ {msg}"));
                            }
                        });
                    });

                ui.add_space(4.0);

                // RIGHT PANE: Character Frequency Analysis Table (RapidTyping Editor right table!)
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0xDC, 0xE1, 0xE7)))
                    .corner_radius(CornerRadius::same(5))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(right_w - 20.0);
                        ui.set_min_height(avail.height() - 20.0);
                        ui.strong(if lang == LanguageCode::En { "Characters" } else { "Karakter" });
                        ui.separator();

                        let mut counts: BTreeMap<char, usize> = BTreeMap::new();
                        for ch in ed.draft_text.chars() {
                            *counts.entry(ch).or_insert(0) += 1;
                        }
                        let mut sorted: Vec<(char, usize)> = counts.into_iter().collect();
                        sorted.sort_by(|a, b| b.1.cmp(&a.1));

                        egui::ScrollArea::vertical().id_salt("ed_char_freq").show(ui, |ui| {
                            egui::Grid::new("ed_freq_grid").num_columns(2).spacing([24.0, 4.0]).striped(true).show(ui, |ui| {
                                for (ch, cnt) in sorted {
                                    let disp = match ch {
                                        ' ' => "Space".to_string(),
                                        '\n' => "Enter ↵".to_string(),
                                        '\t' => "Tab →".to_string(),
                                        other => other.to_string(),
                                    };
                                    ui.monospace(disp);
                                    ui.label(format!("{cnt}"));
                                    ui.end_row();
                                }
                            });
                        });
                    });
            });
        });

    let _ = Vec2::ZERO;
    action
}
