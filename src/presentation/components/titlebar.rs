use crate::data::i18n::tr;
use crate::domain::profile::{AppTab, LanguageCode};
use crate::presentation::dialogs::options_dialog::OptionsTab;
use crate::presentation::theme::{
    MENU_HOVER_BLUE, TEXT_PRIMARY, draw_rapid_top_separator, rapid_popup_frame,
};
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Order, Painter, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, ViewportCommand, epaint::PathShape,
};

pub enum TitleBarAction {
    None,
    SelectTab(AppTab),
    OpenOptions(OptionsTab),
    OpenStudents,
    OpenAbout,
    Exit,
}

#[allow(clippy::too_many_arguments)]
pub fn show_titlebar(
    ui: &mut Ui,
    active_tab: AppTab,
    student_name: &str,
    accent: [u8; 3],
    lang: LanguageCode,
    menu_open: &mut bool,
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
        accent[0].saturating_add(0x20),
        accent[1].saturating_add(0x20),
        accent[2].saturating_add(0x20),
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
            }
        }
    }

    let btn_w = 44.0;
    let close_rect = Rect::from_min_size(Pos2::new(bar_rect.right() - btn_w, bar_rect.top()), Vec2::new(btn_w, 45.0));
    let max_rect = Rect::from_min_size(Pos2::new(close_rect.left() - btn_w, bar_rect.top()), Vec2::new(btn_w, 45.0));
    let min_rect = Rect::from_min_size(Pos2::new(max_rect.left() - btn_w, bar_rect.top()), Vec2::new(btn_w, 45.0));
    let menu_rect = Rect::from_min_size(Pos2::new(min_rect.left() - btn_w - 6.0, bar_rect.top()), Vec2::new(btn_w, 45.0));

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

    // Menu ≡ (hidden on full-window Results screen, matching RapidTyping 5.5!)
    if !results_mode {
        let menu_resp = ui
            .interact(menu_rect, Id::unique("tb_menu"), Sense::click())
            .on_hover_text(tr(lang, "Options (Ctrl+O)", "Pengaturan (Ctrl+O)"));
        if *menu_open || menu_resp.hovered() {
            painter.rect_filled(menu_rect, CornerRadius::ZERO, tab_hover_col);
        }
        let mc = menu_rect.center();
        for dy in [-6.0, 0.0, 6.0] {
            painter.line_segment(
                [Pos2::new(mc.x - 9.0, mc.y + dy), Pos2::new(mc.x + 9.0, mc.y + dy)],
                Stroke::new(2.2, Color32::from_rgb(0xDC, 0xDC, 0xDC)),
            );
        }
        if menu_resp.clicked() {
            *menu_open = !*menu_open;
        }
    } else {
        *menu_open = false;
    }

    // Minimize
    let min_resp = ui.interact(min_rect, Id::unique("tb_min"), Sense::click());
    if min_resp.hovered() {
        painter.rect_filled(min_rect, CornerRadius::ZERO, tab_hover_col);
    }
    let c = min_rect.center();
    painter.line_segment(
        [Pos2::new(c.x - 7.0, c.y + 3.0), Pos2::new(c.x + 7.0, c.y + 3.0)],
        Stroke::new(1.8, Color32::from_rgb(0xDC, 0xDC, 0xDC)),
    );
    if min_resp.clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
    }

    // Maximize/Restore
    let max_resp = ui.interact(max_rect, Id::unique("tb_max"), Sense::click());
    if max_resp.hovered() {
        painter.rect_filled(max_rect, CornerRadius::ZERO, tab_hover_col);
    }
    let c = max_rect.center();
    painter.rect_stroke(
        Rect::from_center_size(c, Vec2::new(13.0, 11.0)),
        CornerRadius::ZERO,
        Stroke::new(1.6, Color32::from_rgb(0xDC, 0xDC, 0xDC)),
        StrokeKind::Inside,
    );
    if max_resp.clicked() {
        let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!is_max));
    }

    // Close
    let close_resp = ui.interact(close_rect, Id::unique("tb_close"), Sense::click());
    if close_resp.hovered() {
        painter.rect_filled(close_rect, CornerRadius::ZERO, Color32::from_rgb(0xD9, 0x2B, 0x2B));
    }
    let c = close_rect.center();
    let x_col = if close_resp.hovered() { Color32::WHITE } else { Color32::from_rgb(0xDC, 0xDC, 0xDC) };
    painter.line_segment([Pos2::new(c.x - 6.0, c.y - 6.0), Pos2::new(c.x + 6.0, c.y + 6.0)], Stroke::new(1.9, x_col));
    painter.line_segment([Pos2::new(c.x + 6.0, c.y - 6.0), Pos2::new(c.x - 6.0, c.y + 6.0)], Stroke::new(1.9, x_col));
    if close_resp.clicked() {
        action = TitleBarAction::Exit;
    }

    // Authentic shadowed RapidTyping `≡` Popup Menu (English.xml IDs 1700..1712)
    if *menu_open {
        let popup_outer_w = 256.0;
        let popup_content_w = popup_outer_w - 6.0;
        let popup_pos = Pos2::new((menu_rect.right() - popup_outer_w).max(8.0), bar_rect.bottom() - 1.0);
        let area_resp = egui::Area::new(Id::unique("rt_options_popup"))
            .order(Order::Foreground)
            .fixed_pos(popup_pos)
            .show(ui.ctx(), |ui| {
                rapid_popup_frame().show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::ZERO;
                    let option_rows: &[(&str, &str, &str, OptionsTab)] = &[
                        ("⌨", "Keyboard", "Keyboard & Jari", OptionsTab::Keyboard),
                        ("🎨", "Background and text colour", "Latar & Warna Teks", OptionsTab::Background),
                        ("A", "Font", "Ukuran Font", OptionsTab::Font),
                        ("■", "Themes", "Tema Warna", OptionsTab::Theme),
                        ("🔊", "Sound", "Suara & Volume", OptionsTab::Sound),
                        ("⌘", "Shortcuts", "Pintasan Keyboard", OptionsTab::Shortcuts),
                        ("🌐", "Program language", "Bahasa Program", OptionsTab::Language),
                    ];
                    for &(glyph, en, id, tab) in option_rows {
                        if rapid_menu_row(ui, popup_content_w, glyph, tr(lang, en, id), None, false) {
                            action = TitleBarAction::OpenOptions(tab);
                            *menu_open = false;
                        }
                    }
                    if rapid_menu_row(ui, popup_content_w, "👤", tr(lang, "Logout / Switch student", "Ganti / Tambah Siswa"), Some("Ctrl+L"), true) {
                        action = TitleBarAction::OpenStudents;
                        *menu_open = false;
                    }
                    if rapid_menu_row(ui, popup_content_w, "ℹ", tr(lang, "About", "Tentang Sepuluh Jari"), Some("F1"), false) {
                        action = TitleBarAction::OpenAbout;
                        *menu_open = false;
                    }
                    if rapid_menu_row(ui, popup_content_w, "✕", tr(lang, "Exit", "Keluar"), Some("Alt+F4"), true) {
                        action = TitleBarAction::Exit;
                        *menu_open = false;
                    }
                });
            });

        if ui.input(|i| i.pointer.any_click()) {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                if !area_resp.response.rect.contains(pos) && !menu_rect.contains(pos) {
                    *menu_open = false;
                }
            }
        }
    }

    action
}

