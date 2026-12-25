use crate::model::{AppSettings, Course, LanguageCode, LessonViewMode, WallpaperTheme};
use crate::typing_engine::{CharStatus, TypingSession};
use egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Mesh, Painter, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2, epaint::Vertex,
};
use std::time::Instant;

pub fn show_canvas(
    ui: &mut Ui,
    course: &Course,
    session: &TypingSession,
    settings: &AppSettings,
    anim_time: f64,
) -> bool {
    let mut clicked_resume = false;
    let rect = ui.available_rect_before_wrap();
    let _resp = ui.allocate_rect(rect, Sense::click());
    let painter = ui.painter_at(rect);

    // 1. Scenic Wallpaper Background
    draw_wallpaper(&painter, rect, settings.wallpaper, session, anim_time);

    // 2. Typing Text according to exact RapidTyping Lesson View Mode!
    let text_area = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - 8.0));
    let palette = theme_text_palette(settings.wallpaper);

    match course.view_mode {
        LessonViewMode::OneLineStaticCursor => {
            draw_one_line_static(&painter, text_area, session, settings.lesson_font_size, &palette);
        }
        LessonViewMode::OneLineMovingCursor => {
            draw_one_line_moving(&painter, text_area, session, (settings.lesson_font_size * 0.72).clamp(28.0, 44.0), &palette);
        }
        LessonViewMode::MultiLineText => {
            draw_multiline_text(&painter, text_area, session, (settings.lesson_font_size * 0.50).clamp(20.0, 30.0), &palette);
        }
    }

    // 3. Dual Bottom Progress Bars (Exact RapidTyping Screenshots 1, 2, 3!):
    //    - Full width yellow bar (#F5E216) = Time remaining for single character
    //    - Left-aligned green bar (#26B200) = Lesson progress!
    let bar_h = 6.0;
    let bar_rect = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - bar_h),
        rect.max,
    );
    painter.rect_filled(bar_rect, CornerRadius::ZERO, Color32::from_rgb(0xE8, 0xE8, 0xE0));

    let char_frac = session.char_timer_fraction(settings.char_delay_limit_ms);
    if char_frac > 0.0 {
        let yellow_rect = Rect::from_min_size(
            bar_rect.min,
            Vec2::new(bar_rect.width() * char_frac, bar_h),
        );
        painter.rect_filled(yellow_rect, CornerRadius::ZERO, Color32::from_rgb(0xF6, 0xE6, 0x16));
    }

    let prog_frac = session.progress_fraction();
    if prog_frac > 0.0 {
        let green_rect = Rect::from_min_size(
            Pos2::new(bar_rect.left(), bar_rect.top() + 1.0),
            Vec2::new(bar_rect.width() * prog_frac, bar_h - 1.0),
        );
        painter.rect_filled(green_rect, CornerRadius::ZERO, Color32::from_rgb(0x26, 0xB2, 0x00));
    }

    // 4. Pause Overlay
    if session.paused {
        painter.rect_filled(rect, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(20, 26, 36, 138));
        let card = Rect::from_center_size(rect.center(), Vec2::new(340.0, 145.0));
        painter.rect(
            card,
            CornerRadius::same(8),
            Color32::from_rgba_unmultiplied(36, 40, 48, 240),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 45)),
            StrokeKind::Inside,
        );
        let title = if settings.language == LanguageCode::En { "Lesson Paused" } else { "Latihan Dijeda" };
        let sub = if settings.language == LanguageCode::En {
            "Press any key or click Resume"
        } else {
            "Tekan tombol apa saja atau klik Lanjut"
        };
        painter.text(
            Pos2::new(card.center().x, card.top() + 36.0),
            Align2::CENTER_CENTER,
            title,
            FontId::proportional(20.0),
            Color32::WHITE,
        );
        painter.text(
            Pos2::new(card.center().x, card.top() + 68.0),
            Align2::CENTER_CENTER,
            sub,
            FontId::proportional(13.0),
            Color32::from_rgb(0xC8, 0xD2, 0xE0),
        );
        let btn_rect = Rect::from_center_size(Pos2::new(card.center().x, card.bottom() - 34.0), Vec2::new(130.0, 34.0));
        let btn_resp = ui.interact(btn_rect, egui::Id::unique("canvas_resume_btn"), Sense::click());
        let btn_col = if btn_resp.hovered() {
            Color32::from_rgb(0x36, 0xBD, 0x2E)
        } else {
            Color32::from_rgb(0x2A, 0xA6, 0x22)
        };
        painter.rect_filled(btn_rect, CornerRadius::same(5), btn_col);
        painter.text(
            btn_rect.center(),
            Align2::CENTER_CENTER,
            if settings.language == LanguageCode::En { "▶  Resume" } else { "▶  Lanjut" },
            FontId::proportional(14.0),
            Color32::WHITE,
        );
        if btn_resp.clicked() {
            clicked_resume = true;
        }
    }

    clicked_resume
}

