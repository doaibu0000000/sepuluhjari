use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, epaint::PathShape};
use crate::keyboard::{ActiveKeyGuide, FingerZone, KeyCap};

/// Exact finger & palm polyline coordinates extracted via REA from RapidTyping's
/// `Hands\Default\1-1.xml` (134 × 150 canonical left-hand coordinate space).
/// Each finger stores its ordered contour points and the exact `Peak` fingertip coordinate!
const HAND_WIDTH: f32 = 134.0;

const FINGER_POLYS: [&[(f32, f32)]; 5] = [
    // 0: Little finger (peak at (2, 36))
    &[(19.0, 79.0), (1.0, 43.0), (1.0, 39.0), (2.0, 36.0), (7.0, 35.0), (9.0, 37.0), (28.0, 69.0)],
    // 1: Ring finger (peak at (24, 11))
    &[(33.0, 67.0), (22.0, 15.0), (24.0, 11.0), (26.0, 9.0), (31.0, 10.0), (33.0, 12.0), (44.0, 58.0)],
    // 2: Middle finger (peak at (53, 2))
    &[(51.0, 58.0), (51.0, 6.0), (53.0, 2.0), (57.0, 0.0), (61.0, 2.0), (62.0, 6.0), (65.0, 58.0)],
    // 3: Index finger (peak at (91, 15))
    &[(73.0, 61.0), (80.0, 18.0), (82.0, 14.0), (86.0, 12.0), (91.0, 15.0), (93.0, 20.0), (87.0, 67.0)],
    // 4: Thumb (peak at (133, 73))
    &[(98.0, 86.0), (120.0, 69.0), (125.0, 67.0), (131.0, 68.0), (133.0, 73.0), (131.0, 80.0), (103.0, 107.0)],
];

const FINGER_PEAKS: [(f32, f32); 5] = [
    (4.0, 37.0),   // Little
    (27.0, 11.0),  // Ring
    (56.0, 3.0),   // Middle
    (87.0, 15.0),  // Index
    (129.0, 74.0), // Thumb
];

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

/// Smoothly animated state for left & right hand translation offsets.
#[derive(Debug, Clone)]
pub struct HandAnimState {
    pub left_anchor: Option<Pos2>,
    pub right_anchor: Option<Pos2>,
}

impl Default for HandAnimState {
    fn default() -> Self {
        Self {
            left_anchor: None,
            right_anchor: None,
        }
    }
}

fn find_key_center_px(
    keys: &[KeyCap],
    key_id: &str,
    board_rect: Rect,
    unit_w: f32,
    unit_h: f32,
) -> Option<Pos2> {
    keys.iter().find(|k| k.id == key_id).map(|k| {
        let (cx, cy) = k.center_units();
        Pos2::new(board_rect.left() + cx * unit_w, board_rect.top() + cy * unit_h)
    })
}

/// Renders both translucent double-outlined RapidTyping hands over the keyboard!
/// When a key is active on a hand (including Shift or Back Space!), that entire hand
/// smoothly glides so the active finger's exact `Peak` lands directly on the target key center,
/// and the active finger's outline lights up in vivid RapidTyping green (#1CA824)!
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
    // Scale hand so finger spacing spans A-S-D-F & J-K-L-; cleanly with zero thumb overlap on Spacebar
    let scale_x = (unit_w * 2.68) / 84.0;
    let scale_y = (unit_h * 3.28) / 145.0;

    // Default resting positions: Left Index peak on KeyF, Right Index peak on KeyJ
    let rest_left_key = find_key_center_px(main_keys, "KeyF", main_rect, unit_w, unit_h)
        .unwrap_or(main_rect.center());
    let rest_right_key = find_key_center_px(main_keys, "KeyJ", main_rect, unit_w, unit_h)
        .unwrap_or(main_rect.center());

    let mut left_active_finger: Option<usize> = None;
    let mut right_active_finger: Option<usize> = None;

    let mut left_target_origin = hand_origin_for_peak(rest_left_key, 3, false, scale_x, scale_y);
    let mut right_target_origin = hand_origin_for_peak(rest_right_key, 3, true, scale_x, scale_y);

    if let Some(g) = guide {
        let primary_pos = if g.is_numpad {
            numpad_rect.and_then(|nr| find_key_center_px(numpad_keys, g.primary_key_id, nr, unit_w, unit_h))
        } else {
            find_key_center_px(main_keys, g.primary_key_id, main_rect, unit_w, unit_h)
        };

        if let Some(pos) = primary_pos {
            let fidx = g.primary_zone.finger_idx();
            if g.primary_zone.is_left() {
                left_active_finger = Some(fidx);
                left_target_origin = hand_origin_for_peak(pos, fidx, false, scale_x, scale_y);
            } else {
                right_active_finger = Some(fidx);
                // Spacebar thumb sits slightly right of center for right thumb
                let adjusted = if g.primary_key_id == "Space" {
                    Pos2::new(pos.x + unit_w * 0.45, pos.y)
                } else {
                    pos
                };
                right_target_origin = hand_origin_for_peak(adjusted, fidx, true, scale_x, scale_y);
            }
        }

        if let (Some(shift_id), Some(shift_zone)) = (g.shift_key_id, g.shift_zone) {
            if let Some(pos) = find_key_center_px(main_keys, shift_id, main_rect, unit_w, unit_h) {
                let fidx = shift_zone.finger_idx();
                if shift_zone.is_left() {
                    left_active_finger = Some(fidx);
                    left_target_origin = hand_origin_for_peak(pos, fidx, false, scale_x, scale_y);
                } else {
                    right_active_finger = Some(fidx);
                    right_target_origin = hand_origin_for_peak(pos, fidx, true, scale_x, scale_y);
                }
            }
        }
    }

    // Smooth exponential glide animation
    let t = (dt * 20.0).clamp(0.18, 1.0);
    let left_origin = match anim.left_anchor {
        Some(prev) => Pos2::new(
            prev.x + (left_target_origin.x - prev.x) * t,
            prev.y + (left_target_origin.y - prev.y) * t,
        ),
        None => left_target_origin,
    };
    let right_origin = match anim.right_anchor {
        Some(prev) => Pos2::new(
            prev.x + (right_target_origin.x - prev.x) * t,
            prev.y + (right_target_origin.y - prev.y) * t,
        ),
        None => right_target_origin,
    };
    anim.left_anchor = Some(left_origin);
    anim.right_anchor = Some(right_origin);

    draw_single_hand(painter, left_origin, scale_x, scale_y, false, left_active_finger);
    draw_single_hand(painter, right_origin, scale_x, scale_y, true, right_active_finger);
}

