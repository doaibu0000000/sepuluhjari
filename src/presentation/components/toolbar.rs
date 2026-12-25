use crate::data::i18n::tr;
use crate::domain::course::{Course, CourseLevel, Lesson};
use crate::domain::profile::{AccuracyUnit, AppSettings, SpeedUnit, TimeDisplayMode};
use crate::domain::typing_engine::TypingSession;
use crate::presentation::theme::{
    MENU_HOVER_BLUE, RAPID_GREEN, TEXT_PRIMARY, TOOLBAR_BG, TOOLBAR_BORDER, draw_rapid_checkmark,
    draw_rapid_top_separator, rapid_popup_frame,
};
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Mesh, Order, Painter, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2, epaint::Vertex,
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
const POPUP_ROW_H_LEAF: f32 = 31.0; // Exact `0x14013b4c5` (28px draw + 3px bottom gap)
const POPUP_ROW_H_SECTION: f32 = 29.0; // Exact Lesson section rows (26px draw + 3px bottom gap)
const POPUP_BOTTOM_GAP: f32 = 3.0; // Exact `0x14013b756`
const POPUP_FRAME_PAD_X: f32 = 6.0; // `inner_margin` (2+2) + 1px outer border stroke (1+1)

const ICON_GRAY_ACTIVE: Color32 = Color32::from_rgb(0x88, 0x88, 0x88); // Exact `Image_45x45.png` fill
const ICON_GRAY_DISABLED: Color32 = Color32::from_rgb(0xB4, 0xB4, 0xB4); // Exact `Image_45x45.png` disabled fill
const TIMER_RED: Color32 = Color32::from_rgb(0xFA, 0x23, 0x23); // Exact sampled RGB from RapidTyping toolbar
const HOVER_FILL: Color32 = Color32::from_rgb(0xE5, 0xE5, 0xE5);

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

    // Exact RapidTyping 5.5 toolbar height = 46px (`#F0F0F0` fill + 1px `#A0A0A0` bottom border)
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
    let cy = bar_rect.top() + 22.0; // Exact vertical optical center matching `media_1798165496508_0623ef9c.png`
    let mut keep_rects: Vec<Rect> = Vec::new();
    let tb_font = FontId::proportional(POPUP_FONT_SIZE);
    let any_popup_open = !matches!(popup, ToolbarPopup::None);

    // 1. Course Dropdown (`x=0..209` for `EN 1. Introduction`, exact 3-ring Notebook icon + 2-line label!)
    let course_tw = painter
        .layout_no_wrap(active_course.name.clone(), tb_font.clone(), TEXT_PRIMARY)
        .size()
        .x;
    let course_w = (53.0 + course_tw + 36.0).max(209.0).round();
    let course_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top()), Vec2::new(course_w, 45.0));
    keep_rects.push(course_rect);
    let course_open = matches!(popup, ToolbarPopup::Course);
    let course_resp = ui
        .interact(course_rect, Id::unique("tb_course_btn"), Sense::click())
        .on_hover_text(tr(lang, "Select course", "Pilih kursus"));
    if !any_popup_open && course_resp.hovered() {
        painter.rect_filled(course_rect, CornerRadius::ZERO, HOVER_FILL);
    }
    draw_notebook_icon(&painter, Pos2::new(course_rect.left() + 7.0, cy - 15.0));
    painter.text(
        Pos2::new(course_rect.left() + 53.0, cy),
        Align2::LEFT_CENTER,
        &active_course.name,
        tb_font.clone(),
        TEXT_PRIMARY,
    );
    draw_down_arrow(&painter, Pos2::new(course_rect.left() + 53.0 + course_tw + 14.0, cy + 0.5), TEXT_PRIMARY);
    if course_resp.clicked() {
        *popup = if course_open { ToolbarPopup::None } else { ToolbarPopup::Course };
    }
    x = course_rect.right();

    // 2. Lesson Dropdown (`doc` 22x28 solid folded corner + 18px gap + label + 10px + `▾`!)
    let lesson_label = active_lesson.display_label();
    let lesson_tw = painter
        .layout_no_wrap(lesson_label.clone(), tb_font.clone(), TEXT_PRIMARY)
        .size()
        .x;
    let lesson_w = (50.0 + lesson_tw + 36.0).max(210.0).round();
    let lesson_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top()), Vec2::new(lesson_w, 45.0));
    keep_rects.push(lesson_rect);
    let lesson_open = matches!(popup, ToolbarPopup::Lesson { .. });
    let lesson_resp = ui
        .interact(lesson_rect, Id::unique("tb_lesson_btn"), Sense::click())
        .on_hover_text(tr(lang, "Select lesson", "Pilih pelajaran"));
    if !any_popup_open && lesson_resp.hovered() {
        painter.rect_filled(lesson_rect, CornerRadius::ZERO, HOVER_FILL);
    }
    draw_doc_icon(&painter, Pos2::new(lesson_rect.left() + 10.0, cy - 14.0));
    painter.text(
        Pos2::new(lesson_rect.left() + 50.0, cy),
        Align2::LEFT_CENTER,
        &lesson_label,
        tb_font.clone(),
        TEXT_PRIMARY,
    );
    draw_down_arrow(&painter, Pos2::new(lesson_rect.left() + 50.0 + lesson_tw + 14.0, cy + 0.5), TEXT_PRIMARY);
    if lesson_resp.clicked() {
        *popup = if lesson_open {
            ToolbarPopup::None
        } else {
            ToolbarPopup::Lesson { hovered_section: None }
        };
    }
    x = lesson_rect.right();

    // Vertical divider bar (`1px #A0A0A0`, height `32px`, `y = top+7 .. bottom-7`)
    let div_x = x + 4.0;
    painter.line_segment(
        [Pos2::new(div_x, bar_rect.top() + 7.0), Pos2::new(div_x, bar_rect.bottom() - 7.0)],
        Stroke::new(1.0, TOOLBAR_BORDER),
    );
    x = div_x + 12.0;

    // 3. Play / Pause button (`1204 Start the lesson` / `1205 Pause the lesson`)
    let show_pause_bars = session.started && !session.paused;
    let play_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 3.0), Vec2::new(34.0, 39.0));
    let play_tip = if show_pause_bars {
        tr(lang, "Pause the lesson (F5)", "Jeda pelajaran (F5)")
    } else {
        tr(lang, "Start the lesson (F5)", "Mulai pelajaran (F5)")
    };
    let play_resp = ui
        .interact(play_rect, Id::unique("tb_play_pause"), Sense::click())
        .on_hover_text(play_tip);
    if !any_popup_open && play_resp.hovered() {
        painter.rect_filled(play_rect, CornerRadius::ZERO, HOVER_FILL);
    }
    let pc = Pos2::new(play_rect.center().x, cy + 1.5);
    if show_pause_bars {
        // Exact `Image_45x45.png` Pause (`12.5 x 19` px: two `4.5px` bars with `3.5px` gap!)
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(pc.x - 6.25, pc.y - 9.5), Vec2::new(4.5, 19.0)),
            CornerRadius::ZERO,
            ICON_GRAY_ACTIVE,
        );
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(pc.x + 1.75, pc.y - 9.5), Vec2::new(4.5, 19.0)),
            CornerRadius::ZERO,
            ICON_GRAY_ACTIVE,
        );
    } else {
        // Exact `Image_45x45.png` Play (`13 x 19` px triangle!)
        painter.add(Shape::convex_polygon(
            vec![
                Pos2::new(pc.x - 5.5, pc.y - 9.5),
                Pos2::new(pc.x + 7.5, pc.y),
                Pos2::new(pc.x - 5.5, pc.y + 9.5),
            ],
            ICON_GRAY_ACTIVE,
            Stroke::NONE,
        ));
    }
    if play_resp.clicked() {
        action = ToolbarAction::TogglePause;
        *popup = ToolbarPopup::None;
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
        } else if session.live_wpm() < active_course.goal_wpm as f32 && session.elapsed_sec > 2.0 {
            TIMER_RED
        } else {
            RAPID_GREEN
        };
        let tw = painter.layout_no_wrap(speed_val.clone(), tb_font.clone(), speed_col).size().x;
        speed_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 3.0), Vec2::new(tw + 30.0, 39.0));
        keep_rects.push(speed_rect);
        let resp = ui
            .interact(speed_rect, Id::unique("tb_speed"), Sense::click())
            .on_hover_text(tr(lang, "Current speed", "Kecepatan saat ini"));
        if !any_popup_open && resp.hovered() {
            painter.rect_filled(speed_rect, CornerRadius::ZERO, HOVER_FILL);
        }
        painter.text(Pos2::new(speed_rect.left() + 6.0, cy), Align2::LEFT_CENTER, speed_val, tb_font.clone(), speed_col);
        draw_down_arrow(&painter, Pos2::new(speed_rect.right() - 10.0, cy + 0.5), TEXT_PRIMARY);
        if resp.clicked() {
            *popup = if matches!(popup, ToolbarPopup::Speed) { ToolbarPopup::None } else { ToolbarPopup::Speed };
        }
        x = speed_rect.right() + 4.0;
    }

    // 5. Accuracy Dropdown (Beginner..Testing)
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
            TIMER_RED
        } else {
            RAPID_GREEN
        };
        let tw = painter.layout_no_wrap(acc_val.clone(), tb_font.clone(), acc_col).size().x;
        acc_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 3.0), Vec2::new(tw + 30.0, 39.0));
        keep_rects.push(acc_rect);
        let resp = ui
            .interact(acc_rect, Id::unique("tb_acc"), Sense::click())
            .on_hover_text(tr(lang, "Current accuracy", "Akurasi saat ini"));
        if !any_popup_open && resp.hovered() {
            painter.rect_filled(acc_rect, CornerRadius::ZERO, HOVER_FILL);
        }
        painter.text(Pos2::new(acc_rect.left() + 6.0, cy), Align2::LEFT_CENTER, acc_val, tb_font.clone(), acc_col);
        draw_down_arrow(&painter, Pos2::new(acc_rect.right() - 10.0, cy + 0.5), TEXT_PRIMARY);
        if resp.clicked() {
            *popup = if matches!(popup, ToolbarPopup::Accuracy) { ToolbarPopup::None } else { ToolbarPopup::Accuracy };
        }
        x = acc_rect.right() + 4.0;
    }

    // 6. Timer Dropdown (`0x140026bb0..0x140026d15` exact Remaining / Elapsed formula & `0x140161600` negative formatting!)
    let target_total_sec: i32 = if active_course.level == CourseLevel::Testing {
        active_course.duration_limit_sec as i32
    } else {
        let lesson_chars = active_lesson.text.chars().count().max(1) as f32;
        let goal_cpm = (active_course.goal_wpm as f32 * 5.0).max(1.0);
        ((lesson_chars * 60.0) / goal_cpm) as i32
    };
    let elapsed_i = session.elapsed_sec.floor() as i32;
    let signed_sec: i32 = match settings.time_mode {
        TimeDisplayMode::Remaining => target_total_sec - elapsed_i,
        TimeDisplayMode::Elapsed => elapsed_i,
    };
    let time_str = format_rapid_time(signed_sec);

    // Exact RapidTyping timer color rules (`0x140026890..0x14002692b`):
    // - Idle or Paused -> `#000000`
    // - Running + (error | awaiting backspace | overtime < 0 | pace slower than course goal) -> `#FA2323`
    // - Running + clean on-pace -> `#26B200`
    let pace_behind = session.elapsed_sec > 1.5
        && session.live_net_wpm() < active_course.goal_wpm as f32;
    let time_col = if !session.started || session.paused {
        TEXT_PRIMARY
    } else if session.active_has_error
        || session.awaiting_backspace
        || (settings.time_mode == TimeDisplayMode::Remaining && signed_sec < 0)
        || pace_behind
    {
        TIMER_RED
    } else {
        RAPID_GREEN
    };
    let tw = painter.layout_no_wrap(time_str.clone(), tb_font.clone(), time_col).size().x;
    let time_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 3.0), Vec2::new(tw + 32.0, 39.0));
    keep_rects.push(time_rect);
    let time_resp = ui
        .interact(time_rect, Id::unique("tb_time"), Sense::click())
        .on_hover_text(tr(lang, "Current lesson time", "Waktu pelajaran saat ini"));
    if !any_popup_open && time_resp.hovered() {
        painter.rect_filled(time_rect, CornerRadius::ZERO, HOVER_FILL);
    }
    painter.text(Pos2::new(time_rect.left() + 8.0, cy), Align2::LEFT_CENTER, time_str, tb_font.clone(), time_col);
    draw_down_arrow(&painter, Pos2::new(time_rect.right() - 10.0, cy + 0.5), TEXT_PRIMARY);
    if time_resp.clicked() {
        *popup = if matches!(popup, ToolbarPopup::Time) { ToolbarPopup::None } else { ToolbarPopup::Time };
    }
    x = time_rect.right() + 10.0;

    // 7. Restart curved arrow (`1209 Restart the lesson`, exact `Image_45x45.png` `25x13` filled mesh + disabled state!)
    let restart_enabled = session.started || session.cursor > 0 || session.elapsed_sec > 0.0;
    let restart_rect = Rect::from_min_size(Pos2::new(x, bar_rect.top() + 3.0), Vec2::new(40.0, 39.0));
    let restart_resp = ui
        .interact(
            restart_rect,
            Id::unique("tb_restart"),
            if restart_enabled { Sense::click() } else { Sense::hover() },
        )
        .on_hover_text(tr(lang, "Restart the lesson (F8 / Ctrl+R)", "Ulangi pelajaran (F8 / Ctrl+R)"));
    if restart_enabled && !any_popup_open && restart_resp.hovered() {
        painter.rect_filled(restart_rect, CornerRadius::ZERO, HOVER_FILL);
    }
    let arrow_col = if restart_enabled { ICON_GRAY_ACTIVE } else { ICON_GRAY_DISABLED };
    draw_restart_arrow(
        &painter,
        Pos2::new(restart_rect.center().x - 12.5, cy - 5.5),
        arrow_col,
    );
    if restart_enabled && restart_resp.clicked() {
        action = ToolbarAction::Restart;
        *popup = ToolbarPopup::None;
    }

    // ===== EXACT RAPIDTYPING 5.5 OWNER-DRAWN POPUPS (`0x14013b200..0x14013bbb0`) =====
    let mut popup_rects: Vec<Rect> = Vec::new();
    let popup_y = bar_rect.bottom() - 1.0;

    match popup.clone() {
        ToolbarPopup::Course => {
            let add_lbl = tr(lang, "Add more courses...", "Tambah kursus lain...");
            let max_text_w = courses
                .iter()
                .map(|c| measure_popup_text(&painter, &c.name))
                .chain(std::iter::once(measure_popup_text(&painter, add_lbl)))
                .fold(0.0_f32, f32::max);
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

/// Exact RapidTyping 5.5 `FormatTime` (`0x140161600`):
/// supports negative overtime (`-00:05`), `00:ss` under 1 min, `m:ss` at >= 1 min.
fn format_rapid_time(signed_sec: i32) -> String {
    let neg = signed_sec < 0;
    let abs_s = signed_sec.unsigned_abs();
    let mins = abs_s / 60;
    let secs = abs_s % 60;
    if neg {
        if mins > 0 {
            format!("-{mins}:{secs:02}")
        } else {
            format!("-00:{secs:02}")
        }
    } else if mins > 0 {
        format!("{mins}:{secs:02}")
    } else {
        format!("00:{secs:02}")
    }
}

fn measure_popup_text(painter: &Painter, text: &str) -> f32 {
    painter
        .layout_no_wrap(text.to_string(), FontId::proportional(POPUP_FONT_SIZE), TEXT_PRIMARY)
        .size()
        .x
}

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
        let chk_size = draw_rect.height() - 4.0;
        let chk_x = draw_rect.right() - draw_rect.height() + 3.0;
        let chk_y = draw_rect.top() + 5.0;
        let chk_col = if hovered { Color32::from_rgb(0xB8, 0xFF, 0xA8) } else { RAPID_GREEN };
        draw_rapid_checkmark(ui.painter(), Pos2::new(chk_x, chk_y), chk_size, chk_col);
    }
    resp
}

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

