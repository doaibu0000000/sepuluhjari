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

    // Native Windows fallback fonts matching RapidTyping 5.5's Win32 HMENU font linking
    // so Devanagari (`हिंदी`), Bengali (`বাংলা (ভারত)`), and Simplified/Traditional Chinese
    // (`中文（简体，中国`, `中文（繁體，台灣`) render crisply in the 38-language `Program language` submenu.
    let prop_fallbacks: &[(&str, &[&str])] = &[
        ("win_indic", &["C:\\Windows\\Fonts\\Nirmala.ttc", "C:\\Windows\\Fonts\\mangal.ttf"]),
        (
            "win_cjk",
            &[
                "C:\\Windows\\Fonts\\msyh.ttc",
                "C:\\Windows\\Fonts\\msjh.ttc",
                "C:\\Windows\\Fonts\\simsun.ttc",
            ],
        ),
    ];
    let mut insert_at = if fonts.font_data.contains_key("win_ui") { 1 } else { 0 };
    for (name, candidates) in prop_fallbacks {
        for path in *candidates {
            if let Ok(bytes) = std::fs::read(path) {
                fonts
                    .font_data
                    .insert((*name).into(), Arc::new(FontData::from_owned(bytes)));
                let list = fonts.families.entry(FontFamily::Proportional).or_default();
                let pos = insert_at.min(list.len());
                list.insert(pos, (*name).into());
                insert_at += 1;
                break;
            }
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