fn hand_origin_for_peak(
    target_key_center: Pos2,
    finger_idx: usize,
    mirrored: bool,
    scale_x: f32,
    scale_y: f32,
) -> Pos2 {
    let (px, py) = FINGER_PEAKS[finger_idx];
    let local_x = if mirrored { HAND_WIDTH - px } else { px } * scale_x;
    let local_y = py * scale_y;
    Pos2::new(target_key_center.x - local_x, target_key_center.y - local_y)
}

fn transform_pt(x: f32, y: f32, origin: Pos2, sx: f32, sy: f32, mirrored: bool) -> Pos2 {
    let lx = if mirrored { HAND_WIDTH - x } else { x };
    Pos2::new(origin.x + lx * sx, origin.y + y * sy)
}

fn draw_single_hand(
    painter: &Painter,
    origin: Pos2,
    sx: f32,
    sy: f32,
    mirrored: bool,
    active_finger: Option<usize>,
) {
    // Build unified closed hand outline polygon (all 5 fingers + palm in continuous loop)
    let mut full_outline: Vec<Pos2> = Vec::with_capacity(50);
    for finger in &FINGER_POLYS {
        for &(x, y) in *finger {
            full_outline.push(transform_pt(x, y, origin, sx, sy, mirrored));
        }
    }
    for &(x, y) in PALM_POLY {
        full_outline.push(transform_pt(x, y, origin, sx, sy, mirrored));
    }

    // 1. Translucent grey hand fill (matching RapidTyping's frosted glass hand look)
    // Draw convex palm interior + each finger separately so concave finger gaps stay crisp!
    let fill_color = Color32::from_rgba_unmultiplied(150, 150, 152, 92);

    // Palm polygon connecting finger bases to wrist
    let mut palm_fill: Vec<Pos2> = Vec::with_capacity(22);
    for finger in &FINGER_POLYS {
        let first = finger[0];
        let last = finger[finger.len() - 1];
        palm_fill.push(transform_pt(first.0, first.1, origin, sx, sy, mirrored));
        palm_fill.push(transform_pt(last.0, last.1, origin, sx, sy, mirrored));
    }
    for &(x, y) in PALM_POLY {
        palm_fill.push(transform_pt(x, y, origin, sx, sy, mirrored));
    }
    painter.add(Shape::convex_polygon(palm_fill, fill_color, Stroke::NONE));

    // Each individual finger translucent fill
    for (idx, finger) in FINGER_POLYS.iter().enumerate() {
        let pts: Vec<Pos2> = finger
            .iter()
            .map(|&(x, y)| transform_pt(x, y, origin, sx, sy, mirrored))
            .collect();
        let f_fill = if active_finger == Some(idx) {
            Color32::from_rgba_unmultiplied(40, 195, 60, 72)
        } else {
            fill_color
        };
        painter.add(Shape::convex_polygon(pts, f_fill, Stroke::NONE));
    }

    // 2. Signature RapidTyping double-contour stroke:
    //    Dark outer shadow stroke (width 6.0) + Crisp bright white inner stroke (width 3.6)
    painter.add(Shape::Path(PathShape::closed_line(
        full_outline.clone(),
        Stroke::new(6.2, Color32::from_rgba_unmultiplied(42, 42, 46, 220)),
    )));
    painter.add(Shape::Path(PathShape::closed_line(
        full_outline,
        Stroke::new(3.6, Color32::from_rgba_unmultiplied(255, 255, 255, 248)),
    )));

    // 3. Highlight active finger segment in crisp RapidTyping emerald green (#20B020)
    if let Some(fidx) = active_finger {
        let pts: Vec<Pos2> = FINGER_POLYS[fidx]
            .iter()
            .map(|&(x, y)| transform_pt(x, y, origin, sx, sy, mirrored))
            .collect();
        painter.add(Shape::Path(PathShape::line(
            pts.clone(),
            Stroke::new(6.0, Color32::from_rgba_unmultiplied(15, 95, 18, 220)),
        )));
        painter.add(Shape::Path(PathShape::line(
            pts,
            Stroke::new(3.4, Color32::from_rgb(0x28, 0xC8, 0x28)),
        )));
    }
}

/// Helper to check whether a finger zone corresponds to left or right hand for UI labels.
pub fn is_left_hand(zone: FingerZone) -> bool {
    zone.is_left()
}
