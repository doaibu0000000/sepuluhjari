use crate::domain::keyboard::{ActiveKeyGuide, FingerZone, KeyCap};
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, epaint::PathShape};

/// Exact RapidTyping 5.5 `Hands\Default\1-1.xml` canonical 134×150 left-hand control points,
/// interpolated via Catmull-Rom Cardinal Spline (matching GDI+ `DrawClosedCurve` smoothness!).
const HAND_WIDTH: f32 = 134.0;

const FINGER_POLYS: [&[(f32, f32)]; 5] = [
    &[(19.0, 79.0), (1.0, 43.0), (1.0, 39.0), (2.0, 36.0), (7.0, 35.0), (9.0, 37.0), (28.0, 69.0)],
    &[(33.0, 67.0), (22.0, 15.0), (24.0, 11.0), (26.0, 9.0), (31.0, 10.0), (33.0, 12.0), (44.0, 58.0)],
    &[(51.0, 58.0), (51.0, 6.0), (53.0, 2.0), (57.0, 0.0), (61.0, 2.0), (62.0, 6.0), (65.0, 58.0)],
    &[(73.0, 61.0), (80.0, 18.0), (82.0, 14.0), (86.0, 12.0), (91.0, 15.0), (93.0, 20.0), (87.0, 67.0)],
    &[(98.0, 86.0), (120.0, 69.0), (125.0, 67.0), (131.0, 68.0), (133.0, 73.0), (131.0, 80.0), (103.0, 107.0)],
];

const FINGER_PEAKS: [(f32, f32); 5] = [
    (4.0, 37.0),
    (27.0, 11.0),
    (56.0, 3.0),
    (87.0, 15.0),
    (128.0, 74.0),
];

/// Extended lower wrist points so the hands exit cleanly beneath the keyboard bottom edge
/// just like RapidTyping 5.5 Screenshots 1, 2, 3!
const PALM_POLY: &[(f32, f32)] = &[
    (101.0, 112.0),
    (97.0, 134.0),
    (94.0, 168.0),
    (20.0, 168.0),
    (17.0, 132.0),
    (13.0, 110.0),
    (14.0, 95.0),
];

#[derive(Debug, Clone, Default)]
pub struct HandAnimState {
    pub left_anchor: Option<Pos2>,
    pub right_anchor: Option<Pos2>,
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
    // Proportions calibrated so A-S-D-F & J-K-L-; align squarely and thumbs have clean Spacebar separation
    let scale_x = (unit_w * 2.66) / 84.0;
    let scale_y = (unit_h * 3.16) / 145.0;

    let rest_left_key = find_key_center_px(main_keys, "KeyF", main_rect, unit_w, unit_h)
        .unwrap_or(main_rect.center());
    let rest_right_key = find_key_center_px(main_keys, "KeyJ", main_rect, unit_w, unit_h)
        .unwrap_or(main_rect.center());

    let mut left_active: Option<usize> = None;
    let mut right_active: Option<usize> = None;

    let mut left_target = hand_origin_for_peak(rest_left_key, 3, false, scale_x, scale_y);
    let mut right_target = hand_origin_for_peak(rest_right_key, 3, true, scale_x, scale_y);

    if let Some(g) = guide {
        let primary_pos = if g.is_numpad {
            numpad_rect
                .and_then(|nr| find_key_center_px(numpad_keys, g.primary_key_id, nr, unit_w, unit_h))
        } else {
            find_key_center_px(main_keys, g.primary_key_id, main_rect, unit_w, unit_h)
        };

        if let Some(pos) = primary_pos {
            let fidx = g.primary_zone.finger_idx();
            if g.primary_zone.is_left() {
                left_active = Some(fidx);
                left_target = hand_origin_for_peak(pos, fidx, false, scale_x, scale_y);
            } else {
                right_active = Some(fidx);
                let adj = if g.primary_key_id == "Space" {
                    Pos2::new(pos.x + unit_w * 0.45, pos.y)
                } else {
                    pos
                };
                right_target = hand_origin_for_peak(adj, fidx, true, scale_x, scale_y);
            }
        }

        if let (Some(shift_id), Some(shift_zone)) = (g.shift_key_id, g.shift_zone) {
            if let Some(pos) = find_key_center_px(main_keys, shift_id, main_rect, unit_w, unit_h) {
                let fidx = shift_zone.finger_idx();
                if shift_zone.is_left() {
                    left_active = Some(fidx);
                    left_target = hand_origin_for_peak(pos, fidx, false, scale_x, scale_y);
                } else {
                    right_active = Some(fidx);
                    right_target = hand_origin_for_peak(pos, fidx, true, scale_x, scale_y);
                }
            }
        }
    }

    let t = (dt * 22.0).clamp(0.20, 1.0);
    let left_origin = match anim.left_anchor {
        Some(prev) => Pos2::new(
            prev.x + (left_target.x - prev.x) * t,
            prev.y + (left_target.y - prev.y) * t,
        ),
        None => left_target,
    };
    let right_origin = match anim.right_anchor {
        Some(prev) => Pos2::new(
            prev.x + (right_target.x - prev.x) * t,
            prev.y + (right_target.y - prev.y) * t,
        ),
        None => right_target,
    };
    anim.left_anchor = Some(left_origin);
    anim.right_anchor = Some(right_origin);

    draw_smooth_hand(painter, left_origin, scale_x, scale_y, false, left_active);
    draw_smooth_hand(painter, right_origin, scale_x, scale_y, true, right_active);
}