fn rapid_menu_row(
    ui: &mut Ui,
    content_w: f32,
    glyph: &str,
    label: &str,
    shortcut: Option<&str>,
    top_separator: bool,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(content_w, 30.0), Sense::click());
    if top_separator {
        draw_rapid_top_separator(ui.painter(), rect);
    }
    let draw_rect = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - 3.0));
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(draw_rect, CornerRadius::ZERO, MENU_HOVER_BLUE);
    }
    let fg = if hovered { Color32::WHITE } else { TEXT_PRIMARY };
    let muted = if hovered { Color32::from_rgb(0xE0, 0xEC, 0xFF) } else { Color32::from_rgb(0x6E, 0x76, 0x80) };
    let cy = draw_rect.center().y;

    ui.painter().text(
        Pos2::new(draw_rect.left() + 14.0, cy),
        Align2::CENTER_CENTER,
        glyph,
        FontId::proportional(13.5),
        fg,
    );
    ui.painter().text(
        Pos2::new(draw_rect.left() + 32.0, cy),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.5),
        fg,
    );
    if let Some(sc) = shortcut {
        ui.painter().text(
            Pos2::new(draw_rect.right() - 8.0, cy),
            Align2::RIGHT_CENTER,
            sc,
            FontId::proportional(12.5),
            muted,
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