/// Exact RapidTyping 5.5 `Image_45x45.png` (col=0, row=1) Notebook Icon (`29 x 30` px):
/// rounded `#888888` cover, 3 oval spiral rings with `#F0F0F0` halo cutout on spine,
/// and white label card on top-right containing 2 horizontal `#888888` lines.
fn draw_notebook_icon(p: &Painter, tl: Pos2) {
    let body = Rect::from_min_size(Pos2::new(tl.x + 3.0, tl.y), Vec2::new(26.0, 30.0));
    p.rect_filled(body, CornerRadius::same(2), ICON_GRAY_ACTIVE);

    // White label card with 2 gray text lines
    let card = Rect::from_min_size(Pos2::new(body.left() + 8.0, body.top() + 5.0), Vec2::new(13.0, 10.5));
    p.rect_filled(card, CornerRadius::same(1), Color32::WHITE);
    p.rect_filled(
        Rect::from_min_size(Pos2::new(card.left() + 2.5, card.top() + 2.2), Vec2::new(8.0, 2.2)),
        CornerRadius::ZERO,
        ICON_GRAY_ACTIVE,
    );
    p.rect_filled(
        Rect::from_min_size(Pos2::new(card.left() + 2.5, card.top() + 6.2), Vec2::new(8.0, 2.2)),
        CornerRadius::ZERO,
        ICON_GRAY_ACTIVE,
    );

    // 3 spiral binder rings (white/toolbar halo cutout + gray oval center pill!)
    for &ry in &[tl.y + 5.0, tl.y + 15.0, tl.y + 25.0] {
        let halo = Rect::from_center_size(Pos2::new(tl.x + 3.5, ry), Vec2::new(9.5, 6.4));
        p.rect_filled(halo, CornerRadius::same(3), TOOLBAR_BG);
        let ring = Rect::from_center_size(Pos2::new(tl.x + 3.5, ry), Vec2::new(7.2, 3.8));
        p.rect_filled(ring, CornerRadius::same(2), ICON_GRAY_ACTIVE);
    }
}