struct TextPalette {
    upcoming: Color32,
    correct: Color32,
    wrong: Color32,
    delayed: Color32,
    cursor_border: Color32,
}

fn theme_text_palette(theme: WallpaperTheme) -> TextPalette {
    match theme {
        WallpaperTheme::Light => TextPalette {
            upcoming: Color32::from_rgb(0x0A, 0x0A, 0x0A),
            correct: Color32::from_rgb(0x26, 0xB2, 0x00),
            wrong: Color32::from_rgb(0xFF, 0x23, 0x23),
            delayed: Color32::from_rgb(0xC8, 0xA8, 0x00),
            cursor_border: Color32::from_rgb(0x16, 0x16, 0x16),
        },
        WallpaperTheme::BlankPaper => TextPalette {
            upcoming: Color32::from_rgb(0x0A, 0x0A, 0x0A),
            correct: Color32::from_rgb(0x55, 0xAA, 0x22),
            wrong: Color32::from_rgb(0xFF, 0x20, 0x20),
            delayed: Color32::from_rgb(0xC8, 0xA8, 0x00),
            cursor_border: Color32::from_rgb(0x18, 0x18, 0x18),
        },
        WallpaperTheme::Marine => TextPalette {
            upcoming: Color32::from_rgb(0x12, 0x12, 0x30),
            correct: Color32::from_rgb(0x97, 0xDB, 0x67),
            wrong: Color32::from_rgb(0xFF, 0x68, 0x4A),
            delayed: Color32::from_rgb(0xF1, 0xCC, 0x1D),
            cursor_border: Color32::from_rgb(0x12, 0x12, 0x30),
        },
        WallpaperTheme::Dark => TextPalette {
            upcoming: Color32::from_rgb(0xC7, 0xC8, 0xFF),
            correct: Color32::from_rgb(0x26, 0xCD, 0x00),
            wrong: Color32::from_rgb(0xFF, 0x51, 0x44),
            delayed: Color32::from_rgb(0xE5, 0xDE, 0x50),
            cursor_border: Color32::from_rgb(0xC7, 0xC8, 0xFF),
        },
        WallpaperTheme::Animation => TextPalette {
            upcoming: Color32::from_rgb(0x0A, 0x0A, 0x0A),
            correct: Color32::from_rgb(0x00, 0x70, 0x00),
            wrong: Color32::from_rgb(0xD8, 0x34, 0x24),
            delayed: Color32::from_rgb(0xD8, 0xB8, 0x00),
            cursor_border: Color32::from_rgb(0x14, 0x14, 0x14),
        },
    }
}

/// Exact RapidTyping Introduction & Beginner view:
/// Active character anchored at ~35.5% width inside crisp rectangular box; text scrolls smoothly left!
fn draw_one_line_static(
    painter: &Painter,
    rect: Rect,
    session: &TypingSession,
    font_size: f32,
    pal: &TextPalette,
) {
    let font = FontId::new(font_size, FontFamily::Monospace);
    let cell_w = font_size * 0.68;
    let box_h = font_size * 1.24;
    let anchor_x = rect.left() + rect.width() * 0.355;
    let cy = rect.center().y - 4.0;

    let cursor = session.cursor;
    let start = cursor.saturating_sub(20);
    let end = (cursor + 34).min(session.chars.len());

    for i in start..end {
        let ch = session.chars[i];
        let x = anchor_x + (i as f32 - cursor as f32) * cell_w;
        if x + cell_w < rect.left() || x - cell_w > rect.right() {
            continue;
        }
        let cell = Rect::from_center_size(Pos2::new(x, cy), Vec2::new(cell_w, box_h));
        let is_active = i == cursor;

        if is_active {
            let err = session.active_has_error || session.awaiting_backspace;
            let border_col = if err { pal.wrong } else { pal.cursor_border };
            let text_col = if err { pal.wrong } else { pal.upcoming };
            painter.rect_stroke(cell, CornerRadius::ZERO, Stroke::new(1.5, border_col), StrokeKind::Inside);
            draw_glyph(painter, cell.center(), ch, &font, text_col, false);
        } else if i < cursor {
            let st = session.states[i];
            let col = match st {
                CharStatus::Correct => pal.correct,
                CharStatus::Error => pal.wrong,
                CharStatus::Delayed => pal.delayed,
                CharStatus::Pending => pal.upcoming,
            };
            // Exact RapidTyping detail (Screenshot 2 & 5): mistyped Space renders a red middle dot ·!
            draw_glyph(painter, cell.center(), ch, &font, col, st == CharStatus::Error);
        } else {
            draw_glyph(painter, cell.center(), ch, &font, pal.upcoming, false);
        }
    }
}

