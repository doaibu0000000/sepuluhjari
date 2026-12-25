use crate::data::i18n::tr;
use crate::domain::profile::{AppTab, LanguageCode};
use crate::presentation::dialogs::options_dialog::OptionsTab;
use crate::presentation::theme::{MENU_HOVER_BLUE, MENU_SEPARATOR, TEXT_PRIMARY, rapid_popup_frame};
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Order, Painter, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, ViewportCommand, epaint::PathShape,
};

pub enum TitleBarAction {
    None,
    SelectTab(AppTab),
    OpenOptions(OptionsTab),
    SelectLanguage(u32),
    OpenHelp,
    OpenHomePage,
    OpenUpdate,
    OpenStudents,
    OpenAbout,
    Exit,
}

/// Complete RapidTyping 5.5 language catalog (`Resources\Language\Default.xml` + `All.xml`),
/// sorted in the exact order shown in `Program language ▸` submenu (`media_1798166046948_50724d4d.png`).
pub const RAPID_LANGUAGES: &[(u32, &str)] = &[
    (1057, "Bahasa Indonesia"),
    (5146, "Bosanski"),
    (1031, "Deutsch"),
    (1061, "Eesti"),
    (2057, "English"),
    (1033, "English USA"),
    (1034, "Español"),
    (1036, "Français"),
    (1040, "Italiano"),
    (1062, "Latvijas"),
    (1063, "Lietuvių"),
    (1038, "Magyar"),
    (1043, "Nederlands"),
    (1091, "O'zbekiston"),
    (1045, "Polski"),
    (2070, "Português"),
    (1046, "Português Brasil"),
    (1052, "Shqipe"),
    (1060, "Slovenski"),
    (1051, "Slovenský"),
    (1035, "Suomi"),
    (1066, "Tiếng Việt"),
    (1055, "Türk türkçe"),
    (1029, "Čeština"),
    (1032, "Ελληνικά"),
    (11049, "Аҧсуа"),
    (1026, "Български"),
    (1049, "Русский"),
    (3098, "Српски"),
    (1058, "Українська"),
    (1067, "Հայերեն"),
    (1025, "عربي"),
    (1065, "فارسی"),
    (1170, "کوردی سۆرانی"),
    (1081, "हिंदी"),
    (1093, "বাংলা (ভারত)"),
    (2052, "中文（简体，中国"),
    (1028, "中文（繁體，台灣"),
];

