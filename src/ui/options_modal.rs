use crate::model::{
    AppSettings, KeyboardColorScheme, LanguageCode, StudentProfile, WallpaperTheme,
};
use crate::sound::SoundEngine;
use crate::ui::titlebar::OptionsDialogKind;
use egui::{Color32, CornerRadius, Id, Stroke, Vec2};

pub enum OptionsAction {
    None,
    SelectStudent(String),
    AddStudent(String),
}

#[allow(clippy::too_many_arguments)]
pub fn show_options_dialog(
    ctx: &egui::Context,
    kind_opt: &mut Option<OptionsDialogKind>,
    settings: &mut AppSettings,
    students: &[StudentProfile],
    active_student_id: &str,
    new_student_buf: &mut String,
    sound: &SoundEngine,
    app_icon: Option<&egui::TextureHandle>,
) -> OptionsAction {
    let mut action = OptionsAction::None;
    let Some(kind) = *kind_opt else {
        return action;
    };

    let lang = settings.language;
    let title = match (kind, lang) {
        (OptionsDialogKind::Keyboard, LanguageCode::En) => "Options — Keyboard",
        (OptionsDialogKind::Keyboard, LanguageCode::Id) => "Pengaturan — Keyboard",
        (OptionsDialogKind::Background, LanguageCode::En) => "Options — Background and text colour",
        (OptionsDialogKind::Background, LanguageCode::Id) => "Pengaturan — Latar & Warna Teks",
        (OptionsDialogKind::Font, LanguageCode::En) => "Options — Font",
        (OptionsDialogKind::Font, LanguageCode::Id) => "Pengaturan — Font",
        (OptionsDialogKind::Theme, LanguageCode::En) => "Options — Themes",
        (OptionsDialogKind::Theme, LanguageCode::Id) => "Pengaturan — Tema",
        (OptionsDialogKind::Sound, LanguageCode::En) => "Options — Sound",
        (OptionsDialogKind::Sound, LanguageCode::Id) => "Pengaturan — Suara",
        (OptionsDialogKind::Language, LanguageCode::En) => "Options — Program language",
        (OptionsDialogKind::Language, LanguageCode::Id) => "Pengaturan — Bahasa",
        (OptionsDialogKind::Students, LanguageCode::En) => "Student Profiles",
        (OptionsDialogKind::Students, LanguageCode::Id) => "Profil Siswa",
        (OptionsDialogKind::About, LanguageCode::En) => "About Sepuluh Jari",
        (OptionsDialogKind::About, LanguageCode::Id) => "Tentang Sepuluh Jari",
    };

    let mut open = true;
    egui::Window::new(title)
        .id(Id::unique("rt_options_dialog"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .min_width(400.0)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 9.0);
            match kind {
                OptionsDialogKind::Keyboard => {
                    ui.strong(if lang == LanguageCode::En { "Keyboard colour scheme" } else { "Skema warna keyboard" });
                    ui.radio_value(&mut settings.keyboard_scheme, KeyboardColorScheme::FiveColours, "Five colours (Classic 8C01)");
                    ui.radio_value(&mut settings.keyboard_scheme, KeyboardColorScheme::TwoColours, "Two colours (Left / Right)");
                    ui.radio_value(&mut settings.keyboard_scheme, KeyboardColorScheme::OneColour, "One colour (Neutral)");
                    ui.separator();
                    ui.checkbox(&mut settings.show_keyboard, if lang == LanguageCode::En { "Show virtual keyboard" } else { "Tampilkan keyboard virtual" });
                    ui.checkbox(&mut settings.show_hands, if lang == LanguageCode::En { "Show translucent hands overlay" } else { "Tampilkan panduan tangan transparan" });
                    ui.checkbox(&mut settings.show_numpad, if lang == LanguageCode::En { "Show numeric pad (Numpad)" } else { "Tampilkan Numpad di sebelah kanan" });
                    ui.checkbox(&mut settings.show_base_position, if lang == LanguageCode::En { "Highlight base position (A S D F / J K L ;)" } else { "Tampilkan kotak posisi dasar (A S D F / J K L ;)" });
                }
                OptionsDialogKind::Background => {
                    ui.strong(if lang == LanguageCode::En { "Select wallpaper style" } else { "Pilih tema latar belakang" });
                    ui.radio_value(&mut settings.wallpaper, WallpaperTheme::Light, "Light (Classic Sky, Clouds, Sun, Mascot & Tree)");
                    ui.radio_value(&mut settings.wallpaper, WallpaperTheme::BlankPaper, "Blank paper (Clean White)");
                    ui.radio_value(&mut settings.wallpaper, WallpaperTheme::Marine, "Marine (Ocean Gradient)");
                    ui.radio_value(&mut settings.wallpaper, WallpaperTheme::Dark, "Dark (Starry Night)");
                    ui.radio_value(&mut settings.wallpaper, WallpaperTheme::Animation, "Animation (Floating Bubbles)");
                }
                OptionsDialogKind::Font => {
                    ui.strong(if lang == LanguageCode::En { "Lesson Font Size (Courier New Bold)" } else { "Ukuran Font Latihan (Courier New Bold)" });
                    ui.add(egui::Slider::new(&mut settings.lesson_font_size, 32.0..=72.0).suffix(" px"));
                    ui.separator();
                    ui.strong(if lang == LanguageCode::En { "Single-character timer limit (Slowdown bar)" } else { "Batas waktu per karakter (bar kuning)" });
                    let mut ms = settings.char_delay_limit_ms as f32 / 1000.0;
                    if ui.add(egui::Slider::new(&mut ms, 0.5..=5.0).suffix(" s")).changed() {
                        settings.char_delay_limit_ms = (ms * 1000.0) as u64;
                    }
                }
                OptionsDialogKind::Theme => {
                    ui.strong(if lang == LanguageCode::En { "Title bar colour theme (RapidTyping 1-1.xml)" } else { "Warna bilah judul" });
                    let presets: &[(&str, [u8; 3])] = &[
                        ("Classic Charcoal (#363636)", [0x36, 0x36, 0x36]),
                        ("Deep Slate (#262626)", [0x26, 0x26, 0x26]),
                        ("Navy Blue (#1D3E75)", [0x1D, 0x3E, 0x75]),
                        ("Forest Green (#47683C)", [0x47, 0x68, 0x3C]),
                        ("Royal Purple (#4A3E61)", [0x4A, 0x3E, 0x61]),
                        ("Crimson (#700E01)", [0x70, 0x0E, 0x01]),
                    ];
                    for &(name, rgb) in presets {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                            ui.painter().rect(
                                r,
                                CornerRadius::same(2),
                                Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                                Stroke::new(1.0, Color32::DARK_GRAY),
                                egui::StrokeKind::Inside,
                            );
                            if ui.radio(settings.titlebar_accent == rgb, name).clicked() {
                                settings.titlebar_accent = rgb;
                            }
                        });
                    }
                }
                OptionsDialogKind::Sound => {
                    ui.checkbox(&mut settings.sound_enabled, if lang == LanguageCode::En { "Enable sound effects" } else { "Aktifkan efek suara" });
                    ui.add(egui::Slider::new(&mut settings.sound_volume, 0.0..=1.0).text("Volume"));
                    ui.horizontal(|ui| {
                        if ui.button("Test Click").clicked() {
                            sound.play_key(false, true, 1.0);
                        }
                        if ui.button("Test Error").clicked() {
                            sound.play_error(true, 1.0);
                        }
                        if ui.button("Test Result").clicked() {
                            sound.play_result(true, true, 1.0);
                        }
                    });
                }
                OptionsDialogKind::Language => {
                    ui.strong("Interface Language / Bahasa Antarmuka");
                    ui.radio_value(&mut settings.language, LanguageCode::En, "English (Classic RapidTyping)");
                    ui.radio_value(&mut settings.language, LanguageCode::Id, "Bahasa Indonesia");
                }
                OptionsDialogKind::Students => {
                    ui.strong(if lang == LanguageCode::En { "Select student profile" } else { "Pilih profil siswa" });
                    for st in students {
                        if ui.selectable_label(st.id == active_student_id, &st.name).clicked() {
                            action = OptionsAction::SelectStudent(st.id.clone());
                        }
                    }
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(new_student_buf)
                                .desired_width(210.0)
                                .hint_text(if lang == LanguageCode::En { "New student name..." } else { "Nama siswa baru..." }),
                        );
                        if ui.button(if lang == LanguageCode::En { "Add Student" } else { "Tambah" }).clicked() {
                            if !new_student_buf.trim().is_empty() {
                                action = OptionsAction::AddStudent(new_student_buf.trim().to_string());
                                new_student_buf.clear();
                            }
                        }
                    });
                }
                OptionsDialogKind::About => {
                    ui.horizontal(|ui| {
                        if let Some(tex) = app_icon {
                            ui.image((tex.id(), Vec2::splat(64.0)));
                        }
                        ui.vertical(|ui| {
                            ui.heading("Sepuluh Jari 5.5");
                            ui.label("100% Pure Rust + egui Native Desktop App");
                            ui.label(
                                egui::RichText::new(
                                    "Touch-typing tutor dengan panduan warna sepuluh jari, animasi tangan transparan presisi, kurikulum lengkap (EN 1–5 & ID), statistik siswa, dan editor pelajaran.",
                                )
                                .size(12.5)
                                .color(Color32::from_rgb(0x47, 0x55, 0x69)),
                            );
                        });
                    });
                }
            }
            ui.add_space(6.0);
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("OK").clicked() {
                    *kind_opt = None;
                }
            });
        });

    if !open {
        *kind_opt = None;
    }
    action
}
