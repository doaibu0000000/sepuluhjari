use crate::model::{
    AccuracyUnit, AppSettings, Course, LanguageCode, Lesson, SpeedUnit, TimeDisplayMode,
};
use crate::typing_engine::TypingSession;
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Order, Painter, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, epaint::PathShape,
};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolbarPopup {
    None,
    Course,
    Lesson { hovered_section: Option<String> },
    Speed,
    Accuracy,
    Time,
}

pub enum ToolbarAction {
    None,
    SelectCourse(String),
    SelectLesson(String),
    AddMoreCourses,
    TogglePause,
    Restart,
    SetSpeedUnit(SpeedUnit),
    SetAccuracyUnit(AccuracyUnit),
    SetTimeMode(TimeDisplayMode),
}

#[allow(clippy::too_many_arguments)]
pub fn show_toolbar(
    ui: &mut Ui,
    courses: &[Course],
    active_course: &Course,
    active_lesson: &Lesson,
    completed_ids: &HashSet<String>,
    session: &TypingSession,
    settings: &AppSettings,
    popup: &mut ToolbarPopup,
) -> ToolbarAction {
    let mut action = ToolbarAction::None;
    let lang = settings.language;

    let full_rect = ui.available_rect_before_wrap();
    let bar_rect = Rect::from_min_size(full_rect.min, Vec2::new(full_rect.width(), 42.0));
    ui.allocate_rect(bar_rect, Sense::hover());

    let painter = ui.painter_at(bar_rect);
    painter.rect_filled(bar_rect, CornerRadius::ZERO, Color32::from_rgb(0xF3, 0xF3, 0xF3));
    painter.line_segment(
        [
            Pos2::new(bar_rect.left(), bar_rect.bottom() - 0.5),
            Pos2::new(bar_rect.right(), bar_rect.bottom() - 0.5),
        ],
        Stroke::new(1.0, Color32::from_rgb(0xC6, 0xC6, 0xC6)),
    );

    let mut x = bar_rect.left() + 8.0;
    let cy = bar_rect.center().y;
    let mut keep_rects: Vec<Rect> = Vec::new();

    // ===== 1. COURSE DROPDOWN ([Notebook] EN 1. Introduction ▾) =====
    let course_text_w = painter
        .layout_no_wrap(active_course.name.clone(), FontId::proportional(13.5), Color32::BLACK)
        .size()
        .x;
    let course_rect = Rect::from_min_size(
        Pos2::new(x, bar_rect.top() + 3.0),
        Vec2::new(30.0 + course_text_w + 24.0, 36.0),
    );
    keep_rects.push(course_rect);
    let course_open = matches!(popup, ToolbarPopup::Course);
    let course_resp = ui.interact(course_rect, Id::unique("tb_course_btn"), Sense::click());
    if course_open {
        painter.rect_filled(course_rect, CornerRadius::same(2), Color32::from_rgb(0x6D, 0xB0, 0xDD));
    } else if course_resp.hovered() {
        painter.rect_filled(course_rect, CornerRadius::same(2), Color32::from_rgb(0xE2, 0xE6, 0xEC));
    }
    draw_notebook_icon(&painter, Pos2::new(course_rect.left() + 15.0, cy));
    painter.text(
        Pos2::new(course_rect.left() + 31.0, cy),
        Align2::LEFT_CENTER,
        &active_course.name,
        FontId::proportional(13.5),
        Color32::from_rgb(0x1E, 0x1E, 0x1E),
    );
    draw_down_arrow(&painter, Pos2::new(course_rect.right() - 12.0, cy), Color32::from_rgb(0x22, 0x22, 0x22));
    if course_resp.clicked() {
        *popup = if course_open { ToolbarPopup::None } else { ToolbarPopup::Course };
    }
    x = course_rect.right() + 6.0;

    // ===== 2. LESSON DROPDOWN ([Doc] 1. Basics - Lesson 1 ▾) =====
    let lesson_label = active_lesson.display_label();
    let lesson_text_w = painter
        .layout_no_wrap(lesson_label.clone(), FontId::proportional(13.5), Color32::BLACK)
        .size()
        .x;
    let lesson_rect = Rect::from_min_size(
        Pos2::new(x, bar_rect.top() + 3.0),
        Vec2::new(28.0 + lesson_text_w + 24.0, 36.0),
    );
    keep_rects.push(lesson_rect);
    let lesson_open = matches!(popup, ToolbarPopup::Lesson { .. });
    let lesson_resp = ui.interact(lesson_rect, Id::unique("tb_lesson_btn"), Sense::click());
    if lesson_open {
        painter.rect_filled(lesson_rect, CornerRadius::same(2), Color32::from_rgb(0x6D, 0xB0, 0xDD));
    } else if lesson_resp.hovered() {
        painter.rect_filled(lesson_rect, CornerRadius::same(2), Color32::from_rgb(0xE2, 0xE6, 0xEC));
    }
    draw_doc_icon(&painter, Pos2::new(lesson_rect.left() + 14.0, cy));
    painter.text(
        Pos2::new(lesson_rect.left() + 29.0, cy),
        Align2::LEFT_CENTER,
        &lesson_label,
        FontId::proportional(13.5),
        Color32::from_rgb(0x1E, 0x1E, 0x1E),
    );
    draw_down_arrow(&painter, Pos2::new(lesson_rect.right() - 12.0, cy), Color32::from_rgb(0x22, 0x22, 0x22));
    if lesson_resp.clicked() {
        *popup = if lesson_open {
            ToolbarPopup::None
        } else {
            let init_sec = if active_lesson.section.is_empty() {
                None
            } else {
                Some(active_lesson.section.clone())
            };
            ToolbarPopup::Lesson { hovered_section: init_sec }
        };
    }
    x = lesson_rect.right() + 8.0;

    // Vertical divider
    painter.line_segment(
        [Pos2::new(x, bar_rect.top() + 7.0), Pos2::new(x, bar_rect.bottom() - 7.0)],
        Stroke::new(1.0, Color32::from_rgb(0xB8, 0xB8, 0xB8)),
    );
    x += 10.0;

    // ===== 3. PLAY / PAUSE BUTTON =====
    let play_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 5.0), Vec2::new(30.0, 32.0));
    let play_resp = ui.interact(play_rect, Id::unique("tb_play_pause"), Sense::click());
    if play_resp.hovered() {
        painter.rect_filled(play_rect, CornerRadius::same(3), Color32::from_rgb(0xE2, 0xE6, 0xEC));
    }
    let show_pause_bars = session.started && !session.paused;
    let icon_col = Color32::from_rgb(0x7A, 0x7A, 0x7A);
    if show_pause_bars {
        let c = play_rect.center();
        painter.rect_filled(Rect::from_min_size(Pos2::new(c.x - 5.0, c.y - 7.0), Vec2::new(3.5, 14.0)), CornerRadius::ZERO, icon_col);
        painter.rect_filled(Rect::from_min_size(Pos2::new(c.x + 1.5, c.y - 7.0), Vec2::new(3.5, 14.0)), CornerRadius::ZERO, icon_col);
    } else {
        let c = play_rect.center();
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(c.x - 4.5, c.y - 7.5),
                Pos2::new(c.x + 7.5, c.y),
                Pos2::new(c.x - 4.5, c.y + 7.5),
            ],
            icon_col,
            Stroke::NONE,
        ));
    }
    if play_resp.clicked() {
        action = ToolbarAction::TogglePause;
    }
    x = play_rect.right() + 6.0;

    // ===== 4. SPEED DROPDOWN (shown on Beginner / Experienced / Advanced / Testing) =====
    let mut speed_rect = Rect::NOTHING;
    if active_course.show_speed_in_toolbar {
        let speed_val = match settings.speed_unit {
            SpeedUnit::Wpm => format!("{} WPM", session.live_wpm().round() as u32),
            SpeedUnit::Cpm => format!("{} CPM", session.live_cpm().round() as u32),
            SpeedUnit::Kpm => format!("{} KPM", session.live_kpm().round() as u32),
            SpeedUnit::NetWpm => format!("{} NWPM", session.live_net_wpm().round() as u32),
        };
        let speed_col = if !session.started || session.paused {
            Color32::from_rgb(0x28, 0x28, 0x28)
        } else if session.live_wpm() >= active_course.goal_wpm as f32 {
            Color32::from_rgb(0x26, 0xA6, 0x20)
        } else {
            Color32::from_rgb(0x26, 0xA6, 0x20)
        };
        let tw = painter.layout_no_wrap(speed_val.clone(), FontId::proportional(13.5), speed_col).size().x;
        speed_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 5.0), Vec2::new(tw + 24.0, 32.0));
        keep_rects.push(speed_rect);
        let resp = ui.interact(speed_rect, Id::unique("tb_speed"), Sense::click());
        if resp.hovered() || matches!(popup, ToolbarPopup::Speed) {
            painter.rect_filled(speed_rect, CornerRadius::same(3), Color32::from_rgb(0xE2, 0xE6, 0xEC));
        }
        painter.text(Pos2::new(speed_rect.left() + 6.0, cy), Align2::LEFT_CENTER, speed_val, FontId::proportional(13.5), speed_col);
        draw_down_arrow(&painter, Pos2::new(speed_rect.right() - 9.0, cy), Color32::from_rgb(0x22, 0x22, 0x22));
        if resp.clicked() {
            *popup = if matches!(popup, ToolbarPopup::Speed) { ToolbarPopup::None } else { ToolbarPopup::Speed };
        }
        x = speed_rect.right() + 4.0;
    }

    // ===== 5. ACCURACY DROPDOWN =====
    let mut acc_rect = Rect::NOTHING;
    if active_course.show_accuracy_in_toolbar {
        let acc_val = match settings.accuracy_unit {
            AccuracyUnit::AccuracyPct => format!("{}%", session.live_accuracy_pct().round() as u32),
            AccuracyUnit::ErrorsPct => format!("{}%", session.live_errors_pct().round() as u32),
            AccuracyUnit::SlowdownPct => format!("{}%", session.live_slowdown_pct().round() as u32),
        };
        let acc_col = if !session.started || session.paused {
            Color32::from_rgb(0x28, 0x28, 0x28)
        } else if session.live_accuracy_pct() < (100.0 - active_course.max_error_pct) {
            Color32::from_rgb(0xD9, 0x25, 0x25)
        } else {
            Color32::from_rgb(0x26, 0xA6, 0x20)
        };
        let tw = painter.layout_no_wrap(acc_val.clone(), FontId::proportional(13.5), acc_col).size().x;
        acc_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 5.0), Vec2::new(tw + 24.0, 32.0));
        keep_rects.push(acc_rect);
        let resp = ui.interact(acc_rect, Id::unique("tb_acc"), Sense::click());
        if resp.hovered() || matches!(popup, ToolbarPopup::Accuracy) {
            painter.rect_filled(acc_rect, CornerRadius::same(3), Color32::from_rgb(0xE2, 0xE6, 0xEC));
        }
        painter.text(Pos2::new(acc_rect.left() + 6.0, cy), Align2::LEFT_CENTER, acc_val, FontId::proportional(13.5), acc_col);
        draw_down_arrow(&painter, Pos2::new(acc_rect.right() - 9.0, cy), Color32::from_rgb(0x22, 0x22, 0x22));
        if resp.clicked() {
            *popup = if matches!(popup, ToolbarPopup::Accuracy) { ToolbarPopup::None } else { ToolbarPopup::Accuracy };
        }
        x = acc_rect.right() + 4.0;
    }

    // ===== 6. TIMER DROPDOWN (00:37 ▾) =====
    let disp_secs = match settings.time_mode {
        TimeDisplayMode::Remaining => {
            let lim = active_course.duration_limit_sec as f32;
            (lim - session.elapsed_sec).max(0.0)
        }
        TimeDisplayMode::Elapsed => session.elapsed_sec,
    };
    let mins = (disp_secs as u32) / 60;
    let secs = (disp_secs as u32) % 60;
    let time_str = format!("{:02}:{:02}", mins, secs);
    let time_col = if session.paused || !session.started {
        if active_course.show_speed_in_toolbar {
            Color32::from_rgb(0x28, 0x28, 0x28)
        } else {
            Color32::from_rgb(0x30, 0xA8, 0x26)
        }
    } else if session.active_has_error || session.awaiting_backspace || (settings.time_mode == TimeDisplayMode::Remaining && disp_secs <= 0.1) {
        Color32::from_rgb(0xDC, 0x24, 0x24)
    } else {
        Color32::from_rgb(0x30, 0xA8, 0x26)
    };
    let tw = painter.layout_no_wrap(time_str.clone(), FontId::proportional(13.5), time_col).size().x;
    let time_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 5.0), Vec2::new(tw + 24.0, 32.0));
    keep_rects.push(time_rect);
    let time_resp = ui.interact(time_rect, Id::unique("tb_time"), Sense::click());
    if time_resp.hovered() || matches!(popup, ToolbarPopup::Time) {
        painter.rect_filled(time_rect, CornerRadius::same(3), Color32::from_rgb(0xE2, 0xE6, 0xEC));
    }
    painter.text(Pos2::new(time_rect.left() + 6.0, cy), Align2::LEFT_CENTER, time_str, FontId::proportional(13.5), time_col);
    draw_down_arrow(&painter, Pos2::new(time_rect.right() - 9.0, cy), Color32::from_rgb(0x22, 0x22, 0x22));
    if time_resp.clicked() {
        *popup = if matches!(popup, ToolbarPopup::Time) { ToolbarPopup::None } else { ToolbarPopup::Time };
    }
    x = time_rect.right() + 6.0;

    // ===== 7. RESTART CURVED ARROW (↶) =====
    let restart_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 5.0), Vec2::new(32.0, 32.0));
    let restart_resp = ui
        .interact(restart_rect, Id::unique("tb_restart"), Sense::click())
        .on_hover_text(if lang == LanguageCode::En { "Restart the lesson (Ctrl+R)" } else { "Ulangi pelajaran (Ctrl+R)" });
    if restart_resp.hovered() {
        painter.rect_filled(restart_rect, CornerRadius::same(3), Color32::from_rgb(0xE2, 0xE6, 0xEC));
    }
    draw_restart_arrow(&painter, restart_rect.center(), Color32::from_rgb(0x7A, 0x7A, 0x7A));
    if restart_resp.clicked() {
        action = ToolbarAction::Restart;
        *popup = ToolbarPopup::None;
    }

    // ===== POPUP MENUS =====
    let mut popup_rects: Vec<Rect> = Vec::new();
    match popup.clone() {
        ToolbarPopup::Course => {
            let r = egui::Area::new(Id::unique("rt_course_popup"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(course_rect.left(), bar_rect.bottom()))
                .show(ui.ctx(), |ui| {
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(0xF5, 0xF5, 0xF5))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0x9A, 0x9A, 0x9A)))
                        .inner_margin(egui::Margin::symmetric(2, 4))
                        .show(ui, |ui| {
                            ui.set_min_width(205.0);
                            for c in courses {
                                let selected = c.id == active_course.id;
                                if menu_item_bullet(ui, &c.name, selected, false, false).clicked() {
                                    action = ToolbarAction::SelectCourse(c.id.clone());
                                    *popup = ToolbarPopup::None;
                                }
                            }
                            ui.add_space(3.0);
                            let sep = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
                            ui.painter().line_segment(
                                [Pos2::new(sep.left() + 6.0, sep.center().y), Pos2::new(sep.right() - 6.0, sep.center().y)],
                                Stroke::new(1.0, Color32::from_rgb(0xC8, 0xC8, 0xC8)),
                            );
                            ui.add_space(3.0);
                            let add_lbl = if lang == LanguageCode::En { "Add more courses..." } else { "Tambah kursus lain..." };
                            if menu_item_bullet(ui, add_lbl, false, false, false).clicked() {
                                action = ToolbarAction::AddMoreCourses;
                                *popup = ToolbarPopup::None;
                            }
                        });
                })
                .response
                .rect;
            popup_rects.push(r);
        }
        ToolbarPopup::Lesson { hovered_section } => {
            // Collect unique sections in order
            let mut sections: Vec<String> = Vec::new();
            for l in &active_course.lessons {
                if !l.section.is_empty() && !sections.contains(&l.section) {
                    sections.push(l.section.clone());
                }
            }

            if sections.is_empty() {
                // Flat lessons menu (e.g. EN 4. Advanced, EN 5. Testing)
                let r = egui::Area::new(Id::unique("rt_lesson_flat_popup"))
                    .order(Order::Foreground)
                    .fixed_pos(Pos2::new(lesson_rect.left(), bar_rect.bottom()))
                    .show(ui.ctx(), |ui| {
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(0xF5, 0xF5, 0xF5))
                            .stroke(Stroke::new(1.0, Color32::from_rgb(0x9A, 0x9A, 0x9A)))
                            .inner_margin(egui::Margin::symmetric(2, 4))
                            .show(ui, |ui| {
                                ui.set_min_width(185.0);
                                for l in &active_course.lessons {
                                    let selected = l.id == active_lesson.id;
                                    let done = completed_ids.contains(&l.id);
                                    if menu_item_bullet(ui, &l.name, selected, false, done).clicked() {
                                        action = ToolbarAction::SelectLesson(l.id.clone());
                                        *popup = ToolbarPopup::None;
                                    }
                                }
                            });
                    })
                    .response
                    .rect;
                popup_rects.push(r);
            } else {
                // Exact 2-level cascading submenu matching Screenshot 5!
                let active_sec = hovered_section
                    .clone()
                    .unwrap_or_else(|| sections[0].clone());
                let mut next_hovered = active_sec.clone();
                let mut child_y = bar_rect.bottom();

                let r1 = egui::Area::new(Id::unique("rt_lesson_sec_popup"))
                    .order(Order::Foreground)
                    .fixed_pos(Pos2::new(lesson_rect.left(), bar_rect.bottom()))
                    .show(ui.ctx(), |ui| {
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(0xF5, 0xF5, 0xF5))
                            .stroke(Stroke::new(1.0, Color32::from_rgb(0x9A, 0x9A, 0x9A)))
                            .inner_margin(egui::Margin::symmetric(2, 4))
                            .show(ui, |ui| {
                                ui.set_min_width(180.0);
                                for sec in &sections {
                                    let is_cur_sec = active_lesson.section == *sec;
                                    let is_expanded = active_sec == *sec;
                                    let resp = menu_item_cascading(ui, sec, is_cur_sec, is_expanded);
                                    if is_expanded {
                                        child_y = resp.rect.top() - 4.0;
                                    }
                                    if resp.hovered() || resp.clicked() {
                                        next_hovered = sec.clone();
                                    }
                                }
                            });
                    })
                    .response
                    .rect;
                popup_rects.push(r1);

                // Cascading right-hand Lesson list with green checkmarks ✓!
                let r2 = egui::Area::new(Id::unique("rt_lesson_sub_popup"))
                    .order(Order::Foreground)
                    .fixed_pos(Pos2::new(r1.right() - 1.0, child_y))
                    .show(ui.ctx(), |ui| {
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(0xF5, 0xF5, 0xF5))
                            .stroke(Stroke::new(1.0, Color32::from_rgb(0x9A, 0x9A, 0x9A)))
                            .inner_margin(egui::Margin::symmetric(2, 4))
                            .show(ui, |ui| {
                                ui.set_min_width(155.0);
                                for l in active_course.lessons.iter().filter(|l| l.section == next_hovered) {
                                    let selected = l.id == active_lesson.id;
                                    let done = completed_ids.contains(&l.id);
                                    if menu_item_bullet(ui, &l.name, selected, false, done).clicked() {
                                        action = ToolbarAction::SelectLesson(l.id.clone());
                                        *popup = ToolbarPopup::None;
                                    }
                                }
                            });
                    })
                    .response
                    .rect;
                popup_rects.push(r2);

                if matches!(popup, ToolbarPopup::Lesson { .. }) && next_hovered != active_sec {
                    *popup = ToolbarPopup::Lesson { hovered_section: Some(next_hovered) };
                }
            }
        }
        ToolbarPopup::Speed => {
            let r = egui::Area::new(Id::unique("rt_speed_popup"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(speed_rect.left(), bar_rect.bottom()))
                .show(ui.ctx(), |ui| {
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(0xF5, 0xF5, 0xF5))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0x9A, 0x9A, 0x9A)))
                        .inner_margin(egui::Margin::symmetric(2, 4))
                        .show(ui, |ui| {
                            ui.set_min_width(160.0);
                            for (u, lbl) in [
                                (SpeedUnit::Wpm, "WPM (words/min)"),
                                (SpeedUnit::NetWpm, "Net WPM"),
                                (SpeedUnit::Cpm, "CPM (chars/min)"),
                                (SpeedUnit::Kpm, "KPM (keys/min)"),
                            ] {
                                if menu_item_bullet(ui, lbl, settings.speed_unit == u, false, false).clicked() {
                                    action = ToolbarAction::SetSpeedUnit(u);
                                    *popup = ToolbarPopup::None;
                                }
                            }
                        });
                })
                .response
                .rect;
            popup_rects.push(r);
        }
        ToolbarPopup::Accuracy => {
            let r = egui::Area::new(Id::unique("rt_acc_popup"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(acc_rect.left(), bar_rect.bottom()))
                .show(ui.ctx(), |ui| {
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(0xF5, 0xF5, 0xF5))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0x9A, 0x9A, 0x9A)))
                        .inner_margin(egui::Margin::symmetric(2, 4))
                        .show(ui, |ui| {
                            ui.set_min_width(150.0);
                            for (u, lbl) in [
                                (AccuracyUnit::AccuracyPct, "Accuracy (%)"),
                                (AccuracyUnit::ErrorsPct, "Errors (%)"),
                                (AccuracyUnit::SlowdownPct, "Slowdown (%)"),
                            ] {
                                if menu_item_bullet(ui, lbl, settings.accuracy_unit == u, false, false).clicked() {
                                    action = ToolbarAction::SetAccuracyUnit(u);
                                    *popup = ToolbarPopup::None;
                                }
                            }
                        });
                })
                .response
                .rect;
            popup_rects.push(r);
        }
        ToolbarPopup::Time => {
            let r = egui::Area::new(Id::unique("rt_time_popup"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(time_rect.left(), bar_rect.bottom()))
                .show(ui.ctx(), |ui| {
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(0xF5, 0xF5, 0xF5))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0x9A, 0x9A, 0x9A)))
                        .inner_margin(egui::Margin::symmetric(2, 4))
                        .show(ui, |ui| {
                            ui.set_min_width(155.0);
                            for (m, lbl) in [
                                (TimeDisplayMode::Remaining, if lang == LanguageCode::En { "Remaining time" } else { "Sisa waktu" }),
                                (TimeDisplayMode::Elapsed, if lang == LanguageCode::En { "Elapsed time" } else { "Waktu berjalan" }),
                            ] {
                                if menu_item_bullet(ui, lbl, settings.time_mode == m, false, false).clicked() {
                                    action = ToolbarAction::SetTimeMode(m);
                                    *popup = ToolbarPopup::None;
                                }
                            }
                        });
                })
                .response
                .rect;
            popup_rects.push(r);
        }
        ToolbarPopup::None => {}
    }

    // Dismiss popup when clicking outside
    if !matches!(popup, ToolbarPopup::None) && ui.input(|i| i.pointer.any_click()) {
        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
            let inside_pop = popup_rects.iter().any(|r| r.contains(pos));
            let inside_btn = keep_rects.iter().any(|r| r.contains(pos));
            if !inside_pop && !inside_btn {
                *popup = ToolbarPopup::None;
            }
        }
    }

    action
}

