use crate::hands::is_left_hand;
use crate::keyboard::ActiveKeyGuide;
use crate::model::{AppSettings, Course, LanguageCode};
use crate::typing_engine::TypingSession;
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Painter, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2,
};

pub enum HintBarAction {
    None,
    ToggleSound,
}

pub fn show_hint_bar(
    ui: &mut Ui,
    course: &Course,
    session: &TypingSession,
    guide: Option<&ActiveKeyGuide>,
    settings: &AppSettings,
) -> HintBarAction {
    let mut action = HintBarAction::None;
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

    // Rightmost Speaker Icon (exact RapidTyping style!)
    let spk_rect = Rect::from_center_size(Pos2::new(bar_rect.right() - 22.0, cy), Vec2::new(30.0, 28.0));
    let spk_resp = ui.interact(spk_rect, Id::unique("hint_speaker_btn"), Sense::click()).on_hover_text(
        if settings.sound_enabled {
            if lang == LanguageCode::En { "Speakers volume (Click to mute)" } else { "Suara aktif (Klik untuk matikan)" }
        } else if lang == LanguageCode::En {
            "Muted (Click to unmute)"
        } else {
            "Suara mati (Klik untuk aktifkan)"
        },
    );
    if spk_resp.hovered() {
        painter.rect_filled(spk_rect, CornerRadius::same(4), Color32::from_rgb(0xF0, 0xF2, 0xF5));
    }
    draw_speaker_icon(&painter, spk_rect.center(), settings.sound_enabled);
    if spk_resp.clicked() {
        action = HintBarAction::ToggleSound;
    }

    // State 1: Before starting (Screenshot 6: "Put your fingers in the base position:  F  J .  Start by pressing any key")
    if !session.started && course.base_position_hint && !session.active_has_error {
        let msg = if lang == LanguageCode::En {
            "Put your fingers in the base position:  F   J .  Start by pressing any key"
        } else {
            "Letakkan jari di posisi dasar:  F   J .  Tekan tombol apa saja untuk mulai"
        };
        painter.text(
            Pos2::new(bar_rect.center().x - 10.0, cy),
            Align2::CENTER_CENTER,
            msg,
            FontId::proportional(13.5),
            Color32::from_rgb(0x18, 0x18, 0x18),
        );
        return action;
    }

    // State 2: Active typing hints — EXACT RapidTyping Left/Right Hand Split (Screenshots 1, 2, 3, 7, 8!)
    if let Some(g) = guide {
        let left_margin = bar_rect.left() + 62.0;
        let right_anchor = bar_rect.right() - 295.0; // Aligns neatly over right side of main keyboard (Screenshots 2, 3, 7, 8!)

        let draw_left_hint = |badge: &str, col: Color32, text: &str| {
            let bw = draw_key_badge(&painter, Pos2::new(left_margin, cy), badge, col);
            painter.text(
                Pos2::new(left_margin + bw + 10.0, cy),
                Align2::LEFT_CENTER,
                text,
                FontId::proportional(13.5),
                Color32::from_rgb(0x16, 0x16, 0x16),
            );
        };

        let draw_right_hint = |badge: &str, col: Color32, text: &str| {
            let badge_w = measure_badge_w(&painter, badge);
            let badge_x = right_anchor - badge_w;
            draw_key_badge(&painter, Pos2::new(badge_x, cy), badge, col);
            painter.text(
                Pos2::new(badge_x - 10.0, cy),
                Align2::RIGHT_CENTER,
                text,
                FontId::proportional(13.5),
                Color32::from_rgb(0x16, 0x16, 0x16),
            );
        };

        let p_col = g.primary_zone.colors(settings.keyboard_scheme).badge;
        let p_name = g.primary_zone.display_name(lang);

        if is_left_hand(g.primary_zone) {
            draw_left_hint(&g.primary_badge, p_col, p_name);
        } else {
            draw_right_hint(&g.primary_badge, p_col, p_name);
        }

        // Simultaneous opposite-hand Shift hint (Exact Screenshot 8!)
        if let Some(shift_zone) = g.shift_zone {
            let s_col = shift_zone.colors(settings.keyboard_scheme).badge;
            let s_name = shift_zone.display_name(lang);
            if is_left_hand(shift_zone) {
                draw_left_hint("Shift", s_col, s_name);
            } else {
                draw_right_hint("Shift", s_col, s_name);
            }
        }
    }

    action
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
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 0, 0, 60)),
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