#[allow(clippy::too_many_arguments)]
pub fn show_titlebar(
    ui: &mut Ui,
    active_tab: AppTab,
    student_name: &str,
    accent: [u8; 3],
    lang: LanguageCode,
    active_lang_id: u32,
    menu_open: &mut bool,
    lang_submenu_open: &mut bool,
    results_mode: bool,
    app_icon: Option<&egui::TextureHandle>,
) -> TitleBarAction {
    let mut action = TitleBarAction::None;

    let full_rect = ui.available_rect_before_wrap();
    let bar_rect = Rect::from_min_size(full_rect.min, Vec2::new(full_rect.width(), 45.0));
    ui.allocate_rect(bar_rect, Sense::hover());

    let painter = ui.painter_at(bar_rect);
    let base_col = Color32::from_rgb(accent[0], accent[1], accent[2]);
    let tab_active_col = Color32::from_rgb(
        accent[0].saturating_add(0x40),
        accent[1].saturating_add(0x40),
        accent[2].saturating_add(0x40),
    );
    let tab_hover_col = Color32::from_rgb(
        accent[0].saturating_add(0x1E),
        accent[1].saturating_add(0x1E),
        accent[2].saturating_add(0x1E),
    );

    painter.rect_filled(bar_rect, CornerRadius::ZERO, base_col);
    painter.line_segment(
        [
            Pos2::new(bar_rect.left(), bar_rect.bottom() - 0.5),
            Pos2::new(bar_rect.right(), bar_rect.bottom() - 0.5),
        ],
        Stroke::new(1.0, Color32::from_rgb(0x20, 0x20, 0x20)),
    );

    let tabs = [
        (AppTab::Lesson, tr(lang, "Current lesson (Ctrl+1)", "Latihan saat ini (Ctrl+1)")),
        (AppTab::Statistics, tr(lang, "Student statistics (Ctrl+2)", "Statistik siswa (Ctrl+2)")),
        (AppTab::Editor, tr(lang, "Lesson editor (Ctrl+3)", "Editor pelajaran (Ctrl+3)")),
    ];

    let tab_w = 64.0;
    let tab_start_x = bar_rect.left() + 7.0;

    if !results_mode {
        for (idx, (tab, tip)) in tabs.iter().enumerate() {
            let r = Rect::from_min_size(
                Pos2::new(tab_start_x + idx as f32 * tab_w, bar_rect.top()),
                Vec2::new(tab_w, bar_rect.height()),
            );
            let resp = ui
                .interact(r, ui.make_persistent_id(("tb_tab", idx)), Sense::click())
                .on_hover_text(*tip);
            let is_active = active_tab == *tab;
            if is_active {
                painter.rect_filled(r, CornerRadius::ZERO, tab_active_col);
            } else if resp.hovered() {
                painter.rect_filled(r, CornerRadius::ZERO, tab_hover_col);
            }
            let icon_col = if is_active {
                Color32::from_rgb(0xF2, 0xF2, 0xF2)
            } else {
                Color32::from_rgb(0xC2, 0xC2, 0xC2)
            };
            match tab {
                AppTab::Lesson => draw_rabbit_icon(&painter, r.center(), icon_col),
                AppTab::Statistics => draw_stats_icon(&painter, r.center(), icon_col),
                AppTab::Editor => draw_editor_icon(&painter, r.center(), icon_col),
            }
            if resp.clicked() {
                action = TitleBarAction::SelectTab(*tab);
                *menu_open = false;
                *lang_submenu_open = false;
            }
        }
    }

    // Exact RapidTyping 5.5 `Themes\Layout\Default\1-1.xml` top-right buttons (`MainButton.png`, 45x45 each):
    // Close: R=0..45, Max: R=45..90, Min: R=90..135, Options ≡: R=154..199 (`19px` gap before `_`!)
    let btn_w = 45.0;
    let close_rect = Rect::from_min_size(Pos2::new(bar_rect.right() - btn_w, bar_rect.top()), Vec2::new(btn_w, 45.0));
    let max_rect = Rect::from_min_size(Pos2::new(close_rect.left() - btn_w, bar_rect.top()), Vec2::new(btn_w, 45.0));
    let min_rect = Rect::from_min_size(Pos2::new(max_rect.left() - btn_w, bar_rect.top()), Vec2::new(btn_w, 45.0));
    let menu_rect = Rect::from_min_size(Pos2::new(bar_rect.right() - 199.0, bar_rect.top()), Vec2::new(btn_w, 45.0));

    let drag_rect = Rect::from_min_max(
        Pos2::new(if results_mode { bar_rect.left() } else { tab_start_x + 3.0 * tab_w }, bar_rect.top()),
        Pos2::new(if results_mode { min_rect.left() } else { menu_rect.left() }, bar_rect.bottom()),
    );
    let drag_resp = ui.interact(drag_rect, Id::unique("titlebar_drag"), Sense::click_and_drag());
    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if drag_resp.double_clicked() {
        let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!is_max));
    }

    let title = format!("{student_name} - Sepuluh Jari 1.0");
    if let Some(tex) = app_icon {
        let galley = painter.layout_no_wrap(
            title.clone(),
            FontId::proportional(13.5),
            Color32::from_rgb(0xEB, 0xEB, 0xEB),
        );
        let total_w = 19.0 + 7.0 + galley.size().x;
        let start_x = bar_rect.center().x - total_w * 0.5;
        let icon_r = Rect::from_center_size(Pos2::new(start_x + 9.5, bar_rect.center().y), Vec2::splat(19.0));
        painter.image(
            tex.id(),
            icon_r,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        painter.galley(
            Pos2::new(start_x + 26.0, bar_rect.center().y - galley.size().y * 0.5),
            galley,
            Color32::WHITE,
        );
    } else {
        painter.text(
            bar_rect.center(),
            Align2::CENTER_CENTER,
            title,
            FontId::proportional(13.5),
            Color32::from_rgb(0xEB, 0xEB, 0xEB),
        );
    }

    let glyph_col = Color32::from_rgb(0xAE, 0xAE, 0xAE);
    let glyph_hover = Color32::from_rgb(0xE8, 0xE8, 0xE8);

    // Options `≡` button (exact `MainButton.png`: 3 thick 3.4px bars, 23px wide!)
    if !results_mode {
        let menu_resp = ui
            .interact(menu_rect, Id::unique("tb_menu"), Sense::click())
            .on_hover_text(tr(lang, "Options", "Pengaturan"));
        if !*menu_open && menu_resp.hovered() {
            painter.rect_filled(menu_rect, CornerRadius::ZERO, tab_hover_col);
        }
        let mc = menu_rect.center();
        let col = if menu_resp.hovered() { glyph_hover } else { glyph_col };
        for dy in [-6.5_f32, 0.0, 6.5] {
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(mc.x, mc.y + dy), Vec2::new(23.0, 3.4)),
                CornerRadius::ZERO,
                col,
            );
        }
        if menu_resp.clicked() {
            *menu_open = !*menu_open;
            *lang_submenu_open = false;
        }
    } else {
        *menu_open = false;
        *lang_submenu_open = false;
    }

    // Minimize `_` (`MainButton.png`: bottom-aligned thick horizontal bar!)
    let min_resp = ui.interact(min_rect, Id::unique("tb_min"), Sense::click());
    if min_resp.hovered() {
        painter.rect_filled(min_rect, CornerRadius::ZERO, tab_hover_col);
    }
    let c = min_rect.center();
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(c.x, c.y + 6.5), Vec2::new(16.0, 3.0)),
        CornerRadius::ZERO,
        if min_resp.hovered() { glyph_hover } else { glyph_col },
    );
    if min_resp.clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
    }

    // Maximize / Restore `□` (`MainButton.png`: crisp 2.4px thick frame, double-square when maximized!)
    let max_resp = ui.interact(max_rect, Id::unique("tb_max"), Sense::click());
    if max_resp.hovered() {
        painter.rect_filled(max_rect, CornerRadius::ZERO, tab_hover_col);
    }
    let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
    let mc = max_rect.center();
    let max_col = if max_resp.hovered() { glyph_hover } else { glyph_col };
    if is_max {
        let back = Rect::from_center_size(Pos2::new(mc.x + 2.5, mc.y - 2.0), Vec2::new(13.0, 10.5));
        let front = Rect::from_center_size(Pos2::new(mc.x - 2.0, mc.y + 2.5), Vec2::new(13.0, 10.5));
        painter.rect_stroke(back, CornerRadius::ZERO, Stroke::new(2.0, max_col), StrokeKind::Inside);
        painter.rect_filled(front, CornerRadius::ZERO, if max_resp.hovered() { tab_hover_col } else { base_col });
        painter.rect_stroke(front, CornerRadius::ZERO, Stroke::new(2.2, max_col), StrokeKind::Inside);
    } else {
        painter.rect_stroke(
            Rect::from_center_size(Pos2::new(mc.x, mc.y + 0.5), Vec2::new(16.0, 13.0)),
            CornerRadius::ZERO,
            Stroke::new(2.4, max_col),
            StrokeKind::Inside,
        );
    }
    if max_resp.clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!is_max));
    }

    // Close `×` (`MainButton.png`: thick 3.0px cross!)
    let close_resp = ui.interact(close_rect, Id::unique("tb_close"), Sense::click());
    if close_resp.hovered() {
        painter.rect_filled(close_rect, CornerRadius::ZERO, Color32::from_rgb(0xD9, 0x2B, 0x2B));
    }
    let cc = close_rect.center();
    let x_col = if close_resp.hovered() { Color32::WHITE } else { glyph_col };
    painter.line_segment([Pos2::new(cc.x - 6.0, cc.y - 6.0), Pos2::new(cc.x + 6.0, cc.y + 6.0)], Stroke::new(3.0, x_col));
    painter.line_segment([Pos2::new(cc.x + 6.0, cc.y - 6.0), Pos2::new(cc.x - 6.0, cc.y + 6.0)], Stroke::new(3.0, x_col));
    if close_resp.clicked() {
        action = TitleBarAction::Exit;
    }

    // ===== EXACT RAPIDTYPING 5.5 `≡` OPTIONS POPUP (`266 x 428` px, 13 items, 5 separators, `0x1400c11a6`) =====
    if *menu_open {
        let popup_outer_w = 266.0_f32;
        let popup_content_w = popup_outer_w - 6.0;
        let screen_r = ui.ctx().content_rect();
        // Align right under `≡` left edge when space allows, otherwise flush inside right window edge so never clipped!
        let popup_x = if menu_rect.left() + popup_outer_w <= screen_r.right() - 2.0 {
            menu_rect.left()
        } else {
            (screen_r.right() - popup_outer_w - 6.0).max(8.0)
        };
        let popup_y = bar_rect.bottom() - 1.0;

        let is_uk = active_lang_id == 2057;
        let lbl_keyboard = tr(lang, "Keyboard...", "Keyboard...");
        let lbl_bg = match lang {
            LanguageCode::Id => "Warna latar dan teks...",
            LanguageCode::En => if is_uk { "Background and text colour..." } else { "Background and text color..." },
        };
        let lbl_font = tr(lang, "Font...", "Huruf...");
        let lbl_sound = tr(lang, "Sound...", "Bunyi...");
        let lbl_themes = tr(lang, "Themes...", "Tema...");
        let lbl_shortcuts = tr(lang, "Shortcuts...", "Shortcut...");
        let lbl_lang = tr(lang, "Program language", "Bahasa program");
        let lbl_help = tr(lang, "Help...", "Bantuan...");
        let lbl_home = tr(lang, "Home page...", "Halaman Awal...");
        let lbl_update = tr(lang, "Update...", "Update...");
        let lbl_about = tr(lang, "About...", "Tentang...");
        let lbl_logout = tr(lang, "Logout", "Ganti siswa");
        let lbl_exit = tr(lang, "Exit", "Keluar");

        let mut lang_row_top = popup_y + 180.0;
        let mut next_lang_open = *lang_submenu_open;
        let mut popup_rects: Vec<Rect> = Vec::new();

        let r1 = egui::Area::new(Id::unique("rt_options_popup"))
            .order(Order::Foreground)
            .fixed_pos(Pos2::new(popup_x, popup_y))
            .show(ui.ctx(), |ui| {
                rapid_popup_frame().show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;

                    // Group 1: Keyboard..., Background and text color..., Font..., Sound...
                    for (lbl, tab) in [
                        (lbl_keyboard, OptionsTab::Keyboard),
                        (lbl_bg, OptionsTab::Background),
                        (lbl_font, OptionsTab::Font),
                        (lbl_sound, OptionsTab::Sound),
                    ] {
                        let resp = options_menu_row(ui, popup_content_w, lbl, false, false);
                        if resp.hovered() {
                            next_lang_open = false;
                        }
                        if resp.clicked() {
                            action = TitleBarAction::OpenOptions(tab);
                            *menu_open = false;
                            next_lang_open = false;
                        }
                    }

                    options_menu_separator(ui, popup_content_w);

                    // Group 2: Themes..., Shortcuts..., Program language ▸
                    for (lbl, tab) in [
                        (lbl_themes, OptionsTab::Theme),
                        (lbl_shortcuts, OptionsTab::Shortcuts),
                    ] {
                        let resp = options_menu_row(ui, popup_content_w, lbl, false, false);
                        if resp.hovered() {
                            next_lang_open = false;
                        }
                        if resp.clicked() {
                            action = TitleBarAction::OpenOptions(tab);
                            *menu_open = false;
                            next_lang_open = false;
                        }
                    }
                    let lang_resp = options_menu_row(ui, popup_content_w, lbl_lang, true, *lang_submenu_open);
                    lang_row_top = lang_resp.rect.top();
                    if lang_resp.hovered() || lang_resp.clicked() {
                        next_lang_open = true;
                    }

                    options_menu_separator(ui, popup_content_w);

                    // Group 3: Help...
                    let help_resp = options_menu_row(ui, popup_content_w, lbl_help, false, false);
                    if help_resp.hovered() {
                        next_lang_open = false;
                    }
                    if help_resp.clicked() {
                        action = TitleBarAction::OpenHelp;
                        *menu_open = false;
                        next_lang_open = false;
                    }

                    options_menu_separator(ui, popup_content_w);

                    // Group 4: Home page..., Update...
                    let home_resp = options_menu_row(ui, popup_content_w, lbl_home, false, false);
                    if home_resp.hovered() {
                        next_lang_open = false;
                    }
                    if home_resp.clicked() {
                        action = TitleBarAction::OpenHomePage;
                        *menu_open = false;
                        next_lang_open = false;
                    }
                    let upd_resp = options_menu_row(ui, popup_content_w, lbl_update, false, false);
                    if upd_resp.hovered() {
                        next_lang_open = false;
                    }
                    if upd_resp.clicked() {
                        action = TitleBarAction::OpenUpdate;
                        *menu_open = false;
                        next_lang_open = false;
                    }

                    options_menu_separator(ui, popup_content_w);

                    // Group 5: About...
                    let abt_resp = options_menu_row(ui, popup_content_w, lbl_about, false, false);
                    if abt_resp.hovered() {
                        next_lang_open = false;
                    }
                    if abt_resp.clicked() {
                        action = TitleBarAction::OpenAbout;
                        *menu_open = false;
                        next_lang_open = false;
                    }

                    options_menu_separator(ui, popup_content_w);

                    // Group 6: Logout, Exit
                    let log_resp = options_menu_row(ui, popup_content_w, lbl_logout, false, false);
                    if log_resp.hovered() {
                        next_lang_open = false;
                    }
                    if log_resp.clicked() {
                        action = TitleBarAction::OpenStudents;
                        *menu_open = false;
                        next_lang_open = false;
                    }
                    let exit_resp = options_menu_row(ui, popup_content_w, lbl_exit, false, false);
                    if exit_resp.hovered() {
                        next_lang_open = false;
                    }
                    if exit_resp.clicked() {
                        action = TitleBarAction::Exit;
                        *menu_open = false;
                        next_lang_open = false;
                    }
                });
            })
            .response
            .rect;
        popup_rects.push(r1);

        // ===== EXACT RAPIDTYPING 5.5 CASCADING `Program language ▸` SUBMENU (`140 x 728` px, 19px rows, `✓` + bold active!) =====
        if next_lang_open {
            let sub_outer_w = 140.0_f32;
            let sub_content_w = sub_outer_w - 6.0;
            let row_h = 19.0_f32; // 38 * 19 + 6 = 728px (exact match to RapidTyping 5.5!)
            let ideal_h = RAPID_LANGUAGES.len() as f32 * row_h + 6.0;
            let max_avail_h = (screen_r.height() - bar_rect.height() - 10.0).max(200.0);
            let sub_h = ideal_h.min(max_avail_h);

            // Flip left when right edge would clip outside viewport (exact Win32 TrackPopupMenuEx edge flip!)
            let sub_x = if r1.right() + sub_outer_w <= screen_r.right() - 2.0 {
                r1.right() - 1.0
            } else {
                (r1.left() - sub_outer_w + 1.0).max(6.0)
            };
            let sub_y = (lang_row_top - 2.0)
                .min(screen_r.bottom() - sub_h - 6.0)
                .max(bar_rect.bottom() - 1.0);

            let r2 = egui::Area::new(Id::unique("rt_lang_submenu"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(sub_x, sub_y))
                .show(ui.ctx(), |ui| {
                    rapid_popup_frame().show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        ui.set_min_width(sub_content_w);
                        ui.set_max_width(sub_content_w);
                        if ideal_h > max_avail_h {
                            egui::ScrollArea::vertical()
                                .max_width(sub_content_w)
                                .max_height(max_avail_h - 6.0)
                                .auto_shrink([true, true])
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                                    for &(lid, lname) in RAPID_LANGUAGES {
                                        if lang_submenu_row(ui, sub_content_w - 10.0, row_h, lname, lid == active_lang_id) {
                                            action = TitleBarAction::SelectLanguage(lid);
                                            *menu_open = false;
                                            next_lang_open = false;
                                        }
                                    }
                                });
                        } else {
                            for &(lid, lname) in RAPID_LANGUAGES {
                                if lang_submenu_row(ui, sub_content_w, row_h, lname, lid == active_lang_id) {
                                    action = TitleBarAction::SelectLanguage(lid);
                                    *menu_open = false;
                                    next_lang_open = false;
                                }
                            }
                        }
                    });
                })
                .response
                .rect;
            popup_rects.push(r2);
        }

        *lang_submenu_open = next_lang_open;

        if ui.input(|i| i.pointer.any_click()) {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                let inside = popup_rects.iter().any(|r| r.contains(pos)) || menu_rect.contains(pos);
                if !inside {
                    *menu_open = false;
                    *lang_submenu_open = false;
                }
            }
        }
    }

    action
}