fn hand_origin_for_peak(
    target_key_center: Pos2,
    finger_idx: usize,
    mirrored: bool,
    sx: f32,
    sy: f32,
) -> Pos2 {
    let (px, py) = FINGER_PEAKS[finger_idx];
    let lx = if mirrored { HAND_WIDTH - px } else { px } * sx;
    let ly = py * sy;
    Pos2::new(target_key_center.x - lx, target_key_center.y - ly)
}

fn transform_pt(x: f32, y: f32, origin: Pos2, sx: f32, sy: f32, mirrored: bool) -> Pos2 {
    let lx = if mirrored { HAND_WIDTH - x } else { x };
    Pos2::new(origin.x + lx * sx, origin.y + y * sy)
}

/// Catmull-Rom Cardinal Spline evaluator replicating GDI+ `DrawClosedCurve` smoothness.
fn catmull_rom_subdivide(pts: &[Pos2], closed: bool, steps: usize) -> Vec<Pos2> {
    let n = pts.len();
    if n < 3 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(n * steps);
    let seg_count = if closed { n } else { n - 1 };
    let tension = 0.45_f32;

    for i in 0..seg_count {
        let p0 = if i == 0 {
            if closed { pts[n - 1] } else { pts[0] }
        } else {
            pts[i - 1]
        };
        let p1 = pts[i];
        let p2 = pts[(i + 1) % n];
        let p3 = if i + 2 >= n {
            if closed { pts[(i + 2) % n] } else { pts[n - 1] }
        } else {
            pts[i + 2]
        };

        for s in 0..steps {
            let t = s as f32 / steps as f32;
            let t2 = t * t;
            let t3 = t2 * t;

            let m1x = (p2.x - p0.x) * tension;
            let m1y = (p2.y - p0.y) * tension;
            let m2x = (p3.x - p1.x) * tension;
            let m2y = (p3.y - p1.y) * tension;

            let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
            let h10 = t3 - 2.0 * t2 + t;
            let h01 = -2.0 * t3 + 3.0 * t2;
            let h11 = t3 - t2;

            out.push(Pos2::new(
                h00 * p1.x + h10 * m1x + h01 * p2.x + h11 * m2x,
                h00 * p1.y + h10 * m1y + h01 * p2.y + h11 * m2y,
            ));
        }
    }
    if !closed {
        if let Some(&last) = pts.last() {
            out.push(last);
        }
    }
    out
}

fn draw_smooth_hand(
    painter: &Painter,
    origin: Pos2,
    sx: f32,
    sy: f32,
    mirrored: bool,
    active_finger: Option<usize>,
) {
    let mut raw_outline = Vec::with_capacity(48);
    for finger in &FINGER_POLYS {
        for &(x, y) in *finger {
            raw_outline.push(transform_pt(x, y, origin, sx, sy, mirrored));
        }
    }
    for &(x, y) in PALM_POLY {
        raw_outline.push(transform_pt(x, y, origin, sx, sy, mirrored));
    }

    let smooth_outline = catmull_rom_subdivide(&raw_outline, true, 5);
    let fill_col = Color32::from_rgba_unmultiplied(154, 154, 158, 96);

    // Translucent frosted palm fill
    let mut palm_pts = Vec::with_capacity(20);
    for finger in &FINGER_POLYS {
        palm_pts.push(transform_pt(finger[0].0, finger[0].1, origin, sx, sy, mirrored));
        let last = finger[finger.len() - 1];
        palm_pts.push(transform_pt(last.0, last.1, origin, sx, sy, mirrored));
    }
    for &(x, y) in PALM_POLY {
        palm_pts.push(transform_pt(x, y, origin, sx, sy, mirrored));
    }
    painter.add(Shape::convex_polygon(palm_pts, fill_col, Stroke::NONE));

    // Translucent curved finger fills
    for (idx, finger) in FINGER_POLYS.iter().enumerate() {
        let raw_f: Vec<Pos2> = finger
            .iter()
            .map(|&(x, y)| transform_pt(x, y, origin, sx, sy, mirrored))
            .collect();
        let smooth_f = catmull_rom_subdivide(&raw_f, false, 4);
        let f_fill = if active_finger == Some(idx) {
            Color32::from_rgba_unmultiplied(36, 195, 52, 76)
        } else {
            fill_col
        };
        painter.add(Shape::convex_polygon(smooth_f, f_fill, Stroke::NONE));
    }

    // Iconic RapidTyping double-contour stroke: dark shadow outer + crisp white core
    painter.add(Shape::Path(PathShape::closed_line(
        smooth_outline.clone(),
        Stroke::new(5.8, Color32::from_rgba_unmultiplied(38, 38, 42, 225)),
    )));
    painter.add(Shape::Path(PathShape::closed_line(
        smooth_outline,
        Stroke::new(3.4, Color32::from_rgba_unmultiplied(255, 255, 255, 250)),
    )));

    // Vivid emerald green smooth curve on active finger!
    if let Some(fidx) = active_finger {
        let raw_f: Vec<Pos2> = FINGER_POLYS[fidx]
            .iter()
            .map(|&(x, y)| transform_pt(x, y, origin, sx, sy, mirrored))
            .collect();
        let smooth_f = catmull_rom_subdivide(&raw_f, false, 5);
        painter.add(Shape::Path(PathShape::line(
            smooth_f.clone(),
            Stroke::new(5.8, Color32::from_rgba_unmultiplied(16, 98, 18, 225)),
        )));
        painter.add(Shape::Path(PathShape::line(
            smooth_f,
            Stroke::new(3.3, Color32::from_rgb(0x28, 0xC8, 0x28)),
        )));
    }
}

pub fn is_left_hand(zone: FingerZone) -> bool {
    zone.is_left()
}
