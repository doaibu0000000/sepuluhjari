use crate::data::i18n::tr;
use crate::domain::profile::{AppSettings, KeyboardColorScheme, LanguageCode, WallpaperTheme};
use crate::infra::audio::AudioAdapter;
use crate::presentation::dialogs::chrome::show_rapid_dialog;
use crate::presentation::theme::{MENU_HOVER_BLUE, TEXT_PRIMARY, rapid_button};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Sense, Stroke, StrokeKind, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionsTab {
    Keyboard,
    Background,
    Font,
    Theme,
    Sound,
    Shortcuts,
    Language,
}

#[allow(clippy::too_many_arguments)]
pub fn show_options_dialog(
    ctx: &egui::Context,
    open_tab: &mut Option<OptionsTab>,
    settings: &mut AppSettings,
    audio: &AudioAdapter,
    app_icon: Option<&egui::TextureHandle>,
) -> bool {
    let Some(mut current_tab) = *open_tab else {
        return false;
    };
    let lang = settings.language;
    let accent = settings.titlebar_accent;
    let mut changed = false;
    let mut should_close = false;

    let (_, x_closed) = show_rapid_dialog(
        ctx,
        "rt_options_window",
        tr(lang, "Options", "Pengaturan Sepuluh Jari"),
        accent,
        Vec2::new(620.0, 440.0),
        app_icon,
        |ui| {
            ui.horizontal_top(|ui| {
                // Left RapidTyping Category Navigation Rail
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0xF3, 0xF4, 0xF6))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0xD5, 0xDA, 0xE0)))
                    .inner_margin(egui::Margin::same(4))
                    .show(ui, |ui| {
                        ui.set_width(168.0);
                        ui.set_min_height(315.0);
                        let tabs: &[(OptionsTab, &str, &str)] = &[
                            (OptionsTab::Keyboard, "Keyboard", "Keyboard"),
                            (OptionsTab::Background, "Background & colour", "Latar & Warna"),
                            (OptionsTab::Font, "Font", "Font & Waktu"),
                            (OptionsTab::Theme, "Themes", "Tema"),
                            (OptionsTab::Sound, "Sound", "Suara"),
                            (OptionsTab::Shortcuts, "Shortcuts", "Pintasan"),
                            (OptionsTab::Language, "Language", "Bahasa"),
                        ];
                        for &(tab, en, id) in tabs {
                            let (r, resp) = ui.allocate_exact_size(Vec2::new(160.0, 29.0), Sense::click());
                            let sel = current_tab == tab;
                            if sel {
                                ui.painter().rect_filled(r, CornerRadius::same(2), MENU_HOVER_BLUE);
                            } else if resp.hovered() {
                                ui.painter().rect_filled(r, CornerRadius::same(2), Color32::from_rgb(0xE2, 0xE6, 0xEC));
                            }
                            ui.painter().text(
                                Pos2::new(r.left() + 10.0, r.center().y),
                                Align2::LEFT_CENTER,
                                tr(lang, en, id),
                                FontId::proportional(13.0),
                                if sel { Color32::WHITE } else { TEXT_PRIMARY },
                            );
                            if resp.clicked() {
                                current_tab = tab;
                            }
                        }
                    });

                ui.add_space(14.0);

                // Right Category Details Pane
                ui.vertical(|ui| {
                    ui.set_min_width(370.0);
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);

                    match current_tab {
                        OptionsTab::Keyboard => {
                            ui.strong(tr(lang, "Keyboard colour scheme", "Skema warna keyboard"));
                            changed |= ui.radio_value(&mut settings.keyboard_scheme, KeyboardColorScheme::FiveColours, "Five colours (Classic 8C01)").changed();
                            changed |= ui.radio_value(&mut settings.keyboard_scheme, KeyboardColorScheme::TwoColours, "Two colours (Left / Right hand)").changed();
                            changed |= ui.radio_value(&mut settings.keyboard_scheme, KeyboardColorScheme::OneColour, "One colour (Neutral)").changed();
                            ui.separator();
                            changed |= ui.checkbox(&mut settings.show_keyboard, tr(lang, "Show virtual keyboard (F9 / Ctrl+K)", "Tampilkan keyboard virtual (F9 / Ctrl+K)")).changed();
                            changed |= ui.checkbox(&mut settings.show_hands, tr(lang, "Show translucent hands overlay", "Tampilkan panduan tangan transparan")).changed();
                            changed |= ui.checkbox(&mut settings.show_numpad, tr(lang, "Show numeric pad (Numpad)", "Tampilkan Numpad di sebelah kanan")).changed();
                            changed |= ui.checkbox(&mut settings.show_base_position, tr(lang, "Highlight base position (A S D F / J K L ;)", "Sorot kotak posisi dasar (A S D F / J K L ;)")).changed();
                        }
                        OptionsTab::Background => {
                            ui.strong(tr(lang, "Background and text colour", "Tema latar belakang & warna teks"));
                            changed |= ui.radio_value(&mut settings.wallpaper, WallpaperTheme::Light, "Light (Classic Sky, Clouds, Sun, Mascot & Tree)").changed();
                            changed |= ui.radio_value(&mut settings.wallpaper, WallpaperTheme::BlankPaper, "Blank paper (Clean White)").changed();
                            changed |= ui.radio_value(&mut settings.wallpaper, WallpaperTheme::Marine, "Marine (Ocean Gradient)").changed();
                            changed |= ui.radio_value(&mut settings.wallpaper, WallpaperTheme::Dark, "Dark (Starry Night)").changed();
                            changed |= ui.radio_value(&mut settings.wallpaper, WallpaperTheme::Animation, "Animation (Floating Bubbles)").changed();
                        }
                        OptionsTab::Font => {
                            ui.strong(tr(lang, "Lesson font size (Courier New Bold)", "Ukuran font latihan (Courier New Bold)"));
                            changed |= ui.add(egui::Slider::new(&mut settings.lesson_font_size, 32.0..=72.0).suffix(" px")).changed();
                            ui.separator();
                            ui.strong(tr(lang, "Time for typing a single character (Yellow slowdown bar)", "Batas waktu per karakter (bar kuning)"));
                            let mut sec = settings.char_delay_limit_ms as f32 / 1000.0;
                            if ui.add(egui::Slider::new(&mut sec, 0.5..=5.0).suffix(" s")).changed() {
                                settings.char_delay_limit_ms = (sec * 1000.0) as u64;
                                changed = true;
                            }
                        }
                        OptionsTab::Theme => {
                            ui.strong(tr(lang, "Window frame & title bar colour", "Warna bingkai & bilah judul"));
                            let presets: &[(&str, [u8; 3])] = &[
                                ("Classic Charcoal (#363636)", [0x36, 0x36, 0x36]),
                                ("Graphite Dark (#262626)", [0x26, 0x26, 0x26]),
                                ("Royal Blue (#1D3E75)", [0x1D, 0x3E, 0x75]),
                                ("Forest Olive (#47683C)", [0x47, 0x68, 0x3C]),
                                ("Plum Slate (#4A3E61)", [0x4A, 0x3E, 0x61]),
                                ("Deep Crimson (#700E01)", [0x70, 0x0E, 0x01]),
                            ];
                            for &(name, rgb) in presets {
                                ui.horizontal(|ui| {
                                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                    ui.painter().rect(
                                        r,
                                        CornerRadius::same(2),
                                        Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                                        Stroke::new(1.0, Color32::DARK_GRAY),
                                        StrokeKind::Inside,
                                    );
                                    if ui.radio(settings.titlebar_accent == rgb, name).clicked() {
                                        settings.titlebar_accent = rgb;
                                        changed = true;
                                    }
                                });
                            }
                        }
                        OptionsTab::Sound => {
                            ui.strong(tr(lang, "Sound effects & volume", "Efek suara & volume"));
                            changed |= ui.checkbox(&mut settings.sound_enabled, tr(lang, "Enable typing & feedback sounds", "Aktifkan efek suara ketikan")).changed();
                            changed |= ui.add(egui::Slider::new(&mut settings.sound_volume, 0.0..=1.0).text("Volume")).changed();
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if ui.add(rapid_button("Test Correct", false)).clicked() {
                                    audio.play_key(false, true, settings.sound_volume.max(0.3));
                                }
                                if ui.add(rapid_button("Test Error", false)).clicked() {
                                    audio.play_error(true, settings.sound_volume.max(0.3));
                                }
                                if ui.add(rapid_button("Test Result", false)).clicked() {
                                    audio.play_result(true, true, settings.sound_volume.max(0.3));
                                }
                            });
                        }
                        OptionsTab::Shortcuts => {
                            ui.strong(tr(lang, "Keyboard Shortcuts (RapidTyping 5.5)", "Pintasan Keyboard"));
                            egui::ScrollArea::vertical().max_height(265.0).show(ui, |ui| {
                                egui::Grid::new("sc_tbl").num_columns(2).spacing([24.0, 5.0]).striped(true).show(ui, |ui| {
                                    for (k, d) in [
                                        ("Ctrl+1", "Current lesson tab"),
                                        ("Ctrl+2", "Student statistics tab"),
                                        ("Ctrl+3", "Lesson editor tab"),
                                        ("F5 / Esc", "Start / Pause current lesson"),
                                        ("F6", "Previous lesson"),
                                        ("F7", "Next lesson"),
                                        ("F8 / Ctrl+R", "Restart current lesson"),
                                        ("F9 / Ctrl+K", "Show / Hide virtual keyboard"),
                                        ("Ctrl+O", "Open Options dialog"),
                                        ("Ctrl+L", "Switch / Manage student profile"),
                                        ("F11", "Toggle maximize window"),
                                        ("F1", "About Sepuluh Jari"),
                                        ("Back Space", "Erase error / step back character"),
                                    ] {
                                        ui.monospace(egui::RichText::new(k).strong());
                                        ui.label(d);
                                        ui.end_row();
                                    }
                                });
                            });
                        }
                        OptionsTab::Language => {
                            ui.strong("Program language / Bahasa Program");
                            if ui.radio_value(&mut settings.language, LanguageCode::En, "English USA (RapidTyping 5.5 Classic)").changed() {
                                settings.language_id = 1033;
                                changed = true;
                            }
                            if ui.radio_value(&mut settings.language, LanguageCode::Id, "Bahasa Indonesia").changed() {
                                settings.language_id = 1057;
                                changed = true;
                            }
                            ui.separator();
                            changed |= ui.checkbox(&mut settings.show_id_courses, tr(lang, "Include Bahasa Indonesia courses (ID 1–2) in Course dropdown", "Tampilkan kursus Bahasa Indonesia (ID 1–2) di daftar kursus")).changed();
                        }
                    }
                });
            });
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
        *open_tab = None;
    } else {
        *open_tab = Some(current_tab);
    }
    changed
}
