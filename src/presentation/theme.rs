use egui::{Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shadow, Shape, Stroke, epaint::Vertex};

pub const MENU_BG: Color32 = Color32::from_rgb(0xF0, 0xF0, 0xF0);
pub const MENU_BORDER: Color32 = Color32::from_rgb(0xA0, 0xA0, 0xA0);
pub const MENU_HOVER_BLUE: Color32 = Color32::from_rgb(0x00, 0x78, 0xD4);
pub const MENU_SEPARATOR: Color32 = Color32::from_rgb(0xA0, 0xA0, 0xA0);
pub const TOOLBAR_BG: Color32 = Color32::from_rgb(0xF0, 0xF0, 0xF0);
pub const TOOLBAR_BORDER: Color32 = Color32::from_rgb(0xA0, 0xA0, 0xA0);
pub const KEYBOARD_TRAY_BG: Color32 = Color32::from_rgb(0xA0, 0xA0, 0xA0);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
pub const RAPID_GREEN: Color32 = Color32::from_rgb(0x26, 0xB2, 0x00);
pub const RAPID_RED: Color32 = Color32::from_rgb(0xFF, 0x23, 0x23);

/// Authentic RapidTyping 5.5 Win32 owner-drawn popup menu frame (`OnMeasureItem` / `OnDrawItem`
/// at `0x14013b200..0x14013bbb0`):
/// - `#F0F0F0` background, 1px `#A0A0A0` border, 2px inner padding (`inner_margin = 3` including 1px stroke)
/// - Exact outer height = `3 + sum(row_heights) + 3` (`192px` Course, `122px` Lesson Sections, `285px` Lesson Submenu)
pub fn rapid_popup_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(MENU_BG)
        .stroke(Stroke::new(1.0, MENU_BORDER))
        .shadow(Shadow {
            offset: [3, 3],
            blur: 6,
            spread: 0,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 76),
        })
        .inner_margin(egui::Margin::symmetric(2, 2))
}

/// Exact RapidTyping 5.5 6-vertex filled checkmark polygon (`0x140140360..0x140140465`).
/// Coordinates in `[0..36]` space scaled by `size / 36.0` (where `size = rcDraw.height - 4.0`).
pub fn draw_rapid_checkmark(painter: &Painter, top_left: Pos2, size: f32, color: Color32) {
    let s = size / 36.0;
    let pt = |x: f32, y: f32| Pos2::new(top_left.x + x * s, top_left.y + y * s);
    let p0 = pt(0.0, 14.0);
    let p1 = pt(9.0, 25.0);
    let p2 = pt(25.0, 4.0);
    let p3 = pt(23.0, 0.0);
    let p4 = pt(9.0, 17.0);
    let p5 = pt(3.5, 10.0);

    // Triangulate the non-convex 6-vertex chevron cleanly into two convex quads
    let mut mesh = Mesh::default();
    for pos in [p0, p1, p2, p3, p4, p5] {
        mesh.vertices.push(Vertex {
            pos,
            uv: egui::epaint::WHITE_UV,
            color,
        });
    }
    // Left arm: p0 -> p1 -> p4 -> p5
    mesh.add_triangle(0, 1, 4);
    mesh.add_triangle(0, 4, 5);
    // Right arm: p1 -> p2 -> p3 -> p4
    mesh.add_triangle(1, 2, 3);
    mesh.add_triangle(1, 3, 4);
    painter.add(Shape::mesh(mesh));
}

/// Exact RapidTyping 5.5 item top separator (`OnDrawItem` at `0x14013b7f1..0x14013b803`,
/// drawn inside the 3px gap right above the item with zero added row height).
pub fn draw_rapid_top_separator(painter: &Painter, row_rect: Rect) {
    let y = row_rect.top() - 1.5;
    painter.line_segment(
        [
            Pos2::new(row_rect.left() + 0.5, y),
            Pos2::new(row_rect.right() - 0.5, y),
        ],
        Stroke::new(1.0, MENU_SEPARATOR),
    );
}

pub fn draw_vertical_gradient(painter: &Painter, rect: Rect, stops: &[(f32, Color32)]) {
    for pair in stops.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        let y0 = rect.top() + rect.height() * t0;
        let y1 = rect.top() + rect.height() * t1;
        let mut mesh = Mesh::default();
        let v0 = mesh.vertices.len() as u32;
        mesh.vertices.push(Vertex { pos: Pos2::new(rect.left(), y0), uv: egui::epaint::WHITE_UV, color: c0 });
        mesh.vertices.push(Vertex { pos: Pos2::new(rect.right(), y0), uv: egui::epaint::WHITE_UV, color: c0 });
        mesh.vertices.push(Vertex { pos: Pos2::new(rect.right(), y1), uv: egui::epaint::WHITE_UV, color: c1 });
        mesh.vertices.push(Vertex { pos: Pos2::new(rect.left(), y1), uv: egui::epaint::WHITE_UV, color: c1 });
        mesh.add_triangle(v0, v0 + 1, v0 + 2);
        mesh.add_triangle(v0, v0 + 2, v0 + 3);
        painter.add(Shape::mesh(mesh));
    }
}