/// Exact RapidTyping 5.5 `Image_45x45.png` (col=4, row=1) Document Icon (`22 x 28` px):
/// thick `2.6px` `#888888` rounded outline + solid filled folded top-right corner triangle!
fn draw_doc_icon(p: &Painter, tl: Pos2) {
    let r = Rect::from_min_size(tl, Vec2::new(22.0, 28.0));
    let fold = 8.5_f32;
    p.rect_stroke(r, CornerRadius::same(3), Stroke::new(2.6, ICON_GRAY_ACTIVE), StrokeKind::Inside);
    // Erase top-right corner outside diagonal with toolbar background
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(r.right() - fold + 1.0, r.top() - 0.5),
            Pos2::new(r.right() + 0.5, r.top() - 0.5),
            Pos2::new(r.right() + 0.5, r.top() + fold - 1.0),
        ],
        TOOLBAR_BG,
        Stroke::NONE,
    ));
    // Solid filled `#888888` folded page triangle!
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(r.right() - fold, r.top() + 0.5),
            Pos2::new(r.right() - 0.5, r.top() + fold),
            Pos2::new(r.right() - fold, r.top() + fold),
        ],
        ICON_GRAY_ACTIVE,
        Stroke::NONE,
    ));
}

/// Exact RapidTyping 5.5 crisp black `12 x 5.5` px dropdown triangle (`x=[183..195], y=[22..28]`).
fn draw_down_arrow(p: &Painter, c: Pos2, col: Color32) {
    p.add(Shape::convex_polygon(
        vec![
            Pos2::new(c.x - 5.8, c.y - 2.6),
            Pos2::new(c.x + 5.8, c.y - 2.6),
            Pos2::new(c.x, c.y + 3.2),
        ],
        col,
        Stroke::NONE,
    ));
}