/// Exact RapidTyping Experienced view (Screenshot 7):
/// Shows one line chunk across canvas width, cursor box moves left-to-right across the chunk!
fn draw_one_line_moving(
    painter: &Painter,
    rect: Rect,
    session: &TypingSession,
    font_size: f32,
    pal: &TextPalette,
) {
    let font = FontId::new(font_size, FontFamily::Monospace);
    let cell_w = font_size * 0.63;
    let box_h = font_size * 1.24;
    let margin_x = 74.0;
    let avail_w = (rect.width() - margin_x * 2.0).max(cell_w * 8.0);
    let chars_per_line = (avail_w / cell_w).floor().max(12.0) as usize;

    let page = session.cursor / chars_per_line;
    let start = page * chars_per_line;
    let end = (start + chars_per_line).min(session.chars.len());
    let cy = rect.center().y - 8.0;

    for i in start..end {
        let ch = session.chars[i];
        let col_idx = i - start;
        let x = rect.left() + margin_x + col_idx as f32 * cell_w + cell_w * 0.5;
        let cell = Rect::from_center_size(Pos2::new(x, cy), Vec2::new(cell_w, box_h));
        let is_active = i == session.cursor;

        if is_active {
            let err = session.active_has_error || session.awaiting_backspace;
            let border_col = if err { pal.wrong } else { pal.cursor_border };
            let text_col = if err { pal.wrong } else { pal.upcoming };
            painter.rect_stroke(cell, CornerRadius::ZERO, Stroke::new(1.5, border_col), StrokeKind::Inside);
            draw_glyph(painter, cell.center(), ch, &font, text_col, false);
        } else if i < session.cursor {
            let st = session.states[i];
            let col = match st {
                CharStatus::Correct => pal.correct,
                CharStatus::Error => pal.wrong,
                CharStatus::Delayed => pal.delayed,
                CharStatus::Pending => pal.upcoming,
            };
            draw_glyph(painter, cell.center(), ch, &font, col, st == CharStatus::Error);
        } else {
            draw_glyph(painter, cell.center(), ch, &font, pal.upcoming, false);
        }
    }
}

