use crate::model::{AppTab, LanguageCode};
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Order, Painter, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, ViewportCommand, epaint::PathShape,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionsDialogKind {
    Keyboard,
    Background,
    Font,
    Theme,
    Sound,
    Language,
    Students,
    About,
}

pub enum TitleBarAction {
    None,
    SelectTab(AppTab),
    OpenDialog(OptionsDialogKind),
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
    app_icon: Option<&egui::TextureHandle>,
) -> TitleBarAction {
    let mut action = TitleBarAction::None;

    let full_rect = ui.available_rect_before_wrap();
    let bar_rect = Rect::from_min_size(full_rect.min, Vec2::new(full_rect.width(), 45.0));
    ui.allocate_rect(bar_rect, Sense::hover());

    let painter = ui.painter_at(bar_rect);
    let base_col = Color32::from_rgb(accent[0], accent[1], accent[2]);
    let tab_active_col = Color32::from_rgb(
        accent[0].saturating_add(0x3F),
        accent[1].saturating_add(0x3F),
        accent[2].saturating_add(0x3F),
    );
    let tab_hover_col = Color32::from_rgb(
        accent[0].saturating_add(0x20),
        accent[1].saturating_add(0x20),
        accent[2].saturating_add(0x20),
    );

    // Dark RapidTyping titlebar fill + bottom seam
    painter.rect_filled(bar_rect, CornerRadius::ZERO, base_col);
    painter.line_segment(
        [
            Pos2::new(bar_rect.left(), bar_rect.bottom() - 0.5),
            Pos2::new(bar_rect.right(), bar_rect.bottom() - 0.5),
        ],
        Stroke::new(1.0, Color32::from_rgb(0x20, 0x20, 0x20)),
    );

    // ===== LEFT 3 RAPIDTYPING ICON TABS (64px x 45px each, starting at x+7) =====
    let tabs = [
        (AppTab::Lesson, if lang == LanguageCode::En { "Current lesson" } else { "Latihan saat ini" }),
        (AppTab::Statistics, if lang == LanguageCode::En { "Student statistics" } else { "Statistik siswa" }),
        (AppTab::Editor, if lang == LanguageCode::En { "Lesson editor" } else { "Editor pelajaran" }),
    ];

    let tab_w = 64.0;
    let tab_start_x = bar_rect.left() + 7.0;

    for (idx, (tab, tip)) in tabs.iter().enumerate() {
        let r = Rect::from_min_size(
            Pos2::new(tab_start_x + idx as f32 * tab_w, bar_rect.top()),
            Vec2::new(tab_w, bar_rect.height()),
        );
        let resp = ui.interact(r, ui.make_persistent_id(("tb_tab", idx)), Sense::click()).on_hover_text(*tip);
        let is_active = active_tab == *tab;
        if is_active {
            painter.rect_filled(r, CornerRadius::ZERO, tab_active_col);
        } else if resp.hovered() {
            painter.rect_filled(r, CornerRadius::ZERO, tab_hover_col);
        }
        let icon_col = if is_active {
            Color32::from_rgb(0xF0, 0xF0, 0xF0)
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

    // ===== RIGHT BUTTONS: Menu ≡, Minimize —, Maximize □, Close ✕ =====
    let btn_w = 44.0;
    let close_rect = Rect::from_min_size(Pos2::new(bar_rect.right() - btn_w, bar_rect.top()), Vec2::new(btn_w, 45.0));
    let max_rect = Rect::from_min_size(Pos2::new(close_rect.left() - btn_w, bar_rect.top()), Vec2::new(btn_w, 45.0));
    let min_rect = Rect::from_min_size(Pos2::new(max_rect.left() - btn_w, bar_rect.top()), Vec2::new(btn_w, 45.0));
    let menu_rect = Rect::from_min_size(Pos2::new(min_rect.left() - btn_w - 6.0, bar_rect.top()), Vec2::new(btn_w, 45.0));

    // Draggable center region
    let drag_rect = Rect::from_min_max(
        Pos2::new(tab_start_x + 3.0 * tab_w, bar_rect.top()),
        Pos2::new(menu_rect.left(), bar_rect.bottom()),
    );
    let drag_resp = ui.interact(drag_rect, Id::unique("titlebar_drag"), Sense::click_and_drag());
    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if drag_resp.double_clicked() {
        let is_max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!is_max));
    }

    // Centered window title matching "agung - RapidTyping 5.5" -> "agung - Sepuluh Jari 5.5"
    let title = format!("{student_name} - Sepuluh Jari 5.5");
    if let Some(tex) = app_icon {
        let galley = painter.layout_no_wrap(title.clone(), FontId::proportional(13.5), Color32::from_rgb(0xE8, 0xE8, 0xE8));
        let total_w = 18.0 + 7.0 + galley.size().x;
        let start_x = bar_rect.center().x - total_w * 0.5;
        let icon_r = Rect::from_center_size(Pos2::new(start_x + 9.0, bar_rect.center().y), Vec2::splat(18.0));
        painter.image(tex.id(), icon_r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        painter.galley(Pos2::new(start_x + 25.0, bar_rect.center().y - galley.size().y * 0.5), galley, Color32::WHITE);
    } else {
        painter.text(
            bar_rect.center(),
            Align2::CENTER_CENTER,
            title,
            FontId::proportional(13.5),
            Color32::from_rgb(0xE8, 0xE8, 0xE8),
        );
    }

    // Menu ≡ button
    let menu_resp = ui.interact(menu_rect, Id::unique("tb_menu"), Sense::click())
        .on_hover_text(if lang == LanguageCode::En { "Options" } else { "Menu & Pengaturan" });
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

    // Minimize button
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

    // Maximize/Restore button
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

    // Close button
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

    // ===== DROPDOWN OPTIONS POPUP MENU (exact RapidTyping ≡ menu!) =====
    if *menu_open {
        let popup_pos = Pos2::new((menu_rect.right() - 220.0).max(8.0), bar_rect.bottom() + 1.0);
        let area_resp = egui::Area::new(Id::unique("rt_options_popup"))
            .order(Order::Foreground)
            .fixed_pos(popup_pos)
            .show(ui.ctx(), |ui| {
                egui::Frame::NONE
                    .fill(Color32::from_rgb(0xF5, 0xF5, 0xF5))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x9A, 0x9A, 0x9A)))
                    .inner_margin(egui::Margin::symmetric(4, 5))
                    .show(ui, |ui| {
                        ui.set_min_width(214.0);
                        let items: &[(&str, &str, Option<OptionsDialogKind>)] = &[
                            ("Keyboard", "Keyboard & Jari", Some(OptionsDialogKind::Keyboard)),
                            ("Background and text colour", "Latar & Warna Teks", Some(OptionsDialogKind::Background)),
                            ("Font", "Ukuran Font", Some(OptionsDialogKind::Font)),
                            ("Themes", "Tema Judul", Some(OptionsDialogKind::Theme)),
                            ("Sound", "Suara & Volume", Some(OptionsDialogKind::Sound)),
                            ("Program language", "Bahasa Aplikasi", Some(OptionsDialogKind::Language)),
                            ("---", "---", None),
                            ("Logout / Switch student", "Ganti / Tambah Siswa", Some(OptionsDialogKind::Students)),
                            ("About Sepuluh Jari", "Tentang Sepuluh Jari", Some(OptionsDialogKind::About)),
                        ];

                        for &(en_lbl, id_lbl, kind) in items {
                            if kind.is_none() {
                                ui.add_space(3.0);
                                let sep = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
                                ui.painter().line_segment(
                                    [Pos2::new(sep.left() + 6.0, sep.center().y), Pos2::new(sep.right() - 6.0, sep.center().y)],
                                    Stroke::new(1.0, Color32::from_rgb(0xD0, 0xD0, 0xD0)),
                                );
                                ui.add_space(3.0);
                                continue;
                            }
                            let label = if lang == LanguageCode::En { en_lbl } else { id_lbl };
                            if popup_menu_row(ui, label) {
                                if let Some(k) = kind {
                                    action = TitleBarAction::OpenDialog(k);
                                    *menu_open = false;
                                }
                            }
                        }

                        ui.add_space(3.0);
                        let sep = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
                        ui.painter().line_segment(
                            [Pos2::new(sep.left() + 6.0, sep.center().y), Pos2::new(sep.right() - 6.0, sep.center().y)],
                            Stroke::new(1.0, Color32::from_rgb(0xD0, 0xD0, 0xD0)),
                        );
                        ui.add_space(3.0);

                        if popup_menu_row(ui, if lang == LanguageCode::En { "Exit" } else { "Keluar" }) {
                            action = TitleBarAction::Exit;
                            *menu_open = false;
                        }
                    });
            });

        // Close popup if clicked outside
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

