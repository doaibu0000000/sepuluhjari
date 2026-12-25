use crate::domain::keyboard::{ActiveKeyGuide, FingerZone, KeyCap};
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, epaint::PathShape};

/// Exact RapidTyping 5.5 `Hands\Default\1-1.xml` coordinates and rendering math
/// verified directly via binary inspection of `RapidTyping.exe`:
/// - XML loader (`0x1401134b8..0x1401136b0`):
///   - Default `Background` = `#FFFFFF`, `Shadow` = `#666666`, `Width` = `7.0`
///   - Active finger highlight = `#26B200`
///   - Every `<Pnt X Y>` is multiplied by `1.2` (`0x140230160`)
/// - Keyboard layout (`0x1400efa3c`, `0x140169556..0x1401695e3`):
///   - Standard key `CX=18, CY=18` × `2.3` (`0x140230248`) = `41.4` + `1.0` gap = `42.4` world units per key pitch
///   - Key finger anchor = `(left + 0.50 * w, top + 0.45 * h)`
/// - Hand renderer (`0x140034880..0x140034cdd`, `0x140173810`, `0x140173c00`):
///   - Uniform scale `world_scale = unit / 42.4` (identical X and Y scale!)
///   - Pure straight polyline (`GdipDrawLines`) over all 46 XML vertices closed to vertex 0 (47 points), ZERO fill!
///   - Pass 1: Shadow `#666666`, width `7.0 * world_scale`
///   - Pass 2: White `#FFFFFF`, width `7.0 * 0.5 * world_scale`
///   - Pass 3 (active finger ONLY, exact 7 vertices): Green `#26B200`, width `7.0 * 0.5 * world_scale`
const WORLD_UNITS_PER_KEY_PITCH: f32 = 18.0 * 2.3 + 1.0; // 42.4
const XML_TO_WORLD_SCALE: f32 = 1.2; // 0x140230160
const HAND_LINE_WIDTH_WORLD: f32 = 7.0; // <Root Ver="1" Width="7">
const INNER_LINE_RATIO: f32 = 0.5; // 0x140230134
const RIGHT_HAND_MIRROR_X: f32 = 134.0; // 0x14023038c (in XML space -> cancels identically with mirrored peak)

const SHADOW_COLOR: Color32 = Color32::from_rgb(0x66, 0x66, 0x66);
const OUTLINE_COLOR: Color32 = Color32::WHITE;
const ACTIVE_FINGER_COLOR: Color32 = Color32::from_rgb(0x26, 0xB2, 0x00);

/// Exact 5 fingers × 7 vertices from `Hands\Default\1-1.xml` (order: Pinky, Ring, Middle, Index, Thumb).
const FINGER_POLYS: [&[(f32, f32)]; 5] = [
    // Finger 0: Pinky (5L / 5R)
    &[(19.0, 79.0), (1.0, 43.0), (1.0, 39.0), (2.0, 36.0), (7.0, 35.0), (9.0, 37.0), (28.0, 69.0)],
    // Finger 1: Ring (4L / 4R)
    &[(33.0, 67.0), (22.0, 15.0), (24.0, 11.0), (26.0, 9.0), (31.0, 10.0), (33.0, 12.0), (44.0, 58.0)],
    // Finger 2: Middle (3L / 3R)
    &[(51.0, 58.0), (51.0, 6.0), (53.0, 2.0), (57.0, 0.0), (61.0, 2.0), (62.0, 6.0), (65.0, 58.0)],
    // Finger 3: Index (2L / 2R)
    &[(73.0, 61.0), (80.0, 18.0), (82.0, 14.0), (86.0, 12.0), (91.0, 15.0), (93.0, 20.0), (87.0, 67.0)],
    // Finger 4: Thumb (1L / 1R)
    &[(98.0, 86.0), (120.0, 69.0), (125.0, 67.0), (131.0, 68.0), (133.0, 73.0), (131.0, 80.0), (103.0, 107.0)],
];

