use crate::domain::keyboard::{ActiveKeyGuide, KeyCap, KeyboardLayout};
use crate::domain::profile::{AppSettings, KeyboardColorScheme};
use crate::domain::typing_engine::TypingSession;
use crate::presentation::components::hands_overlay::{HandAnimState, paint_hands};
use crate::presentation::theme::{KEYBOARD_TRAY_BG, blend_color, draw_bevel_rect};
use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

pub fn show_keyboard(
    ui: &mut Ui,
    layout: &KeyboardLayout,
    guide: Option<&ActiveKeyGuide>,
    session: &TypingSession,
    settings: &AppSettings,
    hand_anim: &mut HandAnimState,
    dt: f32,
) {
    let full_rect = ui.available_rect_before_wrap();
    ui.allocate_rect(full_rect, Sense::hover());

    let painter = ui.painter_at(full_rect);
    painter.rect_filled(full_rect, CornerRadius::ZERO, KEYBOARD_TRAY_BG);

    // Exact RapidTyping 5.5 uniform 1:1 square key scaling (`0x14005d983..0x14005d9f7`):
    // Top/bottom padding = 8px (`0x140230318`), centered horizontally inside the keyboard tray.
    let pad_x = 16.0_f32;
    let pad_y = 8.0_f32;
    let inner = Rect::from_min_max(
        Pos2::new(full_rect.left() + pad_x, full_rect.top() + pad_y),
        Pos2::new(full_rect.right() - pad_x, full_rect.bottom() - pad_y),
    );

    const MAIN_UNITS_X: f32 = 15.085;
    const NUMPAD_GAP: f32 = 0.56;
    let total_units_x = if settings.show_numpad {
        MAIN_UNITS_X + NUMPAD_GAP + 4.0
    } else {
        MAIN_UNITS_X
    };

    let unit = (inner.width() / total_units_x)
        .min(inner.height() / 5.0)
        .max(26.0);
    let unit_w = unit;
    let unit_h = unit;

    let board_w = total_units_x * unit_w;
    let board_h = 5.0 * unit_h;
    let board_left = full_rect.center().x - board_w * 0.5;
    let board_top = full_rect.top() + ((full_rect.height() - board_h) * 0.5).max(pad_y);
    let main_rect = Rect::from_min_size(
        Pos2::new(board_left, board_top),
        Vec2::new(MAIN_UNITS_X * unit_w, board_h),
    );

    let wrong_id = session.last_wrong_key_id.map(|(id, _)| id);
    let ok_id = session.last_ok_key_id.map(|(id, _)| id);

    for key in &layout.main_keys {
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

    let numpad_rect = if settings.show_numpad {
        let nr = Rect::from_min_size(
            Pos2::new(main_rect.right() + NUMPAD_GAP * unit_w, board_top),
            Vec2::new(4.0 * unit_w, board_h),
        );
        for nk in &layout.numpad_keys {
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

    if settings.show_hands {
        // Clip cleanly at keyboard bottom edge while allowing upward reach to Back Space!
        let hand_clip = Rect::from_min_max(
            Pos2::new(full_rect.left(), full_rect.top() - 28.0),
            full_rect.max,
        );
        let hand_painter = ui.painter_at(hand_clip);
        paint_hands(
            &hand_painter,
            hand_anim,
            &layout.main_keys,
            &layout.numpad_keys,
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

    let is_target = guide.is_some_and(|g| g.primary_key_id == key.id || g.shift_key_id == Some(key.id));
    let is_wrong = wrong_id == Some(key.id);
    let is_ok_pressed = ok_id == Some(key.id);
    let pal = key.zone.colors(scheme);

    if is_wrong {
        painter.rect_filled(r, CornerRadius::same(2), Color32::from_rgb(0xE0, 0x26, 0x26));
    } else if is_target {
        let dark_top = blend_color(pal.active, Color32::WHITE, 0.08);
        let dark_bot = blend_color(pal.active, Color32::BLACK, 0.25);
        draw_bevel_rect(painter, r, dark_top, pal.active, dark_bot);
    } else {
        let top = if is_ok_pressed { blend_color(pal.top, Color32::WHITE, 0.22) } else { pal.top };
        draw_bevel_rect(painter, r, top, pal.mid, pal.bot);
    }

    let border_col = if key.base_pos && show_base_pos {
        Color32::from_rgb(0x12, 0x12, 0x12)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 74)
    };
    let border_w = if key.base_pos && show_base_pos { 1.35 } else { 0.85 };
    painter.rect_stroke(r, CornerRadius::same(1), Stroke::new(border_w, border_col), StrokeKind::Inside);

    if !is_target && !is_wrong {
        painter.line_segment(
            [Pos2::new(r.left() + 2.0, r.top() + 1.5), Pos2::new(r.right() - 2.0, r.top() + 1.5)],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 118)),
        );
    }

    let fg = if is_wrong || is_target {
        Color32::from_rgb(0xF5, 0xF5, 0xF5)
    } else {
        pal.text
    };

    if let Some(shift_lbl) = key.shift_label {
        let f_sz = (unit_h * 0.28).clamp(9.5, 13.5);
        painter.text(Pos2::new(r.left() + 5.0, r.top() + 4.0), Align2::LEFT_TOP, shift_lbl, FontId::proportional(f_sz), fg);
        painter.text(Pos2::new(r.left() + 5.0, r.bottom() - 4.0), Align2::LEFT_BOTTOM, key.label, FontId::proportional(f_sz), fg);
    } else if !key.label.is_empty() {
        let is_word = key.label.len() > 2;
        let f_sz = if is_word { (unit_h * 0.21).clamp(8.5, 11.0) } else { (unit_h * 0.30).clamp(10.5, 14.5) };
        painter.text(Pos2::new(r.left() + 5.0, r.top() + 4.5), Align2::LEFT_TOP, key.label, FontId::proportional(f_sz), fg);
    }
}
