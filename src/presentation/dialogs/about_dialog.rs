use crate::data::i18n::tr;
use crate::domain::profile::LanguageCode;
use crate::presentation::dialogs::chrome::show_rapid_dialog;
use crate::presentation::theme::rapid_button;
use egui::{Color32, Vec2};

pub fn show_about_dialog(
    ctx: &egui::Context,
    open: &mut bool,
    accent: [u8; 3],
    lang: LanguageCode,
    app_icon: Option<&egui::TextureHandle>,
) {
    if !*open {
        return;
    }
    let mut should_close = false;

    let (_, x_closed) = show_rapid_dialog(
        ctx,
        "rt_about_dialog",
        tr(lang, "About Sepuluh Jari", "Tentang Sepuluh Jari"),
        accent,
        Vec2::new(470.0, 290.0),
        app_icon,
        |ui| {
            ui.horizontal_top(|ui| {
                if let Some(tex) = app_icon {
                    ui.image((tex.id(), Vec2::splat(78.0)));
                    ui.add_space(12.0);
                }
                ui.vertical(|ui| {
                    ui.heading(egui::RichText::new("Sepuluh Jari 1.0").strong().size(20.0));
                    ui.label(
                        egui::RichText::new("100% Pure Rust + egui Native Desktop Tutor")
                            .color(Color32::from_rgb(0x1E, 0x50, 0xE8))
                            .strong(),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(tr(
                            lang,
                            "Touch-typing desktop application crafted in pure Rust and egui with smooth Catmull-Rom translucent hand guides, 8C01 color-coded keyboard + Numpad, 5-level curriculum, Backspace error correction, student statistics, and lesson editor.",
                            "Aplikasi belajar mengetik 10 jari native Windows yang dibangun 100% dengan Rust + egui, lengkap dengan panduan tangan transparan halus, keyboard berwarna 8C01 + Numpad, koreksi Backspace, statistik perkembangan, dan editor pelajaran.",
                        ))
                        .size(12.5)
                        .color(Color32::from_rgb(0x47, 0x55, 0x69)),
                    );
                    ui.add_space(6.0);
                    ui.hyperlink_to("GitHub: doaibu0000000/sepuluhjari", "https://github.com/doaibu0000000/sepuluhjari");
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
        *open = false;
    }
}