/// Exact 5 `<Pnt Peak="1"/>` endpoints from `Hands\Default\1-1.xml` (read into `HandModel::peaks[0..5]`).
const FINGER_PEAKS: [(f32, f32); 5] = [
    (2.0, 36.0),   // Pinky
    (24.0, 11.0),  // Ring
    (53.0, 2.0),   // Middle
    (91.0, 15.0),  // Index
    (133.0, 73.0), // Thumb
];

/// Exact 11 palm/wrist vertices from `Hands\Default\1-1.xml` (unmodified!).
const PALM_POLY: &[(f32, f32)] = &[
    (101.0, 112.0),
    (97.0, 127.0),
    (89.0, 137.0),
    (77.0, 145.0),
    (62.0, 149.0),
    (47.0, 149.0),
    (34.0, 144.0),
    (22.0, 134.0),
    (15.0, 120.0),
    (13.0, 110.0),
    (14.0, 95.0),
];

#[derive(Debug, Clone, Default)]
pub struct HandAnimState {
    pub left_anchor: Option<Pos2>,
    pub right_anchor: Option<Pos2>,
}

fn find_key_anchor_px(
    keys: &[KeyCap],
    key_id: &str,
    board_rect: Rect,
    unit_w: f32,
    unit_h: f32,
) -> Option<Pos2> {
    keys.iter().find(|k| k.id == key_id).map(|k| {
        let (ax, ay) = k.anchor_units();
        Pos2::new(board_rect.left() + ax * unit_w, board_rect.top() + ay * unit_h)
    })
}

#[allow(clippy::too_many_arguments)]
pub fn paint_hands(
    painter: &Painter,
    anim: &mut HandAnimState,
    main_keys: &[KeyCap],
    numpad_keys: &[KeyCap],
    main_rect: Rect,
    numpad_rect: Option<Rect>,
    unit_w: f32,
    unit_h: f32,
    guide: Option<&ActiveKeyGuide>,
    dt: f32,
) {
    // Exact RapidTyping uniform scale (`0x140034b2c` GdipScaleMatrix(scale, scale))
    let unit = unit_w.min(unit_h);
    let world_scale = unit / WORLD_UNITS_PER_KEY_PITCH;
    let px_per_xml = world_scale * XML_TO_WORLD_SCALE;

    // Rest base positions: Left Index (3) on KeyF, Right Index (3) on KeyJ
    let rest_left_key = find_key_anchor_px(main_keys, "KeyF", main_rect, unit_w, unit_h)
        .unwrap_or(main_rect.center());
    let rest_right_key = find_key_anchor_px(main_keys, "KeyJ", main_rect, unit_w, unit_h)
        .unwrap_or(main_rect.center());

    let mut left_active: Option<usize> = None;
    let mut right_active: Option<usize> = None;

    let mut left_target = hand_origin_for_peak(rest_left_key, 3, false, px_per_xml);
    let mut right_target = hand_origin_for_peak(rest_right_key, 3, true, px_per_xml);

    if let Some(g) = guide {
        let primary_pos = if g.is_numpad {
            numpad_rect
                .and_then(|nr| find_key_anchor_px(numpad_keys, g.primary_key_id, nr, unit_w, unit_h))
        } else {
            find_key_anchor_px(main_keys, g.primary_key_id, main_rect, unit_w, unit_h)
        };

        if let Some(pos) = primary_pos {
            let fidx = g.primary_zone.finger_idx();
            if g.primary_zone.is_left() {
                left_active = Some(fidx);
                left_target = hand_origin_for_peak(pos, fidx, false, px_per_xml);
            } else {
                right_active = Some(fidx);
                right_target = hand_origin_for_peak(pos, fidx, true, px_per_xml);
            }
        }

        if let (Some(shift_id), Some(shift_zone)) = (g.shift_key_id, g.shift_zone) {
            if let Some(pos) = find_key_anchor_px(main_keys, shift_id, main_rect, unit_w, unit_h) {
                let fidx = shift_zone.finger_idx();
                if shift_zone.is_left() {
                    left_active = Some(fidx);
                    left_target = hand_origin_for_peak(pos, fidx, false, px_per_xml);
                } else {
                    right_active = Some(fidx);
                    right_target = hand_origin_for_peak(pos, fidx, true, px_per_xml);
                }
            }
        }
    }

    let t = (dt * 24.0).clamp(0.25, 1.0);
    let lerp_snap = |prev: Option<Pos2>, target: Pos2| -> Pos2 {
        match prev {
            Some(p) if (target - p).length_sq() > 0.25 => {
                Pos2::new(p.x + (target.x - p.x) * t, p.y + (target.y - p.y) * t)
            }
            _ => target,
        }
    };

    let left_origin = lerp_snap(anim.left_anchor, left_target);
    let right_origin = lerp_snap(anim.right_anchor, right_target);
    anim.left_anchor = Some(left_origin);
    anim.right_anchor = Some(right_origin);

    draw_hand_exact(painter, left_origin, world_scale, px_per_xml, false, left_active);
    draw_hand_exact(painter, right_origin, world_scale, px_per_xml, true, right_active);
}

