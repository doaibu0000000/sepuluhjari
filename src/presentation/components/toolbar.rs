use crate::data::i18n::tr;
use crate::domain::course::{Course, Lesson};
use crate::domain::profile::{AccuracyUnit, AppSettings, SpeedUnit, TimeDisplayMode};
use crate::domain::typing_engine::TypingSession;
use crate::presentation::theme::{
    MENU_HOVER_BLUE, RAPID_GREEN, TEXT_PRIMARY, TOOLBAR_BG, TOOLBAR_BORDER, draw_rapid_checkmark,
    draw_rapid_top_separator, rapid_popup_frame,
};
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
    OpenAddCoursesDialog,
    TogglePause,
    Restart,
    SetSpeedUnit(SpeedUnit),
    SetAccuracyUnit(AccuracyUnit),
    SetTimeMode(TimeDisplayMode),
}

const POPUP_FONT_SIZE: f32 = 15.0;
const POPUP_ROW_H_LEAF: f32 = 31.0; // Course & Lesson child rows (`0x14013b4c5`, 31px -> 28px draw + 3px bottom gap)
const POPUP_ROW_H_SECTION: f32 = 29.0; // Lesson section parent rows (29px -> 26px draw + 3px bottom gap)
const POPUP_BOTTOM_GAP: f32 = 3.0; // Exact `0x14013b756` (`rcDraw.bottom = rcItem.bottom - max(3, h/6)`)
const POPUP_FRAME_PAD_X: f32 = 6.0; // `inner_margin` (2+2) + 1px outer border stroke on left & right (1+1) = 6px total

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

    // Exact RapidTyping 5.5 toolbar height = 46px (bottom 1px `#A0A0A0` shared with popup top border)
    let full_rect = ui.available_rect_before_wrap();
    let bar_rect = Rect::from_min_size(full_rect.min, Vec2::new(full_rect.width(), 46.0));
    ui.allocate_rect(bar_rect, Sense::hover());

    let painter = ui.painter_at(bar_rect);
    painter.rect_filled(bar_rect, CornerRadius::ZERO, TOOLBAR_BG);
    painter.line_segment(
        [
            Pos2::new(bar_rect.left(), bar_rect.bottom() - 0.5),
            Pos2::new(bar_rect.right(), bar_rect.bottom() - 0.5),
        ],
        Stroke::new(1.0, TOOLBAR_BORDER),
    );

    let mut x = bar_rect.left();
    let cy = bar_rect.center().y;
    let mut keep_rects: Vec<Rect> = Vec::new();
    let tb_font = FontId::proportional(POPUP_FONT_SIZE);

    // 1. Course Dropdown (starts flush at left edge; exact 209px width for `EN 1. Introduction`)
    let course_tw = painter
        .layout_no_wrap(active_course.name.clone(), tb_font.clone(), TEXT_PRIMARY)
        .size()
        .x;
    let course_w = (47.0 + course_tw + 38.0).max(209.0).round();
    let course_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top()), Vec2::new(course_w, 45.0));
    keep_rects.push(course_rect);
    let course_open = matches!(popup, ToolbarPopup::Course);
    let course_resp = ui.interact(course_rect, Id::unique("tb_course_btn"), Sense::click());
    if !course_open && course_resp.hovered() {
        painter.rect_filled(course_rect, CornerRadius::ZERO, Color32::from_rgb(0xE4, 0xE6, 0xEA));
    }
    draw_notebook_icon(&painter, Pos2::new(course_rect.left() + 22.0, cy));
    painter.text(
        Pos2::new(course_rect.left() + 47.0, cy),
        Align2::LEFT_CENTER,
        &active_course.name,
        tb_font.clone(),
        TEXT_PRIMARY,
    );
    draw_down_arrow(&painter, Pos2::new(course_rect.right() - 22.0, cy), TEXT_PRIMARY);
    if course_resp.clicked() {
        *popup = if course_open { ToolbarPopup::None } else { ToolbarPopup::Course };
    }
    x = course_rect.right() + 2.0;

    // 2. Lesson Dropdown (opens with `hovered_section: None` — exact RapidTyping 5.5 behavior!)
    let lesson_label = active_lesson.display_label();
    let lesson_tw = painter
        .layout_no_wrap(lesson_label.clone(), tb_font.clone(), TEXT_PRIMARY)
        .size()
        .x;
    let lesson_w = (46.0 + lesson_tw + 36.0).max(216.0).round();
    let lesson_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top()), Vec2::new(lesson_w, 45.0));
    keep_rects.push(lesson_rect);
    let lesson_open = matches!(popup, ToolbarPopup::Lesson { .. });
    let lesson_resp = ui.interact(lesson_rect, Id::unique("tb_lesson_btn"), Sense::click());
    if !lesson_open && lesson_resp.hovered() {
        painter.rect_filled(lesson_rect, CornerRadius::ZERO, Color32::from_rgb(0xE4, 0xE6, 0xEA));
    }
    draw_doc_icon(&painter, Pos2::new(lesson_rect.left() + 22.0, cy));
    painter.text(
        Pos2::new(lesson_rect.left() + 46.0, cy),
        Align2::LEFT_CENTER,
        &lesson_label,
        tb_font.clone(),
        TEXT_PRIMARY,
    );
    draw_down_arrow(&painter, Pos2::new(lesson_rect.right() - 20.0, cy), TEXT_PRIMARY);
    if lesson_resp.clicked() {
        *popup = if lesson_open {
            ToolbarPopup::None
        } else {
            ToolbarPopup::Lesson { hovered_section: None }
        };
    }
    x = lesson_rect.right() + 4.0;

    // Vertical separator bar
    painter.line_segment(
        [Pos2::new(x, bar_rect.top() + 6.0), Pos2::new(x, bar_rect.bottom() - 7.0)],
        Stroke::new(1.0, TOOLBAR_BORDER),
    );
    x += 10.0;

    // 3. Play / Pause button
    let play_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 5.0), Vec2::new(32.0, 35.0));
    let play_resp = ui
        .interact(play_rect, Id::unique("tb_play_pause"), Sense::click())
        .on_hover_text(tr(lang, "Start / Pause (F5)", "Mulai / Jeda (F5)"));
    if play_resp.hovered() {
        painter.rect_filled(play_rect, CornerRadius::same(3), Color32::from_rgb(0xE4, 0xE6, 0xEA));
    }
    let show_pause_bars = session.started && !session.paused;
    let icon_col = Color32::from_rgb(0x7E, 0x7E, 0x7E);
    if show_pause_bars {
        let c = play_rect.center();
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(c.x - 5.5, c.y - 7.5), Vec2::new(3.8, 15.0)),
            CornerRadius::ZERO,
            icon_col,
        );
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(c.x + 1.7, c.y - 7.5), Vec2::new(3.8, 15.0)),
            CornerRadius::ZERO,
            icon_col,
        );
    } else {
        let c = play_rect.center();
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(c.x - 5.0, c.y - 8.5),
                Pos2::new(c.x + 8.5, c.y),
                Pos2::new(c.x - 5.0, c.y + 8.5),
            ],
            icon_col,
            Stroke::NONE,
        ));
    }
    if play_resp.clicked() {
        action = ToolbarAction::TogglePause;
    }
    x = play_rect.right() + 6.0;

    // 4. Speed Dropdown (Beginner..Testing)
    let mut speed_rect = Rect::NOTHING;
    if active_course.show_speed_in_toolbar {
        let speed_val = match settings.speed_unit {
            SpeedUnit::Wpm => format!("{} WPM", session.live_wpm().round() as u32),
            SpeedUnit::Cpm => format!("{} CPM", session.live_cpm().round() as u32),
            SpeedUnit::Kpm => format!("{} KPM", session.live_kpm().round() as u32),
            SpeedUnit::NetWpm => format!("{} NWPM", session.live_net_wpm().round() as u32),
        };
        let speed_col = if !session.started || session.paused {
            TEXT_PRIMARY
        } else if session.live_wpm() < active_course.goal_wpm as f32 && session.elapsed_sec > 3.0 {
            Color32::from_rgb(0xDC, 0x24, 0x24)
        } else {
            Color32::from_rgb(0x28, 0xA8, 0x22)
        };
        let tw = painter.layout_no_wrap(speed_val.clone(), tb_font.clone(), speed_col).size().x;
        speed_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 4.0), Vec2::new(tw + 26.0, 36.0));
        keep_rects.push(speed_rect);
        let resp = ui.interact(speed_rect, Id::unique("tb_speed"), Sense::click());
        if resp.hovered() && !matches!(popup, ToolbarPopup::Speed) {
            painter.rect_filled(speed_rect, CornerRadius::same(2), Color32::from_rgb(0xE4, 0xE6, 0xEA));
        }
        painter.text(Pos2::new(speed_rect.left() + 6.0, cy), Align2::LEFT_CENTER, speed_val, tb_font.clone(), speed_col);
        draw_down_arrow(&painter, Pos2::new(speed_rect.right() - 10.0, cy), TEXT_PRIMARY);
        if resp.clicked() {
            *popup = if matches!(popup, ToolbarPopup::Speed) { ToolbarPopup::None } else { ToolbarPopup::Speed };
        }
        x = speed_rect.right() + 4.0;
    }

    // 5. Accuracy Dropdown
    let mut acc_rect = Rect::NOTHING;
    if active_course.show_accuracy_in_toolbar {
        let acc_val = match settings.accuracy_unit {
            AccuracyUnit::AccuracyPct => format!("{}%", session.live_accuracy_pct().round() as u32),
            AccuracyUnit::ErrorsPct => format!("{}%", session.live_errors_pct().round() as u32),
            AccuracyUnit::SlowdownPct => format!("{}%", session.live_slowdown_pct().round() as u32),
        };
        let acc_col = if !session.started || session.paused {
            TEXT_PRIMARY
        } else if session.live_accuracy_pct() < (100.0 - active_course.max_error_pct) {
            Color32::from_rgb(0xDC, 0x24, 0x24)
        } else {
            Color32::from_rgb(0x28, 0xA8, 0x22)
        };
        let tw = painter.layout_no_wrap(acc_val.clone(), tb_font.clone(), acc_col).size().x;
        acc_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 4.0), Vec2::new(tw + 26.0, 36.0));
        keep_rects.push(acc_rect);
        let resp = ui.interact(acc_rect, Id::unique("tb_acc"), Sense::click());
        if resp.hovered() && !matches!(popup, ToolbarPopup::Accuracy) {
            painter.rect_filled(acc_rect, CornerRadius::same(2), Color32::from_rgb(0xE4, 0xE6, 0xEA));
        }
        painter.text(Pos2::new(acc_rect.left() + 6.0, cy), Align2::LEFT_CENTER, acc_val, tb_font.clone(), acc_col);
        draw_down_arrow(&painter, Pos2::new(acc_rect.right() - 10.0, cy), TEXT_PRIMARY);
        if resp.clicked() {
            *popup = if matches!(popup, ToolbarPopup::Accuracy) { ToolbarPopup::None } else { ToolbarPopup::Accuracy };
        }
        x = acc_rect.right() + 4.0;
    }

    // 6. Timer Dropdown
    let disp_secs = match settings.time_mode {
        TimeDisplayMode::Remaining => (active_course.duration_limit_sec as f32 - session.elapsed_sec).max(0.0),
        TimeDisplayMode::Elapsed => session.elapsed_sec,
    };
    let mins = (disp_secs as u32) / 60;
    let secs = (disp_secs as u32) % 60;
    let time_str = if active_course.duration_limit_sec >= 60 {
        format!("{}:{:02}", mins, secs)
    } else {
        format!("{:02}:{:02}", mins, secs)
    };
    let time_col = if session.paused || !session.started {
        TEXT_PRIMARY
    } else if session.active_has_error
        || session.awaiting_backspace
        || (settings.time_mode == TimeDisplayMode::Remaining && disp_secs <= 0.1)
    {
        Color32::from_rgb(0xDC, 0x24, 0x24)
    } else {
        Color32::from_rgb(0x28, 0xA8, 0x22)
    };
    let tw = painter.layout_no_wrap(time_str.clone(), tb_font.clone(), time_col).size().x;
    let time_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 4.0), Vec2::new(tw + 26.0, 36.0));
    keep_rects.push(time_rect);
    let time_resp = ui.interact(time_rect, Id::unique("tb_time"), Sense::click());
    if time_resp.hovered() && !matches!(popup, ToolbarPopup::Time) {
        painter.rect_filled(time_rect, CornerRadius::same(2), Color32::from_rgb(0xE4, 0xE6, 0xEA));
    }
    painter.text(Pos2::new(time_rect.left() + 6.0, cy), Align2::LEFT_CENTER, time_str, tb_font.clone(), time_col);
    draw_down_arrow(&painter, Pos2::new(time_rect.right() - 10.0, cy), TEXT_PRIMARY);
    if time_resp.clicked() {
        *popup = if matches!(popup, ToolbarPopup::Time) { ToolbarPopup::None } else { ToolbarPopup::Time };
    }
    x = time_rect.right() + 6.0;

    // 7. Restart curved arrow
    let restart_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 5.0), Vec2::new(34.0, 35.0));
    let restart_resp = ui
        .interact(restart_rect, Id::unique("tb_restart"), Sense::click())
        .on_hover_text(tr(lang, "Restart the lesson (F8 / Ctrl+R)", "Ulangi pelajaran (F8 / Ctrl+R)"));
    if restart_resp.hovered() {
        painter.rect_filled(restart_rect, CornerRadius::same(3), Color32::from_rgb(0xE4, 0xE6, 0xEA));
    }
    draw_restart_arrow(&painter, restart_rect.center(), Color32::from_rgb(0x7E, 0x7E, 0x7E));
    if restart_resp.clicked() {
        action = ToolbarAction::Restart;
        *popup = ToolbarPopup::None;
    }

    // ===== EXACT RAPIDTYPING 5.5 OWNER-DRAWN POPUPS (`0x14013b200..0x14013bbb0`) =====
    let mut popup_rects: Vec<Rect> = Vec::new();
    let popup_y = bar_rect.bottom() - 1.0; // Share 1px `#A0A0A0` line with toolbar bottom border!

    match popup.clone() {
        ToolbarPopup::Course => {
            let add_lbl = tr(lang, "Add more courses...", "Tambah kursus lain...");
            let max_text_w = courses
                .iter()
                .map(|c| measure_popup_text(&painter, &c.name))
                .chain(std::iter::once(measure_popup_text(&painter, add_lbl)))
                .fold(0.0_f32, f32::max);
            // Exact RapidTyping `OnMeasureItem` (`0x14013b4ea..0x14013b513`): matches Course button width (`209px`)
            let outer_w = course_rect.width().max((35.0 + max_text_w + 26.0).ceil()).max(209.0);
            let content_w = outer_w - POPUP_FRAME_PAD_X;

            let r = egui::Area::new(Id::unique("rt_course_popup"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(course_rect.left(), popup_y))
                .show(ui.ctx(), |ui| {
                    rapid_popup_frame().show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        for c in courses {
                            if menu_item_bullet(ui, &c.name, content_w, POPUP_ROW_H_LEAF, c.id == active_course.id, false, false).clicked() {
                                action = ToolbarAction::SelectCourse(c.id.clone());
                                *popup = ToolbarPopup::None;
                            }
                        }
                        if menu_item_bullet(ui, add_lbl, content_w, POPUP_ROW_H_LEAF, false, false, true).clicked() {
                            action = ToolbarAction::OpenAddCoursesDialog;
                            *popup = ToolbarPopup::None;
                        }
                    });
                })
                .response
                .rect;
            popup_rects.push(r);
        }
        ToolbarPopup::Lesson { hovered_section } => {
            let mut sections: Vec<String> = Vec::new();
            for l in &active_course.lessons {
                if !l.section.is_empty() && !sections.contains(&l.section) {
                    sections.push(l.section.clone());
                }
            }

            if sections.is_empty() {
                let max_text_w = active_course
                    .lessons
                    .iter()
                    .map(|l| measure_popup_text(&painter, &l.name))
                    .fold(0.0_f32, f32::max);
                let outer_w = (lesson_rect.width() + 26.0)
                    .max((35.0 + max_text_w + 38.0).ceil())
                    .max(200.0);
                let content_w = outer_w - POPUP_FRAME_PAD_X;

                let r = egui::Area::new(Id::unique("rt_lesson_flat_popup"))
                    .order(Order::Foreground)
                    .fixed_pos(Pos2::new(lesson_rect.left(), popup_y))
                    .show(ui.ctx(), |ui| {
                        rapid_popup_frame().show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            for l in &active_course.lessons {
                                let done = completed_ids.contains(&l.id);
                                if menu_item_bullet(ui, &l.name, content_w, POPUP_ROW_H_LEAF, l.id == active_lesson.id, done, false).clicked() {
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
                // Exact RapidTyping 5.5 Parent Section Popup (`246 x 122` px for 4 sections!)
                let max_sec_w = sections
                    .iter()
                    .map(|s| measure_popup_text(&painter, s))
                    .fold(0.0_f32, f32::max);
                let parent_outer_w = (lesson_rect.width() + 28.0)
                    .max((33.0 + max_sec_w + 36.0).ceil())
                    .max(246.0)
                    .round();
                let parent_content_w = parent_outer_w - POPUP_FRAME_PAD_X;

                let mut next_hovered = hovered_section.clone();
                let mut child_y = popup_y;

                let r1 = egui::Area::new(Id::unique("rt_lesson_sec_popup"))
                    .order(Order::Foreground)
                    .fixed_pos(Pos2::new(lesson_rect.left(), popup_y))
                    .show(ui.ctx(), |ui| {
                        rapid_popup_frame().show(ui, |ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            for sec in &sections {
                                let is_cur = active_lesson.section == *sec;
                                let is_exp = hovered_section.as_deref() == Some(sec.as_str());
                                let resp = menu_item_cascading(ui, sec, parent_content_w, POPUP_ROW_H_SECTION, is_cur, is_exp);
                                if resp.hovered() || resp.clicked() {
                                    next_hovered = Some(sec.clone());
                                    child_y = resp.rect.top() - 2.0;
                                } else if is_exp {
                                    child_y = resp.rect.top() - 2.0;
                                }
                            }
                        });
                    })
                    .response
                    .rect;
                popup_rects.push(r1);

                // Exact RapidTyping 5.5 Child Lesson Submenu (`134 x 285` px for 9 lessons!)
                // Only opens once a section is hovered or clicked (matching Image 2 & Image 3!).
                if let Some(ref open_sec) = next_hovered {
                    let sub_lessons: Vec<&Lesson> = active_course
                        .lessons
                        .iter()
                        .filter(|l| l.section == *open_sec)
                        .collect();
                    let max_sub_w = sub_lessons
                        .iter()
                        .map(|l| measure_popup_text(&painter, &l.name))
                        .fold(0.0_f32, f32::max);
                    let child_outer_w = (35.0 + max_sub_w + 38.0).ceil().max(134.0);
                    let child_content_w = child_outer_w - POPUP_FRAME_PAD_X;

                    let r2 = egui::Area::new(Id::unique("rt_lesson_sub_popup"))
                        .order(Order::Foreground)
                        .fixed_pos(Pos2::new(r1.right() - 1.0, child_y))
                        .show(ui.ctx(), |ui| {
                            rapid_popup_frame().show(ui, |ui| {
                                ui.spacing_mut().item_spacing = Vec2::ZERO;
                                for l in sub_lessons {
                                    let done = completed_ids.contains(&l.id);
                                    if menu_item_bullet(ui, &l.name, child_content_w, POPUP_ROW_H_LEAF, l.id == active_lesson.id, done, false).clicked() {
                                        action = ToolbarAction::SelectLesson(l.id.clone());
                                        *popup = ToolbarPopup::None;
                                    }
                                }
                            });
                        })
                        .response
                        .rect;
                    popup_rects.push(r2);
                }

                if matches!(popup, ToolbarPopup::Lesson { .. }) && next_hovered != hovered_section {
                    *popup = ToolbarPopup::Lesson { hovered_section: next_hovered };
                }
            }
        }
        ToolbarPopup::Speed => {
            let items = [
                (SpeedUnit::Wpm, "WPM (words/min)"),
                (SpeedUnit::NetWpm, "Net WPM"),
                (SpeedUnit::Cpm, "CPM (chars/min)"),
                (SpeedUnit::Kpm, "KPM (keystrokes/min)"),
            ];
            let max_w = items.iter().map(|(_, s)| measure_popup_text(&painter, s)).fold(0.0_f32, f32::max);
            let content_w = (35.0 + max_w + 24.0).ceil().max(176.0) - POPUP_FRAME_PAD_X;
            let r = egui::Area::new(Id::unique("rt_speed_popup"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(speed_rect.left(), popup_y))
                .show(ui.ctx(), |ui| {
                    rapid_popup_frame().show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        for (u, lbl) in items {
                            if menu_item_bullet(ui, lbl, content_w, POPUP_ROW_H_LEAF, settings.speed_unit == u, false, false).clicked() {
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
            let items = [
                (AccuracyUnit::AccuracyPct, "Accuracy (%)"),
                (AccuracyUnit::ErrorsPct, "Errors (%)"),
                (AccuracyUnit::SlowdownPct, "Slowdown (%)"),
            ];
            let max_w = items.iter().map(|(_, s)| measure_popup_text(&painter, s)).fold(0.0_f32, f32::max);
            let content_w = (35.0 + max_w + 24.0).ceil().max(154.0) - POPUP_FRAME_PAD_X;
            let r = egui::Area::new(Id::unique("rt_acc_popup"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(acc_rect.left(), popup_y))
                .show(ui.ctx(), |ui| {
                    rapid_popup_frame().show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        for (u, lbl) in items {
                            if menu_item_bullet(ui, lbl, content_w, POPUP_ROW_H_LEAF, settings.accuracy_unit == u, false, false).clicked() {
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
            let items = [
                (TimeDisplayMode::Remaining, tr(lang, "Remaining time", "Sisa waktu")),
                (TimeDisplayMode::Elapsed, tr(lang, "Elapsed time", "Waktu berjalan")),
            ];
            let max_w = items.iter().map(|(_, s)| measure_popup_text(&painter, s)).fold(0.0_f32, f32::max);
            let content_w = (35.0 + max_w + 24.0).ceil().max(158.0) - POPUP_FRAME_PAD_X;
            let r = egui::Area::new(Id::unique("rt_time_popup"))
                .order(Order::Foreground)
                .fixed_pos(Pos2::new(time_rect.left(), popup_y))
                .show(ui.ctx(), |ui| {
                    rapid_popup_frame().show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::ZERO;
                        for (m, lbl) in items {
                            if menu_item_bullet(ui, lbl, content_w, POPUP_ROW_H_LEAF, settings.time_mode == m, false, false).clicked() {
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

fn measure_popup_text(painter: &Painter, text: &str) -> f32 {
    painter
        .layout_no_wrap(text.to_string(), FontId::proportional(POPUP_FONT_SIZE), TEXT_PRIMARY)
        .size()
        .x
}

/// Exact RapidTyping 5.5 leaf menu item (`OnDrawItem` at `0x14013b6c0..0x14013bb90`):
/// - `rcItem` height = `31px`, `rcDraw` height = `28px` (3px gap at bottom)
/// - Bullet radius `3.3px` at `rcDraw.left + 14.0` (`17px` from popup border)
/// - Text `Segoe UI 15px` at `rcDraw.left + 32.0` (`35px` from popup border)
/// - Optional 6-vertex green checkmark (`0x140140360`) on right (`size = rcDraw.height - 4.0`)
fn menu_item_bullet(
    ui: &mut Ui,
    label: &str,
    content_w: f32,
    row_h: f32,
    selected: bool,
    checkmark: bool,
    top_separator: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(content_w, row_h), Sense::click());
    if top_separator {
        draw_rapid_top_separator(ui.painter(), rect);
    }
    let draw_rect = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - POPUP_BOTTOM_GAP));
    let hovered = resp.hovered();
    if hovered {
        ui.painter().rect_filled(draw_rect, CornerRadius::ZERO, MENU_HOVER_BLUE);
    }
    let fg = if hovered { Color32::WHITE } else { TEXT_PRIMARY };
    let cy = draw_rect.center().y;
    if selected {
        ui.painter().circle_filled(Pos2::new(draw_rect.left() + 14.0, cy), 3.3, fg);
    }
    ui.painter().text(
        Pos2::new(draw_rect.left() + 32.0, cy),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(POPUP_FONT_SIZE),
        fg,
    );
    if checkmark {
        let chk_size = draw_rect.height() - 4.0; // exact `0x14013b9cb` (`rcDraw.h - 4.0 = 24.0`)
        let chk_x = draw_rect.right() - draw_rect.height() + 3.0;
        let chk_y = draw_rect.top() + 5.0; // vertically centered [0..25]*s inside 28px draw_rect
        let chk_col = if hovered { Color32::from_rgb(0xB8, 0xFF, 0xA8) } else { RAPID_GREEN };
        draw_rapid_checkmark(ui.painter(), Pos2::new(chk_x, chk_y), chk_size, chk_col);
    }
    resp
}

/// Exact RapidTyping 5.5 cascading section item (`29px` row -> `26px` blue hover bar + `3px` gap,
/// bullet at `16px` from border, text at `33px` from border, crisp right triangle `▸`).
fn menu_item_cascading(
    ui: &mut Ui,
    label: &str,
    content_w: f32,
    row_h: f32,
    is_current: bool,
    is_expanded: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(content_w, row_h), Sense::click());
    let draw_rect = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - POPUP_BOTTOM_GAP));
    let highlighted = is_expanded || resp.hovered();
    if highlighted {
        ui.painter().rect_filled(draw_rect, CornerRadius::ZERO, MENU_HOVER_BLUE);
    }
    let fg = if highlighted { Color32::WHITE } else { TEXT_PRIMARY };
    let cy = draw_rect.center().y;
    if is_current {
        ui.painter().circle_filled(Pos2::new(draw_rect.left() + 13.0, cy), 3.3, fg);
    }
    ui.painter().text(
        Pos2::new(draw_rect.left() + 30.0, cy),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(POPUP_FONT_SIZE),
        fg,
    );
    let ax = draw_rect.right() - 8.5;
    ui.painter().add(Shape::convex_polygon(
        vec![
            Pos2::new(ax - 2.0, cy - 4.0),
            Pos2::new(ax + 2.5, cy),
            Pos2::new(ax - 2.0, cy + 4.0),
        ],
        fg,
        Stroke::NONE,
    ));
    resp
}

fn draw_notebook_icon(p: &Painter, c: Pos2) {
    let col = Color32::from_rgb(0x82, 0x82, 0x82);
    let body = Rect::from_center_size(Pos2::new(c.x + 1.0, c.y), Vec2::new(20.0, 24.0));
    p.rect_filled(body, CornerRadius::same(2), col);
    p.rect_filled(
        Rect::from_min_size(Pos2::new(body.left() + 6.0, body.top() + 4.0), Vec2::new(9.5, 6.5)),
        CornerRadius::same(1),
        Color32::WHITE,
    );
    p.line_segment(
        [
            Pos2::new(body.left() + 8.0, body.top() + 7.2),
            Pos2::new(body.left() + 13.5, body.top() + 7.2),
        ],
        Stroke::new(1.4, col),
    );
    for dy in [-7.5, -2.5, 2.5, 7.5] {
        p.circle_filled(Pos2::new(body.left() - 0.8, c.y + dy), 1.9, Color32::from_rgb(0x66, 0x66, 0x66));
    }
}

fn draw_doc_icon(p: &Painter, c: Pos2) {
    let col = Color32::from_rgb(0x82, 0x82, 0x82);
    let r = Rect::from_center_size(c, Vec2::new(18.0, 23.0));
    p.rect_stroke(r, CornerRadius::same(2), Stroke::new(2.0, col), StrokeKind::Inside);
    p.line_segment(
        [Pos2::new(r.right() - 6.0, r.top() + 1.0), Pos2::new(r.right() - 1.0, r.top() + 6.0)],
        Stroke::new(2.0, col),
    );
}

fn draw_down_arrow(p: &Painter, c: Pos2, col: Color32) {
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(c.x - 5.0, c.y - 2.0),
            Pos2::new(c.x + 5.0, c.y - 2.0),
            Pos2::new(c.x, c.y + 3.5),
        ],
        col,
        Stroke::NONE,
    ));
}

fn draw_restart_arrow(p: &Painter, c: Pos2, col: Color32) {
    let pts = vec![
        Pos2::new(c.x - 5.5, c.y - 2.0),
        Pos2::new(c.x, c.y - 5.5),
        Pos2::new(c.x + 6.5, c.y - 3.5),
        Pos2::new(c.x + 9.0, c.y + 1.5),
        Pos2::new(c.x + 7.5, c.y + 6.5),
    ];
    p.add(Shape::Path(PathShape::line(pts, Stroke::new(2.8, col))));
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(c.x - 9.5, c.y + 1.5),
            Pos2::new(c.x - 5.5, c.y - 7.0),
            Pos2::new(c.x - 1.5, c.y + 1.0),
        ],
        col,
        Stroke::NONE,
    ));
}