/// Exact RapidTyping Advanced & Testing view (Screenshot 8):
/// Full multi-line wrapped paragraph text with explicit Tab `→` and Enter `↵` markers!
fn draw_multiline_text(
    painter: &Painter,
    rect: Rect,
    session: &TypingSession,
    font_size: f32,
    pal: &TextPalette,
) {
    let font = FontId::new(font_size, FontFamily::Monospace);
    let cell_w = font_size * 0.62;
    let line_h = font_size * 1.48;
    let margin_x = 76.0;
    let margin_y = 22.0;
    let max_cols = ((rect.width() - margin_x * 2.0) / cell_w).floor().max(24.0) as usize;

    // Word-wrap character indices into visual lines preserving exact original indices
    let mut lines: Vec<Vec<usize>> = vec![Vec::new()];
    let mut i = 0;
    while i < session.chars.len() {
        let ch = session.chars[i];
        if ch == '\n' {
            lines.last_mut().unwrap().push(i);
            lines.push(Vec::new());
            i += 1;
            continue;
        }
        // Check word length ahead to avoid splitting mid-word
        if !ch.is_whitespace() && !lines.last().unwrap().is_empty() {
            let mut word_end = i;
            while word_end < session.chars.len() && !session.chars[word_end].is_whitespace() {
                word_end += 1;
            }
            let word_len = word_end - i;
            if lines.last().unwrap().len() + word_len > max_cols && word_len <= max_cols {
                lines.push(Vec::new());
            }
        }
        if lines.last().unwrap().len() >= max_cols {
            lines.push(Vec::new());
        }
        lines.last_mut().unwrap().push(i);
        i += 1;
    }

    // Find which visual line holds session.cursor
    let mut cursor_line = 0usize;
    for (l_idx, line) in lines.iter().enumerate() {
        if line.contains(&session.cursor) {
            cursor_line = l_idx;
            break;
        }
    }

    let visible_lines = ((rect.height() - margin_y * 2.0) / line_h).floor().max(3.0) as usize;
    let scroll_top = cursor_line.saturating_sub(visible_lines / 3);

    for (vis_row, line) in lines.iter().enumerate().skip(scroll_top).take(visible_lines + 1) {
        let y = rect.top() + margin_y + (vis_row - scroll_top) as f32 * line_h + line_h * 0.5;
        if y - line_h * 0.5 > rect.bottom() {
            break;
        }
        for (col_idx, &char_idx) in line.iter().enumerate() {
            let ch = session.chars[char_idx];
            let x = rect.left() + margin_x + col_idx as f32 * cell_w + cell_w * 0.5;
            let cell = Rect::from_center_size(Pos2::new(x, y), Vec2::new(cell_w, font_size * 1.24));
            let is_active = char_idx == session.cursor;

            if is_active {
                let err = session.active_has_error || session.awaiting_backspace;
                let border_col = if err { pal.wrong } else { pal.cursor_border };
                let text_col = if err { pal.wrong } else { pal.upcoming };
                painter.rect_stroke(cell, CornerRadius::ZERO, Stroke::new(1.5, border_col), StrokeKind::Inside);
                draw_glyph(painter, cell.center(), ch, &font, text_col, false);
            } else if char_idx < session.cursor {
                let st = session.states[char_idx];
                let col = match st {
                    CharStatus::Correct => pal.correct,
                    CharStatus::Error => pal.wrong,
                    CharStatus::Delayed => pal.delayed,
                    CharStatus::Pending => pal.upcoming,
                };
                draw_glyph(painter, cell.center(), ch, &font, col, st == CharStatus::Error);
            } else {
                draw_glyph(painter, cell.center(), ch, &font, pal.upcoming, false);
            }
        }
    }
}

fn draw_glyph(
    painter: &Painter,
    center: Pos2,
    ch: char,
    font: &FontId,
    color: Color32,
    show_error_space_dot: bool,
) {
    match ch {
        ' ' => {
            if show_error_space_dot {
                // Exact RapidTyping red middle dot for mistyped space (Screenshot 2 & 5!)
                painter.circle_filled(center, (font.size * 0.08).max(2.6), color);
            }
        }
        '\t' => {
            painter.text(center, Align2::CENTER_CENTER, "→", font.clone(), color);
        }
        '\n' => {
            painter.text(center, Align2::CENTER_CENTER, "↵", font.clone(), color);
        }
        other => {
            painter.text(center, Align2::CENTER_CENTER, other.to_string(), font.clone(), color);
        }
    }
}

