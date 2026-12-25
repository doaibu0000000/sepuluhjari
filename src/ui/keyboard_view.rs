use crate::hands::{HandAnimState, paint_hands};
use crate::keyboard::{ActiveKeyGuide, KeyCap};
use crate::model::{AppSettings, KeyboardColorScheme};
use crate::typing_engine::TypingSession;
use egui::{
    Align2, Color32, CornerRadius, FontId, Mesh, Painter, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, epaint::Vertex,
};

#[allow(clippy::too_many_arguments)]
pub fn show_keyboard(
    ui: &mut Ui,
    main_keys: &[KeyCap],
    numpad_keys: &[KeyCap],
    guide: Option<&ActiveKeyGuide>,
    session: &TypingSession,
    settings: &AppSettings,
    hand_anim: &mut HandAnimState,
    dt: f32,
) {
    let full_rect = ui.available_rect_before_wrap();
    ui.allocate_rect(full_rect, Sense::hover());

    let painter = ui.painter_at(full_rect);
    // Exact neutral RapidTyping keyboard tray background (#969696)
    painter.rect_filled(full_rect, CornerRadius::ZERO, Color32::from_rgb(0x96, 0x96, 0x96));

    let pad_x = (full_rect.width() * 0.055).clamp(14.0, 58.0);
    let pad_y = 10.0;
    let inner = Rect::from_min_max(
        Pos2::new(full_rect.left() + pad_x, full_rect.top() + pad_y),
        Pos2::new(full_rect.right() - pad_x, full_rect.bottom() - pad_y),
    );

    let total_units_x = if settings.show_numpad { 15.0 + 0.52 + 4.0 } else { 15.0 };
    let unit_w = inner.width() / total_units_x;
    let unit_h = (inner.height() / 5.0).min(unit_w * 0.96).max(30.0);

    let board_h = unit_h * 5.0;
    let board_top = inner.top() + ((inner.height() - board_h) * 0.5).max(0.0);
    let main_rect = Rect::from_min_size(
        Pos2::new(inner.left(), board_top),
        Vec2::new(15.0 * unit_w, board_h),
    );

    let wrong_id = session.last_wrong_key_id.map(|(id, _)| id);
    let ok_id = session.last_ok_key_id.map(|(id, _)| id);

    // Draw Main Block Keycaps
    for key in main_keys {
        draw_keycap(
            &painter,
            key,
            main_rect,
            unit_w,
            unit_h,
            guide,
            wrong_id,
            ok_id,
            settings.keyboard_scheme,
            settings.show_base_position,
        );
    }

    // Draw Numpad Block Keycaps
    let numpad_rect = if settings.show_numpad {
        let nr = Rect::from_min_size(
            Pos2::new(main_rect.right() + 0.52 * unit_w, board_top),
            Vec2::new(4.0 * unit_w, board_h),
        );
        for nk in numpad_keys {
            draw_keycap(
                &painter,
                nk,
                nr,
                unit_w,
                unit_h,
                guide,
                wrong_id,
                ok_id,
                settings.keyboard_scheme,
                settings.show_base_position,
            );
        }
        Some(nr)
    } else {
        None
    };

    // Draw RapidTyping Translucent Double-Outlined Animated Hands over the keyboard!
    if settings.show_hands {
        // Use a slightly expanded clip rect vertically so wrists extend naturally to bottom edge
        // AND right hand moving up to Back Space doesn't clip off top of keyboard dock!
        let hand_clip = Rect::from_min_max(
            Pos2::new(full_rect.left(), full_rect.top() - 26.0),
            full_rect.max,
        );
        let hand_painter = ui.painter_at(hand_clip);
        paint_hands(
            &hand_painter,
            hand_anim,
            main_keys,
            numpad_keys,
            main_rect,
            numpad_rect,
            unit_w,
            unit_h,
            guide,
            dt,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_keycap(
    painter: &Painter,
    key: &KeyCap,
    block_rect: Rect,
    unit_w: f32,
    unit_h: f32,
    guide: Option<&ActiveKeyGuide>,
    wrong_id: Option<&str>,
    ok_id: Option<&str>,
    scheme: KeyboardColorScheme,
    show_base_pos: bool,
) {
    let gap = 1.6;
    let r = Rect::from_min_size(
        Pos2::new(block_rect.left() + key.x * unit_w + gap * 0.5, block_rect.top() + key.y * unit_h + gap * 0.5),
        Vec2::new(key.w * unit_w - gap, key.h * unit_h - gap),
    );

    let is_target = guide.is_some_and(|g| {
        g.primary_key_id == key.id || g.shift_key_id == Some(key.id)
    });
    let is_wrong = wrong_id == Some(key.id);
    let is_ok_pressed = ok_id == Some(key.id);

    let pal = key.zone.colors(scheme);

    if is_wrong {
        painter.rect_filled(r, CornerRadius::same(2), Color32::from_rgb(0xE0, 0x26, 0x26));
    } else if is_target {
        // Exact RapidTyping dark chocolate / deep navy active key highlight!
        let dark_top = blend_color(pal.active, Color32::WHITE, 0.08);
        let dark_bot = blend_color(pal.active, Color32::BLACK, 0.25);
        draw_bevel_rect(painter, r, dark_top, pal.active, dark_bot);
    } else {
        let top = if is_ok_pressed { blend_color(pal.top, Color32::WHITE, 0.22) } else { pal.top };
        draw_bevel_rect(painter, r, top, pal.mid, pal.bot);
    }

    // Subtle keycap 3D bevel edge
    let border_col = if key.base_pos && show_base_pos {
        Color32::from_rgb(0x14, 0x14, 0x14)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 72)
    };
    let border_w = if key.base_pos && show_base_pos { 1.35 } else { 0.85 };
    painter.rect_stroke(r, CornerRadius::same(1), Stroke::new(border_w, border_col), StrokeKind::Inside);

    // Inner bright top specular highlight line (gives authentic RapidTyping glossy look!)
    if !is_target && !is_wrong {
        painter.line_segment(
            [Pos2::new(r.left() + 2.0, r.top() + 1.5), Pos2::new(r.right() - 2.0, r.top() + 1.5)],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 115)),
        );
    }

    // Key Legends (Arial-style top-left aligned, matching RapidTyping 5.5 Screenshots 1, 2, 3, 7!)
    let fg = if is_wrong || is_target {
        Color32::from_rgb(0xF5, 0xF5, 0xF5)
    } else {
        pal.text
    };

    if let Some(shift_lbl) = key.shift_label {
        let f_sz = (unit_h * 0.28).clamp(9.5, 13.5);
        painter.text(
            Pos2::new(r.left() + 5.0, r.top() + 4.0),
            Align2::LEFT_TOP,
            shift_lbl,
            FontId::proportional(f_sz),
            fg,
        );
        painter.text(
            Pos2::new(r.left() + 5.0, r.bottom() - 4.0),
            Align2::LEFT_BOTTOM,
            key.label,
            FontId::proportional(f_sz),
            fg,
        );
    } else if !key.label.is_empty() {
        let is_word = key.label.len() > 2;
        let f_sz = if is_word {
            (unit_h * 0.21).clamp(8.5, 11.0)
        } else {
            (unit_h * 0.30).clamp(10.5, 14.5)
        };
        painter.text(
            Pos2::new(r.left() + 5.0, r.top() + 4.5),
            Align2::LEFT_TOP,
            key.label,
            FontId::proportional(f_sz),
            fg,
        );
    }
}

