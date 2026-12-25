use egui::{FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

pub const KEYBOARD_FONT_FAMILY: &str = "KeyboardArial";

/// Loads native Windows `courbd.ttf` (Courier New Bold) for lesson text, `segoeui.ttf`
/// for UI controls, and `arial.ttf` for keyboard keycap legends — exact RapidTyping 5.5
/// `Resources\Preference\Font.xml` specification.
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

    let kb_family = FontFamily::Name(KEYBOARD_FONT_FAMILY.into());
    if let Ok(arial) = std::fs::read("C:\\Windows\\Fonts\\arial.ttf") {
        fonts
            .font_data
            .insert("kb_arial".into(), Arc::new(FontData::from_owned(arial)));
        let list = fonts.families.entry(kb_family).or_default();
        list.insert(0, "kb_arial".into());
        if fonts.font_data.contains_key("win_ui") {
            list.push("win_ui".into());
        }
    } else if fonts.font_data.contains_key("win_ui") {
        fonts
            .families
            .entry(kb_family)
            .or_default()
            .push("win_ui".into());
    }

    ctx.set_fonts(fonts);
}
