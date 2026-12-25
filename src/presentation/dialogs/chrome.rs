use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Order, Pos2, Rect, Sense, Shadow, Stroke,
    StrokeKind, Ui, Vec2,
};

/// Authentic RapidTyping 5.5 Dialog Chrome (`Themes\Layout\Default\1-1.xml` `<Parent ID="2">`):
/// - 35px dark charcoal header bar (`#363636`) with left title & right 35x35 `✕` close button
/// - 7px dark charcoal frame on left, right, and bottom
/// - 45px light grey bottom footer bar for OK / Cancel / Action buttons
/// - Soft backdrop dim + crisp drop shadow
pub fn show_rapid_dialog<R>(
    ctx: &egui::Context,
    id_salt: &'static str,
    title: &str,
    accent: [u8; 3],
    size: Vec2,
    app_icon: Option<&egui::TextureHandle>,
    body: impl FnOnce(&mut Ui) -> R,
    footer: impl FnOnce(&mut Ui, &mut R),
) -> (Option<R>, bool) {
    let mut closed = false;
    let mut result: Option<R> = None;

    let screen = ctx.content_rect();
    let frame_col = Color32::from_rgb(accent[0], accent[1], accent[2]);

    egui::Area::new(Id::unique(id_salt))
        .order(Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (bg_rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(
                bg_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(15, 20, 28, 128),
            );

            let w = size.x.min(screen.width() - 32.0);
            let h = size.y.min(screen.height() - 32.0);
            let dlg = Rect::from_center_size(bg_rect.center(), Vec2::new(w, h));

            // Drop shadow
            let shadow_shape = Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 2,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 120),
            }
            .as_shape(dlg, CornerRadius::ZERO);
            ui.painter().add(shadow_shape);

            // Outer 7px dark RapidTyping dialog frame
            ui.painter().rect_filled(dlg, CornerRadius::ZERO, frame_col);
            ui.painter().rect_stroke(
                dlg,
                CornerRadius::ZERO,
                Stroke::new(1.0, Color32::from_rgb(0x1E, 0x1E, 0x1E)),
                StrokeKind::Inside,
            );

            // 35px Dark Header Bar
            let header = Rect::from_min_size(dlg.min, Vec2::new(w, 35.0));
            let title_x = if let Some(tex) = app_icon {
                let ir = Rect::from_center_size(
                    Pos2::new(header.left() + 19.0, header.center().y),
                    Vec2::splat(18.0),
                );
                ui.painter().image(
                    tex.id(),
                    ir,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
                header.left() + 34.0
            } else {
                header.left() + 14.0
            };

            ui.painter().text(
                Pos2::new(title_x, header.center().y),
                Align2::LEFT_CENTER,
                title,
                FontId::proportional(13.5),
                Color32::from_rgb(0xF0, 0xF0, 0xF0),
            );

            // Top-right 35x35 Close Button (matching `DlgButtons.png`)
            let close_r = Rect::from_min_size(Pos2::new(header.right() - 36.0, header.top()), Vec2::new(36.0, 35.0));
            let close_resp = ui.interact(close_r, ui.make_persistent_id((id_salt, "dlg_close")), Sense::click());
            if close_resp.hovered() {
                ui.painter().rect_filled(close_r, CornerRadius::ZERO, Color32::from_rgb(0xD9, 0x2B, 0x2B));
            }
            let c = close_r.center();
            let xcol = if close_resp.hovered() { Color32::WHITE } else { Color32::from_rgb(0xDC, 0xDC, 0xDC) };
            ui.painter().line_segment([Pos2::new(c.x - 5.5, c.y - 5.5), Pos2::new(c.x + 5.5, c.y + 5.5)], Stroke::new(1.8, xcol));
            ui.painter().line_segment([Pos2::new(c.x + 5.5, c.y - 5.5), Pos2::new(c.x - 5.5, c.y + 5.5)], Stroke::new(1.8, xcol));
            if close_resp.clicked() {
                closed = true;
            }

            // Inner white content panel + 45px bottom footer bar
            let inner = Rect::from_min_max(
                Pos2::new(dlg.left() + 7.0, header.bottom()),
                Pos2::new(dlg.right() - 7.0, dlg.bottom() - 7.0),
            );
            let footer_h = 45.0;
            let body_r = Rect::from_min_max(inner.min, Pos2::new(inner.right(), inner.bottom() - footer_h));
            let footer_r = Rect::from_min_max(Pos2::new(inner.left(), inner.bottom() - footer_h), inner.max);

            ui.painter().rect_filled(body_r, CornerRadius::ZERO, Color32::WHITE);
            ui.painter().rect_filled(footer_r, CornerRadius::ZERO, Color32::from_rgb(0xEE, 0xF0, 0xF3));
            ui.painter().line_segment(
                [Pos2::new(footer_r.left(), footer_r.top() + 0.5), Pos2::new(footer_r.right(), footer_r.top() + 0.5)],
                Stroke::new(1.0, Color32::from_rgb(0xD2, 0xD6, 0xDC)),
            );

            let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(body_r.shrink(14.0)));
            let mut res = body(&mut body_ui);

            let mut footer_ui = ui.new_child(
                egui::UiBuilder::new().max_rect(footer_r.shrink2(Vec2::new(14.0, 7.0))),
            );
            footer(&mut footer_ui, &mut res);

            result = Some(res);
        });

    (result, closed)
}