fn hand_origin_for_peak(
    target_key_anchor: Pos2,
    finger_idx: usize,
    mirrored: bool,
    px_per_xml: f32,
) -> Pos2 {
    let (px, py) = FINGER_PEAKS[finger_idx];
    let lx = if mirrored { RIGHT_HAND_MIRROR_X - px } else { px } * px_per_xml;
    let ly = py * px_per_xml;
    Pos2::new(target_key_anchor.x - lx, target_key_anchor.y - ly)
}

fn transform_pt(x: f32, y: f32, origin: Pos2, px_per_xml: f32, mirrored: bool) -> Pos2 {
    let lx = if mirrored { RIGHT_HAND_MIRROR_X - x } else { x };
    Pos2::new(origin.x + lx * px_per_xml, origin.y + y * px_per_xml)
}

fn draw_hand_exact(
    painter: &Painter,
    origin: Pos2,
    world_scale: f32,
    px_per_xml: f32,
    mirrored: bool,
    active_finger: Option<usize>,
) {
    let mut outline = Vec::with_capacity(46);
    for finger in &FINGER_POLYS {
        for &(x, y) in *finger {
            outline.push(transform_pt(x, y, origin, px_per_xml, mirrored));
        }
    }
    for &(x, y) in PALM_POLY {
        outline.push(transform_pt(x, y, origin, px_per_xml, mirrored));
    }

    let shadow_w = HAND_LINE_WIDTH_WORLD * world_scale;
    let inner_w = HAND_LINE_WIDTH_WORLD * INNER_LINE_RATIO * world_scale;

    // Pass 1: Outer shadow polyline (`#666666`, width = 7.0 * world_scale) — exact `0x140034bf6`
    painter.add(Shape::Path(PathShape::closed_line(
        outline.clone(),
        Stroke::new(shadow_w, SHADOW_COLOR),
    )));

    // Pass 2: Inner white core polyline (`#FFFFFF`, width = 3.5 * world_scale) — exact `0x140034c17`
    painter.add(Shape::Path(PathShape::closed_line(
        outline,
        Stroke::new(inner_w, OUTLINE_COLOR),
    )));

    // Pass 3: Active finger highlight ONLY (`#26B200`, width = 3.5 * world_scale over exact 7 vertices) — exact `0x140034ca6`
    if let Some(fidx) = active_finger {
        let finger_pts: Vec<Pos2> = FINGER_POLYS[fidx]
            .iter()
            .map(|&(x, y)| transform_pt(x, y, origin, px_per_xml, mirrored))
            .collect();
        painter.add(Shape::Path(PathShape::line(
            finger_pts,
            Stroke::new(inner_w, ACTIVE_FINGER_COLOR),
        )));
    }
}

#[allow(dead_code)]
pub fn is_left_hand(zone: FingerZone) -> bool {
    zone.is_left()
}