/// Smooth vertical gradient helper using egui::Mesh
fn draw_vertical_gradient(painter: &Painter, rect: Rect, stops: &[(f32, Color32)]) {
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

fn draw_wallpaper(
    painter: &Painter,
    rect: Rect,
    theme: WallpaperTheme,
    session: &TypingSession,
    anim_time: f64,
) {
    match theme {
        WallpaperTheme::Light => {
            // Exact RapidTyping 5.5 Classic Light theme (#87CAFA top -> #E0F3FF -> #FFFAC6)
            draw_vertical_gradient(
                painter,
                rect,
                &[
                    (0.0, Color32::from_rgb(0x88, 0xCC, 0xFA)),
                    (0.18, Color32::from_rgb(0xCF, 0xEC, 0xFE)),
                    (0.42, Color32::from_rgb(0xE8, 0xF7, 0xFD)),
                    (0.76, Color32::from_rgb(0xF6, 0xFA, 0xE2)),
                    (1.0, Color32::from_rgb(0xFF, 0xFA, 0xC6)),
                ],
            );

            // Top-left soft white cloud pair (subtle drift)
            let drift = (anim_time as f32 * 0.35).sin() * 4.0;
            draw_soft_cloud(painter, Pos2::new(rect.left() + 64.0 + drift, rect.top() + 42.0), 1.0);
            draw_soft_cloud(painter, Pos2::new(rect.left() + 78.0 - drift * 0.5, rect.top() + 62.0), 0.92);

            // Top-right glowing coral red sun + overlapping clouds (exact RapidTyping corner!)
            let sun_c = Pos2::new(rect.right() - 48.0, rect.top() + 44.0);
            for (r, a) in [(32.0, 26), (25.0, 58), (19.0, 125), (14.5, 225)] {
                painter.circle_filled(sun_c, r, Color32::from_rgba_unmultiplied(0xF5, 0x45, 0x38, a));
            }
            painter.circle_filled(Pos2::new(sun_c.x - 3.0, sun_c.y - 3.0), 6.0, Color32::from_rgba_unmultiplied(255, 195, 180, 140));
            draw_soft_cloud(painter, Pos2::new(rect.right() - 88.0 - drift * 0.6, rect.top() + 42.0), 0.78);
            draw_soft_cloud(painter, Pos2::new(rect.right() - 62.0 + drift * 0.4, rect.top() + 58.0), 0.76);

            // Bottom-left cute purple leaping kangaroo-jerboa mascot on grassy hill
            let hop_y = if let Some(until) = session.mascot_hop_until {
                if Instant::now() < until { -8.0 } else { 0.0 }
            } else {
                0.0
            };
            draw_purple_mascot(painter, Pos2::new(rect.left() + 42.0, rect.bottom() - 8.0), hop_y);

            // Bottom-right lush green leafy tree on grassy hill
            draw_green_tree(painter, Pos2::new(rect.right() - 64.0, rect.bottom() - 8.0));
        }
        WallpaperTheme::BlankPaper => {
            painter.rect_filled(rect, CornerRadius::ZERO, Color32::WHITE);
        }
        WallpaperTheme::Marine => {
            draw_vertical_gradient(
                painter,
                rect,
                &[
                    (0.0, Color32::from_rgb(0xB1, 0xC4, 0xE9)),
                    (0.55, Color32::from_rgb(0x6C, 0x98, 0xD8)),
                    (1.0, Color32::from_rgb(0x18, 0x45, 0xA0)),
                ],
            );
            // Soft sea waves
            let y_wave = rect.bottom() - 48.0;
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(rect.left(), y_wave), rect.max),
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(15, 55, 130, 90),
            );
        }
        WallpaperTheme::Dark => {
            draw_vertical_gradient(
                painter,
                rect,
                &[
                    (0.0, Color32::from_rgb(0x00, 0x00, 0x78)),
                    (0.55, Color32::from_rgb(0x06, 0x0A, 0x38)),
                    (1.0, Color32::from_rgb(0x02, 0x02, 0x0B)),
                ],
            );
            for (fx, fy, r) in [
                (0.08, 0.16, 1.8), (0.19, 0.28, 1.4), (0.31, 0.12, 2.0), (0.48, 0.22, 1.5),
                (0.64, 0.15, 2.1), (0.78, 0.25, 1.6), (0.89, 0.18, 2.0), (0.14, 0.72, 1.4),
                (0.84, 0.74, 1.6),
            ] {
                painter.circle_filled(
                    Pos2::new(rect.left() + rect.width() * fx, rect.top() + rect.height() * fy),
                    r,
                    Color32::from_rgba_unmultiplied(255, 245, 180, 210),
                );
            }
        }
        WallpaperTheme::Animation => {
            draw_vertical_gradient(
                painter,
                rect,
                &[
                    (0.0, Color32::from_rgb(0x7D, 0xBA, 0xF7)),
                    (0.55, Color32::from_rgb(0x42, 0xA4, 0xC8)),
                    (1.0, Color32::from_rgb(0x00, 0x80, 0x80)),
                ],
            );
            // Continuously drifting animated underwater bubbles (matching RapidTyping 2-1.xml)
            for i in 0..10 {
                let speed = 18.0 + (i % 4) as f32 * 9.0;
                let bx = rect.left() + ((i as f32 * 113.0 + anim_time as f32 * (8.0 + (i % 3) as f32 * 4.0)) % rect.width().max(1.0));
                let by = rect.bottom() - ((i as f32 * 47.0 + anim_time as f32 * speed) % rect.height().max(1.0));
                let r = 6.0 + (i % 4) as f32 * 3.5;
                painter.circle_stroke(Pos2::new(bx, by), r, Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 255, 255, 130)));
                painter.circle_filled(Pos2::new(bx - r * 0.3, by - r * 0.3), r * 0.22, Color32::from_rgba_unmultiplied(255, 255, 255, 160));
            }
        }
    }
}

