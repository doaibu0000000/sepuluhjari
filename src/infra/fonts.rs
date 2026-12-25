use egui::{FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

/// Loads native Windows `courbd.ttf` (Courier New Bold) for lesson text and `segoeui.ttf`/`arial.ttf`
/// for interface & keyboard legends — matching RapidTyping `Resources\Preference\Font.xml`.
pub fn install_system_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    if let Ok(courbd) = std::fs::read("C:\\Windows\\Fonts\\courbd.ttf") {
        fonts
            .font_data
            .insert("courbd".into(), Arc::new(FontData::from_owned(courbd)));
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "courbd".into());
    }

    for path in ["C:\\Windows\\Fonts\\segoeui.ttf", "C:\\Windows\\Fonts\\arial.ttf"] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("win_ui".into(), Arc::new(FontData::from_owned(bytes)));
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
