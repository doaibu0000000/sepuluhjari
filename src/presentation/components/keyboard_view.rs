use crate::domain::keyboard::{ActiveKeyGuide, KeyCap, KeyboardLayout};
use crate::domain::profile::{AppSettings, KeyboardColorScheme};
use crate::domain::typing_engine::TypingSession;
use crate::infra::fonts::KEYBOARD_FONT_FAMILY;
use crate::presentation::components::hands_overlay::{HandAnimState, paint_hands};
use crate::presentation::theme::{KEYBOARD_TRAY_BG, draw_rapid_keycap_3d};
use egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Sense, Stroke,
    StrokeKind, Ui, Vec2,
};

const WORLD_UNITS_PER_KEY_PITCH: f32 = 42.4; // 18.0 * 2.3 + 1.0 (`0x140230248`)
const BEVEL_WIDTH_WORLD: f32 = 3.4; // `0x1402302c8` passed to KeyCapRenderer::DrawRectKey
const KEY_GAP_WORLD: f32 = 1.5; // 1.0 pitch gap + 0.5 rect inset (`0x140169562`, `0x1401695a3`)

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
    // Top/bottom padding = 8px (`0x140230318`), centered horizontally inside the `#A0A0A0` tray.
    let pad_x = 14.0_f32;
    let pad_y = 8.0_f32;
    let inner = Rect::from_min_max(
        Pos2::new(full_rect.left() + pad_x, full_rect.top() + pad_y),
        Pos2::new(full_rect.right() - pad_x, full_rect.bottom() - pad_y),
    );

    const MAIN_UNITS_X: f32 = 15.085;
    const NUMPAD_GAP: f32 = 0.45; // exact 24 / 53.5 measured from RapidTyping 5.5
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
    let world_scale = unit / WORLD_UNITS_PER_KEY_PITCH;
    let bevel_px = BEVEL_WIDTH_WORLD * world_scale;
    let gap_px = (KEY_GAP_WORLD * world_scale).max(1.2);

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

    // Pass 1: Render every 3D beveled keycap + Arial legend (MainPad)
    for key in &layout.main_keys {
        draw_keycap(
            &painter,
            key,
            main_rect,
            unit_w,
            unit_h,
            world_scale,
            bevel_px,
            gap_px,
            guide,
            wrong_id,
            ok_id,
            settings.keyboard_scheme,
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
                world_scale,
                bevel_px,
                gap_px,
                guide,
                wrong_id,
                ok_id,
                settings.keyboard_scheme,
            );
        }
        Some(nr)
    } else {
        None
    };

    // Pass 2: Draw crisp `#000000` BasePos border OUTSIDE keycaps (`0x14017479e..0x1401747ee`)
    // so adjacent BasePos keys (`A S D F`, `J K L ;`, `4 5 6 +`) form one seamless black grid.
    if settings.show_base_position {
        let base_stroke = Stroke::new((1.0 * world_scale).clamp(1.0, 1.35), Color32::BLACK);
        for key in &layout.main_keys {
            if key.base_pos {
                let r = key_outer_rect(key, main_rect, unit_w, unit_h, gap_px).expand(gap_px * 0.5);
                painter.rect_stroke(r, CornerRadius::ZERO, base_stroke, StrokeKind::Middle);
            }
        }
        if let Some(nr) = numpad_rect {
            for nk in &layout.numpad_keys {
                if nk.base_pos {
                    let r = key_outer_rect(nk, nr, unit_w, unit_h, gap_px).expand(gap_px * 0.5);
                    painter.rect_stroke(r, CornerRadius::ZERO, base_stroke, StrokeKind::Middle);
                }
            }
        }
    }

    // Pass 3: Exact 46-vertex RapidTyping 5.5 translucent-outline hands
    if settings.show_hands {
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

#[inline]
fn key_outer_rect(key: &KeyCap, block_rect: Rect, unit_w: f32, unit_h: f32, gap_px: f32) -> Rect {
    Rect::from_min_size(
        Pos2::new(
            block_rect.left() + key.x * unit_w + gap_px * 0.5,
            block_rect.top() + key.y * unit_h + gap_px * 0.5,
        ),
        Vec2::new(key.w * unit_w - gap_px, key.h * unit_h - gap_px),
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_keycap(
    painter: &Painter,
    key: &KeyCap,
    block_rect: Rect,
    unit_w: f32,
    unit_h: f32,
    world_scale: f32,
    bevel_px: f32,
    gap_px: f32,
    guide: Option<&ActiveKeyGuide>,
    wrong_id: Option<&str>,
    ok_id: Option<&str>,
    scheme: KeyboardColorScheme,
) {
    let r = key_outer_rect(key, block_rect, unit_w, unit_h, gap_px);
    let is_target = guide.is_some_and(|g| g.primary_key_id == key.id || g.shift_key_id == Some(key.id));
    let is_wrong = wrong_id == Some(key.id);
    let is_ok_pressed = ok_id == Some(key.id);
    let pal = key.zone.colors(scheme);

    // Exact 3D beveled keycap (`KeyCapRenderer::DrawRectKey` at `0x140033b90..0x140034449`)
    draw_rapid_keycap_3d(painter, r, bevel_px, pal.base, is_target, is_wrong, is_ok_pressed);

    // RapidTyping 5.5 text color: `#222222` on normal AND active target (`8C01.xml`),
    // `#FFFFFF` only during wrong-key red error flash.
    let fg = if is_wrong { Color32::WHITE } else { pal.text };

    // Text layout box inset by `3.4 * world_scale` (exact `0x140174a0b..0x140174a35`)
    let text_rect = r.shrink(bevel_px);
    let left_x = text_rect.left() + 1.6 * world_scale;
    let kb_font = FontFamily::Name(KEYBOARD_FONT_FAMILY.into());

    if let Some(shift_lbl) = key.shift_label {
        let f_sz = (unit_h * 0.355).clamp(10.5, 22.0);
        painter.text(
            Pos2::new(left_x, text_rect.top() - 1.2 * world_scale),
            Align2::LEFT_TOP,
            shift_lbl,
            FontId::new(f_sz, kb_font.clone()),
            fg,
        );
        painter.text(
            Pos2::new(left_x, text_rect.bottom() + 1.4 * world_scale),
            Align2::LEFT_BOTTOM,
            key.label,
            FontId::new(f_sz, kb_font),
            fg,
        );
    } else if !key.label.is_empty() {
        let is_word = key.label.len() > 2;
        let f_sz = if is_word {
            (unit_h * 0.225).clamp(8.5, 13.5)
        } else {
            (unit_h * 0.39).clamp(11.0, 24.0)
        };
        let top_y = if is_word {
            text_rect.top() + 0.5 * world_scale
        } else {
            text_rect.top() - 1.0 * world_scale
        };
        painter.text(
            Pos2::new(left_x, top_y),
            Align2::LEFT_TOP,
            key.label,
            FontId::new(f_sz, kb_font),
            fg,
        );
    }
}
