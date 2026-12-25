use crate::data::i18n::tr;
use crate::domain::course::Course;
use crate::domain::keyboard::ActiveKeyGuide;
use crate::domain::profile::AppSettings;
use crate::domain::typing_engine::TypingSession;
use crate::presentation::components::hands_overlay::is_left_hand;
use crate::presentation::theme::rapid_popup_frame;
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Order, Painter, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2,
};

/// Exact RapidTyping 5.5 Status / Hint Bar (`42px` white bar) + interactive vertical
/// Speakers Volume Popup right above the speaker button!
pub fn show_hint_bar(
    ui: &mut Ui,
    course: &Course,
    session: &TypingSession,
    guide: Option<&ActiveKeyGuide>,
    settings: &mut AppSettings,
    volume_popup_open: &mut bool,
) -> bool {
    let mut changed = false;
    let lang = settings.language;

    let full_rect = ui.available_rect_before_wrap();
    let bar_rect = Rect::from_min_size(full_rect.min, Vec2::new(full_rect.width(), 42.0));
    ui.allocate_rect(bar_rect, Sense::hover());

    let painter = ui.painter_at(bar_rect);
    painter.rect_filled(bar_rect, CornerRadius::ZERO, Color32::WHITE);
    painter.line_segment(
        [Pos2::new(bar_rect.left(), bar_rect.top() + 0.5), Pos2::new(bar_rect.right(), bar_rect.top() + 0.5)],
        Stroke::new(1.0, Color32::from_rgb(0xE0, 0xE0, 0xE0)),
    );
    painter.line_segment(
        [Pos2::new(bar_rect.left(), bar_rect.bottom() - 0.5), Pos2::new(bar_rect.right(), bar_rect.bottom() - 0.5)],
        Stroke::new(1.0, Color32::from_rgb(0xB4, 0xB4, 0xB4)),
    );

    let cy = bar_rect.center().y;

    // Rightmost Speaker Icon -> opens RapidTyping vertical volume popup!
    let spk_rect = Rect::from_center_size(Pos2::new(bar_rect.right() - 22.0, cy), Vec2::new(30.0, 28.0));
    let spk_resp = ui
        .interact(spk_rect, Id::unique("hint_speaker_btn"), Sense::click())
        .on_hover_text(tr(lang, "Speakers volume", "Volume suara"));
    if spk_resp.hovered() || *volume_popup_open {
        painter.rect_filled(spk_rect, CornerRadius::same(3), Color32::from_rgb(0xE6, 0xEA, 0xF0));
    }
    draw_speaker_icon(&painter, spk_rect.center(), settings.sound_enabled && settings.sound_volume > 0.01);
    if spk_resp.clicked() {
        *volume_popup_open = !*volume_popup_open;
    }

    // Authentic RapidTyping Vertical Volume Slider Popup
    if *volume_popup_open {
        let pop_pos = Pos2::new(spk_rect.right() - 56.0, bar_rect.top() - 164.0);
        let area = egui::Area::new(Id::unique("rt_volume_popup"))
            .order(Order::Foreground)
            .fixed_pos(pop_pos)
            .show(ui.ctx(), |ui| {
                rapid_popup_frame().show(ui, |ui| {
                    ui.set_min_width(48.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{}%", (settings.sound_volume * 100.0).round() as u32))
                                .size(11.5)
                                .strong(),
                        );
                        if ui
                            .add(
                                egui::Slider::new(&mut settings.sound_volume, 0.0..=1.0)
                                    .vertical()
                                    .show_value(false),
                            )
                            .changed()
                        {
                            settings.sound_enabled = settings.sound_volume > 0.01;
                            changed = true;
                        }
                        ui.add_space(4.0);
                        let mute_lbl = if settings.sound_enabled { "🔊" } else { "🔇" };
                        if ui.button(mute_lbl).clicked() {
                            settings.sound_enabled = !settings.sound_enabled;
                            changed = true;
                        }
                    });
                });
            });
        if ui.input(|i| i.pointer.any_click()) {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                if !area.response.rect.contains(pos) && !spk_rect.contains(pos) {
                    *volume_popup_open = false;
                }
            }
        }
    }

    // Base position message before starting (Screenshot 6)
    if !session.started && course.base_position_hint && !session.active_has_error {
        let msg = tr(
            lang,
            "Put your fingers in the base position:  F   J .  Start by pressing any key",
            "Letakkan jari di posisi dasar:  F   J .  Tekan tombol apa saja untuk mulai",
        );
        painter.text(
            Pos2::new(bar_rect.center().x - 10.0, cy),
            Align2::CENTER_CENTER,
            msg,
            FontId::proportional(13.5),
            Color32::from_rgb(0x18, 0x18, 0x18),
        );
        return changed;
    }

    // Dual-side Left/Right Hand Finger Hints (Screenshots 1, 2, 3, 7, 8 & Image 1!)
    if let Some(g) = guide {
        let left_margin = bar_rect.left() + 62.0;
        let right_anchor = bar_rect.right() - 295.0;

        let draw_left = |badge: &str, col: Color32, text: &str| {
            let bw = draw_key_badge(&painter, Pos2::new(left_margin, cy), badge, col);
            painter.text(
                Pos2::new(left_margin + bw + 10.0, cy),
                Align2::LEFT_CENTER,
                text,
                FontId::proportional(13.5),
                Color32::from_rgb(0x16, 0x16, 0x16),
            );
        };

        let draw_right = |badge: &str, col: Color32, text: &str| {
            let bw = measure_badge_w(&painter, badge);
            let bx = right_anchor - bw;
            draw_key_badge(&painter, Pos2::new(bx, cy), badge, col);
            painter.text(
                Pos2::new(bx - 10.0, cy),
                Align2::RIGHT_CENTER,
                text,
                FontId::proportional(13.5),
                Color32::from_rgb(0x16, 0x16, 0x16),
            );
        };

        let p_col = g.primary_zone.colors(settings.keyboard_scheme).badge;
        let p_name = g.primary_zone.display_name(lang);
        if is_left_hand(g.primary_zone) {
            draw_left(&g.primary_badge, p_col, p_name);
        } else {
            draw_right(&g.primary_badge, p_col, p_name);
        }

        if let Some(shift_zone) = g.shift_zone {
            let s_col = shift_zone.colors(settings.keyboard_scheme).badge;
            let s_name = shift_zone.display_name(lang);
            if is_left_hand(shift_zone) {
                draw_left("Shift", s_col, s_name);
            } else {
                draw_right("Shift", s_col, s_name);
            }
        }
    }

    changed
}