/// Exact RapidTyping 5.5 `≡` Options popup item (`30px` pitch -> `27px` `#0078D4` hover bar + `3px` gap,
/// NO emoji icons, NO shortcut column, `Segoe UI 15px` at `dx=33px` from popup border!).
fn options_menu_row(
    ui: &mut Ui,
    content_w: f32,
    label: &str,
    has_submenu: bool,
    is_expanded: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(content_w, 30.0), Sense::click());
    let draw_rect = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - 3.0));
    let highlighted = is_expanded || resp.hovered();
    if highlighted {
        ui.painter().rect_filled(draw_rect, CornerRadius::ZERO, MENU_HOVER_BLUE);
    }
    let fg = if highlighted { Color32::WHITE } else { TEXT_PRIMARY };
    let cy = draw_rect.center().y;

    ui.painter().text(
        Pos2::new(draw_rect.left() + 30.0, cy),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(15.0),
        fg,
    );
    if has_submenu {
        let ax = draw_rect.right() - 8.5;
        ui.painter().add(Shape::convex_polygon(
            vec![
                Pos2::new(ax - 2.0, cy - 4.0),
                Pos2::new(ax + 2.5, cy),
                Pos2::new(ax - 2.0, cy + 4.0),
            ],
            fg,
            Stroke::NONE,
        ));
    }
    resp
}