fn menu_item_bullet(ui: &mut Ui, label: &str, selected: bool, _arrow: bool, checkmark: bool) -> egui::Response {
    let desired = Vec2::new(ui.available_width().max(140.0), 26.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(0x00, 0x78, 0xD7));
    }
    let fg = if hovered { Color32::WHITE } else { Color32::from_rgb(0x1C, 0x1C, 0x1C) };
    if selected {
        ui.painter().circle_filled(Pos2::new(rect.left() + 11.0, rect.center().y), 3.0, fg);
    }
    ui.painter().text(
        Pos2::new(rect.left() + 24.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        fg,
    );
    if checkmark {
        let cx = rect.right() - 16.0;
        let cy = rect.center().y;
        let chk_col = if hovered { Color32::from_rgb(0xB8, 0xFF, 0xA8) } else { Color32::from_rgb(0x22, 0xAA, 0x18) };
        ui.painter().add(Shape::Path(PathShape::line(
            vec![
                Pos2::new(cx - 5.0, cy),
                Pos2::new(cx - 1.5, cy + 4.0),
                Pos2::new(cx + 6.0, cy - 5.0),
            ],
            Stroke::new(2.4, chk_col),
        )));
    }
    resp
}

fn menu_item_cascading(ui: &mut Ui, label: &str, is_current: bool, is_expanded: bool) -> egui::Response {
    let desired = Vec2::new(ui.available_width().max(165.0), 27.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let highlighted = is_expanded || resp.hovered();
    if highlighted {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, Color32::from_rgb(0x00, 0x78, 0xD7));
    }
    let fg = if highlighted { Color32::WHITE } else { Color32::from_rgb(0x1C, 0x1C, 0x1C) };
    if is_current {
        ui.painter().circle_filled(Pos2::new(rect.left() + 11.0, rect.center().y), 3.0, fg);
    }
    ui.painter().text(
        Pos2::new(rect.left() + 24.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.5),
        fg,
    );
    // Right-pointing arrow ▸
    let ax = rect.right() - 10.0;
    let ay = rect.center().y;
    ui.painter().add(Shape::convex_polygon(
        vec![Pos2::new(ax - 3.0, ay - 4.0), Pos2::new(ax + 2.5, ay), Pos2::new(ax - 3.0, ay + 4.0)],
        fg,
        Stroke::NONE,
    ));
    resp
}