fn draw_soft_cloud(p: &Painter, c: Pos2, s: f32) {
    let shadow = Color32::from_rgba_unmultiplied(180, 214, 244, 155);
    let main = Color32::from_rgba_unmultiplied(255, 255, 255, 232);
    p.circle_filled(Pos2::new(c.x - 24.0 * s, c.y + 4.0 * s), 11.0 * s, shadow);
    p.circle_filled(Pos2::new(c.x, c.y + 3.0 * s), 15.0 * s, shadow);
    p.circle_filled(Pos2::new(c.x + 26.0 * s, c.y + 4.0 * s), 11.0 * s, shadow);
    p.rect_filled(Rect::from_center_size(Pos2::new(c.x, c.y + 7.0 * s), Vec2::new(56.0 * s, 10.0 * s)), CornerRadius::same((5.0 * s) as u8), shadow);

    p.circle_filled(Pos2::new(c.x - 26.0 * s, c.y + 1.0 * s), 10.0 * s, main);
    p.circle_filled(Pos2::new(c.x - 8.0 * s, c.y - 4.0 * s), 13.0 * s, main);
    p.circle_filled(Pos2::new(c.x + 12.0 * s, c.y - 2.0 * s), 12.0 * s, main);
    p.circle_filled(Pos2::new(c.x + 28.0 * s, c.y + 2.0 * s), 9.0 * s, main);
    p.rect_filled(Rect::from_center_size(Pos2::new(c.x, c.y + 4.0 * s), Vec2::new(58.0 * s, 10.0 * s)), CornerRadius::same((5.0 * s) as u8), main);
}

fn draw_purple_mascot(p: &Painter, base: Pos2, hop_y: f32) {
    // Grassy sandy patch
    p.circle_filled(Pos2::new(base.x - 4.0, base.y + 14.0), 32.0, Color32::from_rgb(0xD4, 0xC6, 0x6E));
    p.circle_filled(Pos2::new(base.x + 16.0, base.y + 18.0), 26.0, Color32::from_rgb(0x98, 0xBF, 0x48));
    // Grass tufts & tiny flowers
    for &(dx, h) in &[(-24.0, 9.0), (-12.0, 7.0), (18.0, 8.0), (34.0, 6.0)] {
        p.line_segment([Pos2::new(base.x + dx, base.y), Pos2::new(base.x + dx - 2.0, base.y - h)], Stroke::new(1.5, Color32::from_rgb(0x4E, 0x8A, 0x24)));
    }
    p.circle_filled(Pos2::new(base.x - 16.0, base.y - 3.0), 2.0, Color32::from_rgb(0xF5, 0x6A, 0x3A));
    p.circle_filled(Pos2::new(base.x + 22.0, base.y - 2.0), 2.0, Color32::from_rgb(0xFF, 0xD4, 0x3B));

    let m = Pos2::new(base.x, base.y + hop_y);
    let body_col = Color32::from_rgb(0x7E, 0x78, 0xE6);
    let dark_col = Color32::from_rgb(0x4F, 0x49, 0xB2);

    // Sweeping tail
    let tail = vec![
        Pos2::new(m.x - 10.0, m.y - 26.0),
        Pos2::new(m.x - 24.0, m.y - 32.0),
        Pos2::new(m.x - 29.0, m.y - 46.0),
        Pos2::new(m.x - 36.0, m.y - 52.0),
    ];
    p.add(Shape::Path(egui::epaint::PathShape::line(tail, Stroke::new(3.6, body_col))));
    p.circle_filled(Pos2::new(m.x - 36.0, m.y - 52.0), 3.0, Color32::from_rgb(0xA4, 0x9F, 0xF8));

    // Hind legs
    p.add(Shape::Path(egui::epaint::PathShape::line(
        vec![Pos2::new(m.x - 4.0, m.y - 22.0), Pos2::new(m.x - 12.0, m.y - 10.0), Pos2::new(m.x + 2.0, m.y - 4.0), Pos2::new(m.x + 12.0, m.y - 4.0)],
        Stroke::new(3.2, dark_col),
    )));
    p.add(Shape::Path(egui::epaint::PathShape::line(
        vec![Pos2::new(m.x + 2.0, m.y - 23.0), Pos2::new(m.x + 6.0, m.y - 10.0), Pos2::new(m.x + 18.0, m.y - 4.0), Pos2::new(m.x + 26.0, m.y - 4.0)],
        Stroke::new(3.2, body_col),
    )));

    // Body + belly
    p.circle_filled(Pos2::new(m.x - 2.0, m.y - 28.0), 11.0, body_col);
    p.circle_filled(Pos2::new(m.x + 6.0, m.y - 32.0), 9.0, body_col);
    p.circle_filled(Pos2::new(m.x + 2.0, m.y - 26.0), 6.0, Color32::from_rgb(0xB8, 0xB4, 0xFB));

    // Head + ears + eye
    let head = Pos2::new(m.x + 17.0, m.y - 43.0);
    p.circle_filled(Pos2::new(head.x - 3.0, head.y - 10.0), 4.0, dark_col);
    p.circle_filled(Pos2::new(head.x + 2.0, head.y - 11.0), 4.2, body_col);
    p.circle_filled(head, 7.5, Color32::from_rgb(0x8D, 0x87, 0xF2));
    p.circle_filled(Pos2::new(head.x + 2.5, head.y - 1.5), 2.2, Color32::WHITE);
    p.circle_filled(Pos2::new(head.x + 3.2, head.y - 1.5), 1.2, Color32::from_rgb(0x1B, 0x18, 0x45));
    p.circle_filled(Pos2::new(head.x + 7.5, head.y + 1.5), 1.4, Color32::from_rgb(0x2A, 0x26, 0x6A));
}