/// Exact RapidTyping 5.5 horizontal 1px `#A0A0A0` separator inside `≡` Options menu (`6.4px` total band).
fn options_menu_separator(ui: &mut Ui, content_w: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(content_w, 6.4), Sense::hover());
    let y = rect.top() + 1.5;
    ui.painter().line_segment(
        [Pos2::new(rect.left() + 0.5, y), Pos2::new(rect.right() - 0.5, y)],
        Stroke::new(1.0, MENU_SEPARATOR),
    );
}

/// Exact RapidTyping 5.5 compact `Program language` submenu row (`19px` height, `Segoe UI 13px`,
/// crisp black checkmark `✓` on left + bold text for active language!).
fn lang_submenu_row(ui: &mut Ui, content_w: f32, row_h: f32, label: &str, active: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(content_w, row_h), Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, MENU_HOVER_BLUE);
    }
    let fg = if hovered { Color32::WHITE } else { TEXT_PRIMARY };
    let cy = rect.center().y;

    if active {
        // Crisp small left checkmark `✓` (`media_1798166046948_50724d4d.png` left of `English USA`)
        let cx = rect.left() + 8.0;
        ui.painter().add(Shape::Path(PathShape::line(
            vec![
                Pos2::new(cx - 2.8, cy + 0.2),
                Pos2::new(cx - 0.5, cy + 2.8),
                Pos2::new(cx + 3.8, cy - 2.8),
            ],
            Stroke::new(1.8, fg),
        )));
    }

    let text_pos = Pos2::new(rect.left() + 18.0, cy);
    ui.painter().text(text_pos, Align2::LEFT_CENTER, label, FontId::proportional(13.0), fg);
    if active {
        // Synthetic bold matching RapidTyping's bold active language (`English USA`)!
        ui.painter().text(
            Pos2::new(text_pos.x + 0.65, text_pos.y),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(13.0),
            fg,
        );
    }
    resp.clicked()
}