fn draw_notebook_icon(p: &Painter, c: Pos2) {
    let col = Color32::from_rgb(0x7E, 0x80, 0x84);
    let body = Rect::from_center_size(Pos2::new(c.x + 1.0, c.y), Vec2::new(16.0, 20.0));
    p.rect_filled(body, CornerRadius::same(2), col);
    // White label patch inside notebook
    p.rect_filled(
        Rect::from_min_size(Pos2::new(body.left() + 5.0, body.top() + 3.0), Vec2::new(8.0, 6.0)),
        CornerRadius::same(1),
        Color32::WHITE,
    );
    p.line_segment(
        [Pos2::new(body.left() + 6.5, body.top() + 5.5), Pos2::new(body.left() + 11.5, body.top() + 5.5)],
        Stroke::new(1.2, col),
    );
    // Spiral rings on left
    for dy in [-6.0, -1.5, 3.0, 7.0] {
        p.circle_filled(Pos2::new(body.left() - 0.5, c.y + dy), 1.6, Color32::from_rgb(0x55, 0x55, 0x55));
    }
}

fn draw_doc_icon(p: &Painter, c: Pos2) {
    let col = Color32::from_rgb(0x7E, 0x80, 0x84);
    let r = Rect::from_center_size(c, Vec2::new(15.0, 19.0));
    p.rect_stroke(r, CornerRadius::same(1), Stroke::new(1.7, col), StrokeKind::Inside);
    // Dog-ear fold top-right
    p.line_segment([Pos2::new(r.right() - 5.0, r.top()), Pos2::new(r.right(), r.top() + 5.0)], Stroke::new(1.5, col));
}

fn draw_down_arrow(p: &Painter, c: Pos2, col: Color32) {
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(c.x - 4.0, c.y - 2.0),
            Pos2::new(c.x + 4.0, c.y - 2.0),
            Pos2::new(c.x, c.y + 3.0),
        ],
        col,
        Stroke::NONE,
    ));
}

fn draw_restart_arrow(p: &Painter, c: Pos2, col: Color32) {
    // Curved undo arrow matching RapidTyping screenshot
    let pts = vec![
        Pos2::new(c.x - 5.0, c.y - 2.0),
        Pos2::new(c.x, c.y - 5.0),
        Pos2::new(c.x + 6.0, c.y - 3.5),
        Pos2::new(c.x + 8.5, c.y + 1.5),
        Pos2::new(c.x + 7.0, c.y + 6.0),
    ];
    p.add(Shape::Path(PathShape::line(pts, Stroke::new(2.6, col))));
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(c.x - 9.0, c.y + 1.5),
            Pos2::new(c.x - 5.5, c.y - 6.5),
            Pos2::new(c.x - 1.5, c.y + 1.0),
        ],
        col,
        Stroke::NONE,
    ));
}