fn draw_bevel_rect(painter: &Painter, r: Rect, top: Color32, mid: Color32, bot: Color32) {
    let mid_y = r.top() + r.height() * 0.55;
    let mut mesh = Mesh::default();
    let v0 = mesh.vertices.len() as u32;
    mesh.vertices.push(Vertex { pos: Pos2::new(r.left(), r.top()), uv: egui::epaint::WHITE_UV, color: top });
    mesh.vertices.push(Vertex { pos: Pos2::new(r.right(), r.top()), uv: egui::epaint::WHITE_UV, color: top });
    mesh.vertices.push(Vertex { pos: Pos2::new(r.right(), mid_y), uv: egui::epaint::WHITE_UV, color: mid });
    mesh.vertices.push(Vertex { pos: Pos2::new(r.left(), mid_y), uv: egui::epaint::WHITE_UV, color: mid });
    mesh.vertices.push(Vertex { pos: Pos2::new(r.right(), r.bottom()), uv: egui::epaint::WHITE_UV, color: bot });
    mesh.vertices.push(Vertex { pos: Pos2::new(r.left(), r.bottom()), uv: egui::epaint::WHITE_UV, color: bot });
    mesh.add_triangle(v0, v0 + 1, v0 + 2);
    mesh.add_triangle(v0, v0 + 2, v0 + 3);
    mesh.add_triangle(v0 + 3, v0 + 2, v0 + 4);
    mesh.add_triangle(v0 + 3, v0 + 4, v0 + 5);
    painter.add(Shape::mesh(mesh));
}

fn blend_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let mix = |c1: u8, c2: u8| -> u8 {
        ((c1 as f32) * (1.0 - t) + (c2 as f32) * t).clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}