/// Exact RapidTyping 5.5 `Image_45x45.png` (col=2/3, row=2) Solid Curved Undo/Restart Arrow (`25 x 13` px):
/// smooth tapered arch quad-strip + crisp left-pointing arrowhead triangle rendered via GPU Mesh.
fn draw_restart_arrow(p: &Painter, tl: Pos2, col: Color32) {
    let pt = |x: f32, y: f32| Pos2::new(tl.x + x, tl.y + y);

    // 1. Solid left-pointing triangular arrowhead
    p.add(Shape::convex_polygon(
        vec![pt(5.2, 0.2), pt(0.2, 10.6), pt(11.6, 12.2)],
        col,
        Stroke::NONE,
    ));

    // 2. Smooth tapered curved arch tail (exact silhouette traced from Image_45x45.png!)
    let upper = [
        pt(6.2, 3.3),
        pt(9.2, 2.2),
        pt(12.5, 1.3),
        pt(15.8, 1.1),
        pt(18.8, 1.6),
        pt(21.4, 2.8),
        pt(23.4, 4.9),
        pt(24.5, 7.6),
        pt(24.8, 10.6),
    ];
    let lower = [
        pt(7.2, 8.6),
        pt(10.0, 6.8),
        pt(12.8, 5.7),
        pt(15.6, 5.3),
        pt(18.2, 5.5),
        pt(20.5, 6.3),
        pt(22.4, 7.6),
        pt(23.8, 9.2),
        pt(24.8, 10.6),
    ];
    let mut mesh = Mesh::default();
    for i in 0..upper.len() {
        mesh.vertices.push(Vertex { pos: upper[i], uv: egui::epaint::WHITE_UV, color: col });
        mesh.vertices.push(Vertex { pos: lower[i], uv: egui::epaint::WHITE_UV, color: col });
    }
    for i in 0..(upper.len() as u32 - 1) {
        let a = i * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    p.add(Shape::mesh(mesh));
}