fn draw_rabbit_icon(p: &Painter, c: Pos2, col: Color32) {
    let pts = vec![
        Pos2::new(c.x - 11.0, c.y + 3.0),
        Pos2::new(c.x - 7.0, c.y - 3.0),
        Pos2::new(c.x + 2.0, c.y - 6.0),
        Pos2::new(c.x + 7.0, c.y - 11.0),
        Pos2::new(c.x + 11.0, c.y - 8.0),
        Pos2::new(c.x + 12.0, c.y - 2.0),
        Pos2::new(c.x + 6.0, c.y + 2.0),
        Pos2::new(c.x + 2.0, c.y + 8.0),
        Pos2::new(c.x + 5.0, c.y + 12.0),
        Pos2::new(c.x - 3.0, c.y + 8.0),
        Pos2::new(c.x - 7.0, c.y + 6.0),
    ];
    p.add(Shape::convex_polygon(pts, col, Stroke::NONE));
    p.line_segment([Pos2::new(c.x + 5.0, c.y - 9.0), Pos2::new(c.x - 6.0, c.y - 11.0)], Stroke::new(2.5, col));
    p.line_segment([Pos2::new(c.x + 2.0, c.y - 7.0), Pos2::new(c.x - 9.0, c.y - 7.0)], Stroke::new(2.2, col));
    p.line_segment([Pos2::new(c.x - 14.0, c.y - 1.0), Pos2::new(c.x - 9.0, c.y - 1.0)], Stroke::new(1.8, col));
}