/// RapidTyping 5.5 exact `KeyCapRenderer::InitBrushes` lighten formula (`0x140033bc4`):
/// adds `+0x40` (`+64`) to every RGB channel clamped to `0xFF`.
#[inline]
pub fn rapid_lighten(c: Color32) -> Color32 {
    Color32::from_rgb(
        c.r().saturating_add(0x40),
        c.g().saturating_add(0x40),
        c.b().saturating_add(0x40),
    )
}

#[inline]
fn srgb_over(dst: Color32, src: Color32, alpha: f32) -> Color32 {
    blend_color(dst, src, alpha)
}

/// Exact RapidTyping 5.5 3D Beveled Keycap renderer (`KeyCapRenderer::DrawRectKey` at
/// `0x140033b90..0x140034449`):
/// 1. Outer rectangle (`outer`): `LinearGradientModeVertical` from `C_light` (top) to `C_base` (bottom).
/// 2. Inner inset rectangle (`outer.shrink(bevel_px)` where `bevel_px = 3.4 * world_scale`):
///    `LinearGradientModeForwardDiagonal` defined over `outer` from `C_base` (top-left) to `C_light` (bottom-right).
/// 3. Active target state: overlays `#404040 → #000000` (outer) and `#000000 → #404040` (inner)
///    at alpha `0x96 / 255` (`150 / 255 ≈ 0.5882`, exact `0x140033e17`).
pub fn draw_rapid_keycap_3d(
    painter: &Painter,
    outer: Rect,
    bevel_px: f32,
    base: Color32,
    is_active: bool,
    is_wrong: bool,
    is_ok_pressed: bool,
) {
    let base_col = if is_wrong {
        Color32::from_rgb(0xCC, 0x18, 0x18)
    } else if is_ok_pressed {
        blend_color(base, Color32::WHITE, 0.22)
    } else {
        base
    };
    let light_col = rapid_lighten(base_col);

    const ACTIVE_ALPHA: f32 = 150.0 / 255.0; // exact 0x96 from 0x140033e17
    const ACT_DARK: Color32 = Color32::from_rgb(0x00, 0x00, 0x00);
    const ACT_LIGHT: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);

    let (outer_top, outer_bot) = if is_active && !is_wrong {
        (
            srgb_over(light_col, ACT_LIGHT, ACTIVE_ALPHA),
            srgb_over(base_col, ACT_DARK, ACTIVE_ALPHA),
        )
    } else {
        (light_col, base_col)
    };

    // Pass 1: Outer Bevel Vertical Gradient (Top -> Bottom)
    {
        let mut mesh = Mesh::default();
        mesh.vertices.push(Vertex { pos: outer.left_top(), uv: egui::epaint::WHITE_UV, color: outer_top });
        mesh.vertices.push(Vertex { pos: outer.right_top(), uv: egui::epaint::WHITE_UV, color: outer_top });
        mesh.vertices.push(Vertex { pos: outer.right_bottom(), uv: egui::epaint::WHITE_UV, color: outer_bot });
        mesh.vertices.push(Vertex { pos: outer.left_bottom(), uv: egui::epaint::WHITE_UV, color: outer_bot });
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(Shape::mesh(mesh));
    }

    // Pass 2: Inner Face ForwardDiagonal Gradient (Top-Left -> Bottom-Right over outer bounds)
    let b = bevel_px.min(outer.width() * 0.4).min(outer.height() * 0.4);
    let inner = outer.shrink(b);
    if inner.width() > 0.5 && inner.height() > 0.5 {
        let w = outer.width().max(1.0);
        let h = outer.height().max(1.0);
        let denom = w * w + h * h;

        let eval_diag = |p: Pos2| -> Color32 {
            let t = (((p.x - outer.left()) * w + (p.y - outer.top()) * h) / denom).clamp(0.0, 1.0);
            let normal_c = blend_color(base_col, light_col, t);
            if is_active && !is_wrong {
                let act_c = blend_color(ACT_DARK, ACT_LIGHT, t);
                srgb_over(normal_c, act_c, ACTIVE_ALPHA)
            } else {
                normal_c
            }
        };

        let mut mesh = Mesh::default();
        let corners = [
            inner.left_top(),
            inner.right_top(),
            inner.right_bottom(),
            inner.left_bottom(),
        ];
        for pos in corners {
            mesh.vertices.push(Vertex {
                pos,
                uv: egui::epaint::WHITE_UV,
                color: eval_diag(pos),
            });
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        painter.add(Shape::mesh(mesh));
    }
}

pub fn blend_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let mix = |c1: u8, c2: u8| -> u8 {
        ((c1 as f32) * (1.0 - t) + (c2 as f32) * t).clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

pub fn rapid_button(label: &str, primary: bool) -> egui::Button<'_> {
    if primary {
        egui::Button::new(egui::RichText::new(label).color(Color32::WHITE).strong())
            .fill(Color32::from_rgb(0x2D, 0x9C, 0x3A))
            .corner_radius(CornerRadius::same(3))
    } else {
        egui::Button::new(egui::RichText::new(label).color(TEXT_PRIMARY))
            .fill(Color32::from_rgb(0xE8, 0xEB, 0xF0))
            .stroke(Stroke::new(1.0, Color32::from_rgb(0xB8, 0xBF, 0xC8)))
            .corner_radius(CornerRadius::same(3))
    }
}