fn measure_badge_w(painter: &Painter, text: &str) -> f32 {
    let tw = painter
        .layout_no_wrap(text.to_string(), FontId::proportional(13.0), Color32::BLACK)
        .size()
        .x;
    (tw + 14.0).max(26.0)
}

fn draw_key_badge(painter: &Painter, left_center: Pos2, text: &str, bg: Color32) -> f32 {
    let w = measure_badge_w(painter, text);
    let r = Rect::from_min_size(Pos2::new(left_center.x, left_center.y - 12.5), Vec2::new(w, 25.0));
    painter.rect(
        r,
        CornerRadius::same(2),
        bg,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 0, 0, 62)),
        StrokeKind::Inside,
    );
    painter.text(
        r.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(13.0),
        Color32::from_rgb(0x14, 0x14, 0x14),
    );
    w
}

fn draw_speaker_icon(p: &Painter, c: Pos2, enabled: bool) {
    let col = if enabled {
        Color32::from_rgb(0x88, 0x8B, 0x90)
    } else {
        Color32::from_rgb(0xD0, 0x30, 0x30)
    };
    let cone = vec![
        Pos2::new(c.x - 9.0, c.y - 3.5),
        Pos2::new(c.x - 4.5, c.y - 3.5),
        Pos2::new(c.x + 1.0, c.y - 8.5),
        Pos2::new(c.x + 1.0, c.y + 8.5),
        Pos2::new(c.x - 4.5, c.y + 3.5),
        Pos2::new(c.x - 9.0, c.y + 3.5),
    ];
    p.add(Shape::convex_polygon(cone, col, Stroke::NONE));

    if enabled {
        for r in [4.5_f32, 8.0] {
            let mut pts = Vec::new();
            for step in -3..=3 {
                let ang = step as f32 * 0.24;
                pts.push(Pos2::new(c.x + 2.0 + ang.cos() * r, c.y + ang.sin() * r));
            }
            p.add(Shape::Path(egui::epaint::PathShape::line(pts, Stroke::new(1.6, col))));
        }
    } else {
        p.line_segment([Pos2::new(c.x + 3.0, c.y - 4.5), Pos2::new(c.x + 10.0, c.y + 4.5)], Stroke::new(1.8, col));
        p.line_segment([Pos2::new(c.x + 10.0, c.y - 4.5), Pos2::new(c.x + 3.0, c.y + 4.5)], Stroke::new(1.8, col));
    }
}