fn popup_menu_row(ui: &mut Ui, label: &str) -> bool {
    let desired = Vec2::new(ui.available_width().max(200.0), 26.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::same(2), Color32::from_rgb(0x00, 0x78, 0xD7));
    }
    ui.painter().text(
        Pos2::new(rect.left() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        if hovered { Color32::WHITE } else { Color32::from_rgb(0x1E, 0x1E, 0x1E) },
    );
    resp.clicked()
}

/// Leaping hare/rabbit icon matching RapidTyping Tab 1 (Screenshot 4)
fn draw_rabbit_icon(p: &Painter, c: Pos2, col: Color32) {
    // Body ellipse + ears + leaping hind legs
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
    // Swept-back speed ears
    p.line_segment([Pos2::new(c.x + 5.0, c.y - 9.0), Pos2::new(c.x - 6.0, c.y - 11.0)], Stroke::new(2.5, col));
    p.line_segment([Pos2::new(c.x + 2.0, c.y - 7.0), Pos2::new(c.x - 9.0, c.y - 7.0)], Stroke::new(2.2, col));
    // Speed streak behind tail
    p.line_segment([Pos2::new(c.x - 14.0, c.y - 1.0), Pos2::new(c.x - 9.0, c.y - 1.0)], Stroke::new(1.8, col));
}

/// Bar chart + trendline icon matching RapidTyping Tab 2 (Screenshot 4)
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

/// Angled pen/highlighter icon matching RapidTyping Tab 3 (Screenshot 4)
fn draw_editor_icon(p: &Painter, c: Pos2, col: Color32) {
    let body = vec![
        Pos2::new(c.x + 4.0, c.y - 12.0),
        Pos2::new(c.x + 12.0, c.y - 4.0),
        Pos2::new(c.x - 2.0, c.y + 10.0),
        Pos2::new(c.x - 10.0, c.y + 2.0),
    ];
    p.add(Shape::Path(PathShape::closed_line(body, Stroke::new(2.2, col))));
    // Nib tip
    let tip = vec![
        Pos2::new(c.x - 10.0, c.y + 2.0),
        Pos2::new(c.x - 2.0, c.y + 10.0),
        Pos2::new(c.x - 12.0, c.y + 11.0),
    ];
    p.add(Shape::convex_polygon(tip, col, Stroke::NONE));
    // Mid stripe
    p.line_segment(
        [Pos2::new(c.x - 1.0, c.y - 7.0), Pos2::new(c.x + 7.0, c.y + 1.0)],
        Stroke::new(2.0, col),
    );
}