fn draw_green_tree(p: &Painter, base: Pos2) {
    // Grassy mound
    p.circle_filled(Pos2::new(base.x, base.y + 22.0), 42.0, Color32::from_rgb(0xD2, 0xC4, 0x70));
    p.circle_filled(Pos2::new(base.x + 4.0, base.y + 26.0), 36.0, Color32::from_rgb(0x89, 0xB8, 0x46));

    // Trunk & branches
    let trunk = Color32::from_rgb(0x8C, 0x5D, 0x34);
    p.line_segment([Pos2::new(base.x + 4.0, base.y - 2.0), Pos2::new(base.x, base.y - 44.0)], Stroke::new(7.0, trunk));
    p.line_segment([Pos2::new(base.x + 1.0, base.y - 28.0), Pos2::new(base.x - 16.0, base.y - 46.0)], Stroke::new(4.0, trunk));
    p.line_segment([Pos2::new(base.x + 2.0, base.y - 30.0), Pos2::new(base.x + 20.0, base.y - 46.0)], Stroke::new(4.0, trunk));

    // Layered green canopy
    let canopy: &[(f32, f32, f32, Color32)] = &[
        (-22.0, -48.0, 15.0, Color32::from_rgb(0x2B, 0x9C, 0x32)),
        (22.0, -48.0, 16.0, Color32::from_rgb(0x2B, 0x9C, 0x32)),
        (0.0, -64.0, 21.0, Color32::from_rgb(0x3B, 0xB5, 0x3E)),
        (-15.0, -56.0, 14.0, Color32::from_rgb(0x4D, 0xC8, 0x4A)),
        (16.0, -58.0, 15.0, Color32::from_rgb(0x46, 0xC0, 0x45)),
        (2.0, -70.0, 13.0, Color32::from_rgb(0x66, 0xDC, 0x5C)),
        (30.0, -40.0, 10.0, Color32::from_rgb(0x35, 0xAA, 0x38)),
        (-30.0, -40.0, 10.0, Color32::from_rgb(0x3A, 0xB0, 0x3D)),
    ];
    for &(dx, dy, r, col) in canopy {
        p.circle_filled(Pos2::new(base.x + dx, base.y + dy), r, col);
    }
    p.circle_filled(Pos2::new(base.x - 18.0, base.y - 3.0), 2.0, Color32::from_rgb(0xEF, 0x53, 0x50));
    p.circle_filled(Pos2::new(base.x + 24.0, base.y - 3.0), 2.0, Color32::from_rgb(0xFF, 0xCA, 0x28));
}