fn draw_stats_icon(p: &Painter, c: Pos2, col: Color32) {
    let heights = [6.0, 9.0, 12.0, 14.0, 16.0];
    let start_x = c.x - 12.5;
    for (i, &h) in heights.iter().enumerate() {
        let x = start_x + i as f32 * 5.2;
        p.rect_filled(
            Rect::from_min_size(Pos2::new(x, c.y + 11.0 - h), Vec2::new(3.6, h)),
            CornerRadius::ZERO,
            col,
        );
    }
    let line_pts = vec![
        Pos2::new(c.x - 10.0, c.y - 2.0),
        Pos2::new(c.x - 3.0, c.y - 7.0),
        Pos2::new(c.x + 3.0, c.y - 6.0),
        Pos2::new(c.x + 10.0, c.y - 11.0),
    ];
    p.add(Shape::Path(PathShape::line(line_pts.clone(), Stroke::new(1.7, col))));
    for pt in line_pts {
        p.circle_filled(pt, 2.2, col);
    }
}

fn draw_editor_icon(p: &Painter, c: Pos2, col: Color32) {
    let body = vec![
        Pos2::new(c.x + 4.0, c.y - 12.0),
        Pos2::new(c.x + 12.0, c.y - 4.0),
        Pos2::new(c.x - 2.0, c.y + 10.0),
        Pos2::new(c.x - 10.0, c.y + 2.0),
    ];
    p.add(Shape::Path(PathShape::closed_line(body, Stroke::new(2.2, col))));
    let tip = vec![
        Pos2::new(c.x - 10.0, c.y + 2.0),
        Pos2::new(c.x - 2.0, c.y + 10.0),
        Pos2::new(c.x - 12.0, c.y + 11.0),
    ];
    p.add(Shape::convex_polygon(tip, col, Stroke::NONE));
    p.line_segment(
        [Pos2::new(c.x - 1.0, c.y - 7.0), Pos2::new(c.x + 7.0, c.y + 1.0)],
        Stroke::new(2.0, col),
    );
}
