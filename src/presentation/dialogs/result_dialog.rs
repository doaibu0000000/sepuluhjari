use crate::data::i18n::tr;
use crate::domain::course::Course;
use crate::domain::metrics::LessonResult;
use crate::domain::profile::{AccuracyUnit, AppSettings, SpeedUnit};
use crate::presentation::theme::{
    MENU_HOVER_BLUE, RAPID_GREEN, TEXT_PRIMARY, blend_color, rapid_popup_frame,
};
use egui::{
    Align2, Color32, CornerRadius, FontId, Id, Mesh, Order, Painter, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Ui, Vec2, epaint::Vertex,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultTab {
    NextStep,
    Detailed,
    Errors,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultBarPopup {
    None,
    Overall,
    Speed,
    Accuracy,
    Slowdown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultAction {
    None,
    TryAgain,
    GoOn,
    ViewStatistics,
    SettingsChanged,
}

/// Exact RapidTyping 5.5 Full-Window Results Screen (`LessonResultWnd`, ID `12051` in
/// `Themes\Layout\Default\1-1.xml`, `RatingBar` at `0x1401484b0..0x140149640`, and
/// `Awards\Default\1-1\1001.png` 5-star growing crescent arc).
#[allow(clippy::too_many_arguments)]
pub fn show_result_view(
    ui: &mut Ui,
    result: &LessonResult,
    course: &Course,
    has_next: bool,
    accent: [u8; 3],
    settings: &mut AppSettings,
    active_tab: &mut ResultTab,
    go_next_selected: &mut bool,
    bar_popup: &mut ResultBarPopup,
    app_icon: Option<&egui::TextureHandle>,
) -> ResultAction {
    let mut action = ResultAction::None;
    let lang = settings.language;
    let frame_col = Color32::from_rgb(accent[0], accent[1], accent[2]);

    // 1. Bottom Dark `#333333` Action Bar with Centered Flat `Go on` Button (`0x1400646a0`)
    egui::Panel::bottom("rt_result_bottom_bar")
        .exact_size(52.0)
        .frame(egui::Frame::NONE.fill(frame_col))
        .show(ui, |ui| {
            let bar_r = ui.max_rect();
            let btn_size = Vec2::new(185.0, 34.0);
            let btn_rect = Rect::from_center_size(
                Pos2::new(bar_r.center().x, bar_r.top() + 24.0),
                btn_size,
            );
            let resp = ui.interact(btn_rect, Id::unique("rt_res_go_on_btn"), Sense::click());
            let fill = if resp.is_pointer_button_down_on() {
                Color32::from_rgb(
                    accent[0].saturating_add(0x10),
                    accent[1].saturating_add(0x10),
                    accent[2].saturating_add(0x10),
                )
            } else if resp.hovered() {
                Color32::from_rgb(
                    accent[0].saturating_add(0x1A),
                    accent[1].saturating_add(0x1A),
                    accent[2].saturating_add(0x1A),
                )
            } else {
                frame_col
            };
            let p = ui.painter();
            p.rect_filled(btn_rect, CornerRadius::ZERO, fill);
            p.rect_stroke(
                btn_rect,
                CornerRadius::ZERO,
                Stroke::new(1.0, Color32::from_rgb(0x8C, 0x8C, 0x8C)),
                StrokeKind::Inside,
            );
            p.text(
                btn_rect.center(),
                Align2::CENTER_CENTER,
                tr(lang, "Go on", "Lanjutkan"),
                FontId::proportional(14.5),
                Color32::WHITE,
            );
            if resp.clicked() {
                action = if *go_next_selected && has_next {
                    ResultAction::GoOn
                } else {
                    ResultAction::TryAgain
                };
            }
        });

    // 2. Pure White `#FFFFFF` Main Results Surface (Top 4 Bars + Award Emblem + Tabbed Pane)
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(Color32::WHITE))
        .show(ui, |ui| {
            let full = ui.max_rect();
            let mut keep_rects: Vec<Rect> = Vec::new();
            let mut arrow_rects: [(ResultBarPopup, Rect); 4] = [
                (ResultBarPopup::Overall, Rect::NOTHING),
                (ResultBarPopup::Speed, Rect::NOTHING),
                (ResultBarPopup::Accuracy, Rect::NOTHING),
                (ResultBarPopup::Slowdown, Rect::NOTHING),
            ];

            // --- TOP SUMMARY SECTION (`height = 289px` above the tab strip) ---
            let summary_h = 289.0_f32;
            let summary_rect = Rect::from_min_size(full.min, Vec2::new(full.width(), summary_h));
            ui.allocate_rect(summary_rect, Sense::hover());
            let painter = ui.painter_at(summary_rect);

            // Award Emblem (`128 x 128`, positioned at right side alongside Bars 2..4)
            let award_size = 128.0_f32;
            let award_right = (summary_rect.right() - 44.0).max(summary_rect.left() + 420.0);
            let award_rect = Rect::from_min_size(
                Pos2::new(award_right - award_size, summary_rect.top() + 123.0),
                Vec2::splat(award_size),
            );
            draw_rapid_award_emblem(&painter, award_rect, result.overall_pct, app_icon);

            // BAR 1: Overall rating (full width, 10px thick pill gradient bar)
            let bar1_l = summary_rect.left() + 48.0;
            let bar1_r = (summary_rect.right() - 40.0).max(bar1_l + 200.0);
            let bar1_y = summary_rect.top() + 39.0;
            let overall_t = (result.overall_pct / 100.0).clamp(0.0, 1.0);
            let overall_title = format!(
                "{} {:.0}%",
                tr(lang, "Overall rating", "Nilai keseluruhan"),
                result.overall_pct.round()
            );
            let overall_ticks: &[(f32, &str, Align2)] = &[
                (0.0, tr(lang, "Could be better", "Perlu latihan"), Align2::LEFT_TOP),
                (1.0 / 3.0, tr(lang, "OK", "Cukup"), Align2::CENTER_TOP),
                (2.0 / 3.0, tr(lang, "Good", "Bagus"), Align2::CENTER_TOP),
                (1.0, tr(lang, "Excellent", "Luar biasa"), Align2::RIGHT_TOP),
            ];
            let arr1 = draw_rating_bar(
                ui,
                &painter,
                bar1_l,
                bar1_r,
                bar1_y,
                10.0,
                overall_t,
                &overall_title,
                false,
                overall_ticks,
                "rt_res_arr_overall",
            );
            keep_rects.push(arr1);
            arrow_rects[0] = (ResultBarPopup::Overall, arr1);
            if ui.interact(arr1, Id::unique("rt_res_btn_overall"), Sense::click()).clicked() {
                *bar_popup = if *bar_popup == ResultBarPopup::Overall {
                    ResultBarPopup::None
                } else {
                    ResultBarPopup::Overall
                };
            }

            // BARS 2, 3, 4: Speed, Accuracy, Slowdown (`5px` thin bars to the left of Award emblem)
            let sub_l = summary_rect.left() + 72.0;
            let sub_r = (award_rect.left() - 82.0).max(sub_l + 220.0);

            // BAR 2: Speed (`dy = 116px`)
            let (speed_val, speed_unit_lbl, goal_speed_disp) = match settings.speed_unit {
                SpeedUnit::Wpm => (result.wpm, "WPM", course.goal_wpm as f32),
                SpeedUnit::NetWpm => (result.net_wpm, "NWPM", course.goal_wpm as f32),
                SpeedUnit::Cpm => (result.cpm, "CPM", (course.goal_wpm * 5) as f32),
                SpeedUnit::Kpm => (result.kpm, "KPM", (course.goal_wpm * 5) as f32),
            };
            let goal_t_speed = 0.72_f32;
            let speed_t = if goal_speed_disp <= 0.1 {
                1.0
            } else if speed_val <= goal_speed_disp {
                (speed_val / goal_speed_disp) * goal_t_speed
            } else {
                goal_t_speed + ((speed_val - goal_speed_disp) / (goal_speed_disp * 0.6).max(5.0)) * (1.0 - goal_t_speed)
            }
            .clamp(0.0, 1.0);
            let speed_title = format!(
                "{} {:.0} {}",
                tr(lang, "Speed", "Kecepatan"),
                speed_val.round(),
                speed_unit_lbl
            );
            let speed_goal_str = format!("{:.0} {}", goal_speed_disp.round(), speed_unit_lbl);
            let speed_ticks = [(goal_t_speed, speed_goal_str.as_str(), Align2::CENTER_TOP)];
            let arr2 = draw_rating_bar(
                ui,
                &painter,
                sub_l,
                sub_r,
                summary_rect.top() + 116.0,
                5.0,
                speed_t,
                &speed_title,
                false,
                &speed_ticks,
                "rt_res_arr_speed",
            );
            keep_rects.push(arr2);
            arrow_rects[1] = (ResultBarPopup::Speed, arr2);
            if ui.interact(arr2, Id::unique("rt_res_btn_speed"), Sense::click()).clicked() {
                *bar_popup = if *bar_popup == ResultBarPopup::Speed {
                    ResultBarPopup::None
                } else {
                    ResultBarPopup::Speed
                };
            }

            // BAR 3: Accuracy (`dy = 179px`, with `•••` red dots on left!)
            let goal_t_acc = 0.74_f32;
            let (acc_title, acc_t, acc_goal_str) = match settings.accuracy_unit {
                AccuracyUnit::ErrorsPct => {
                    let t = if result.errors_pct <= course.max_error_pct {
                        goal_t_acc + (1.0 - result.errors_pct / course.max_error_pct.max(0.5)) * (1.0 - goal_t_acc)
                    } else {
                        ((1.0 - (result.errors_pct - course.max_error_pct) / 25.0) * goal_t_acc).max(0.0)
                    };
                    (
                        format!("{} {:.0}% {}", tr(lang, "Errors", "Kesalahan"), result.errors_pct.round(), tr(lang, "words", "kata")),
                        t.clamp(0.0, 1.0),
                        format!("{:.0}%", course.max_error_pct.round()),
                    )
                }
                _ => {
                    let min_acc = (100.0 - course.max_error_pct).clamp(50.0, 99.5);
                    let t = if result.accuracy_pct >= min_acc {
                        goal_t_acc + ((result.accuracy_pct - min_acc) / (100.0 - min_acc).max(0.5)) * (1.0 - goal_t_acc)
                    } else {
                        ((result.accuracy_pct - (min_acc - 25.0)) / 25.0 * goal_t_acc).max(0.0)
                    };
                    (
                        format!("{} {:.0}% {}", tr(lang, "Accuracy", "Akurasi"), result.accuracy_pct.round(), tr(lang, "words", "kata")),
                        t.clamp(0.0, 1.0),
                        format!("{:.0}%", course.max_error_pct.round()),
                    )
                }
            };
            let acc_ticks = [(goal_t_acc, acc_goal_str.as_str(), Align2::CENTER_TOP)];
            let arr3 = draw_rating_bar(
                ui,
                &painter,
                sub_l,
                sub_r,
                summary_rect.top() + 179.0,
                5.0,
                acc_t,
                &acc_title,
                true,
                &acc_ticks,
                "rt_res_arr_acc",
            );
            keep_rects.push(arr3);
            arrow_rects[2] = (ResultBarPopup::Accuracy, arr3);
            if ui.interact(arr3, Id::unique("rt_res_btn_acc"), Sense::click()).clicked() {
                *bar_popup = if *bar_popup == ResultBarPopup::Accuracy {
                    ResultBarPopup::None
                } else {
                    ResultBarPopup::Accuracy
                };
            }

            // BAR 4: Slowdown (`dy = 243px`, with `•••` red dots on left! 0% = 1.0 right green)
            let goal_t_slow = 0.74_f32;
            let max_slow = course.max_slowdown_pct.max(1.0);
            let slow_t = if result.slowdown_pct <= max_slow {
                goal_t_slow + (1.0 - result.slowdown_pct / max_slow) * (1.0 - goal_t_slow)
            } else {
                ((1.0 - (result.slowdown_pct - max_slow) / 30.0) * goal_t_slow).max(0.0)
            }
            .clamp(0.0, 1.0);
            let slow_title = format!(
                "{} {:.0}% {}",
                tr(lang, "Slowdown", "Perlambatan"),
                result.slowdown_pct.round(),
                tr(lang, "words", "kata")
            );
            let slow_goal_str = format!("{:.0}%", (100.0 - max_slow).round());
            let slow_ticks = [(goal_t_slow, slow_goal_str.as_str(), Align2::CENTER_TOP)];
            let arr4 = draw_rating_bar(
                ui,
                &painter,
                sub_l,
                sub_r,
                summary_rect.top() + 243.0,
                5.0,
                slow_t,
                &slow_title,
                true,
                &slow_ticks,
                "rt_res_arr_slow",
            );
            keep_rects.push(arr4);
            arrow_rects[3] = (ResultBarPopup::Slowdown, arr4);
            if ui.interact(arr4, Id::unique("rt_res_btn_slow"), Sense::click()).clicked() {
                *bar_popup = if *bar_popup == ResultBarPopup::Slowdown {
                    ResultBarPopup::None
                } else {
                    ResultBarPopup::Slowdown
                };
            }

            // --- MIDDLE CLASSIC FLAT WINDOWS TAB STRIP (`y = 289 .. 314`, height 25px) ---
            let tab_strip_rect = Rect::from_min_size(
                Pos2::new(full.left(), summary_rect.bottom()),
                Vec2::new(full.width(), 25.0),
            );
            ui.allocate_rect(tab_strip_rect, Sense::hover());
            let tab_p = ui.painter_at(tab_strip_rect);
            let div_col = Color32::from_rgb(0xE5, 0xE5, 0xE5);
            // Full-width bottom divider line
            tab_p.line_segment(
                [
                    Pos2::new(tab_strip_rect.left(), tab_strip_rect.bottom() - 0.5),
                    Pos2::new(tab_strip_rect.right(), tab_strip_rect.bottom() - 0.5),
                ],
                Stroke::new(1.0, div_col),
            );

            let tabs = [
                (ResultTab::NextStep, tr(lang, "Next step", "Langkah selanjutnya")),
                (ResultTab::Detailed, tr(lang, "Detailed statistics", "Statistik detail")),
                (ResultTab::Errors, tr(lang, "Errors overview", "Ringkasan kesalahan")),
            ];
            let mut tx = tab_strip_rect.left();
            for (idx, (tab, lbl)) in tabs.iter().enumerate() {
                let tw = tab_p
                    .layout_no_wrap((*lbl).to_string(), FontId::proportional(13.5), TEXT_PRIMARY)
                    .size()
                    .x;
                let w = (tw + 18.0).round();
                let is_act = *active_tab == *tab;
                let tr_rect = Rect::from_min_size(
                    Pos2::new(tx, tab_strip_rect.top() + if is_act { 0.0 } else { 1.0 }),
                    Vec2::new(w, if is_act { 25.0 } else { 24.0 }),
                );
                let resp = ui.interact(tr_rect, Id::unique(("rt_res_tab", idx)), Sense::click());
                let bg = if is_act {
                    Color32::WHITE
                } else if resp.hovered() {
                    Color32::from_rgb(0xF9, 0xF9, 0xF9)
                } else {
                    Color32::from_rgb(0xF3, 0xF3, 0xF3)
                };
                tab_p.rect_filled(tr_rect, CornerRadius::ZERO, bg);
                // Top, left, right 1px `#E5E5E5` border
                tab_p.line_segment([tr_rect.left_top(), tr_rect.right_top()], Stroke::new(1.0, div_col));
                tab_p.line_segment([tr_rect.left_top(), tr_rect.left_bottom()], Stroke::new(1.0, div_col));
                tab_p.line_segment([tr_rect.right_top(), tr_rect.right_bottom()], Stroke::new(1.0, div_col));
                if !is_act {
                    tab_p.line_segment(
                        [
                            Pos2::new(tr_rect.left(), tab_strip_rect.bottom() - 0.5),
                            Pos2::new(tr_rect.right(), tab_strip_rect.bottom() - 0.5),
                        ],
                        Stroke::new(1.0, div_col),
                    );
                } else {
                    // Seamless white bottom merge over divider
                    tab_p.line_segment(
                        [
                            Pos2::new(tr_rect.left() + 1.0, tab_strip_rect.bottom() - 0.5),
                            Pos2::new(tr_rect.right() - 1.0, tab_strip_rect.bottom() - 0.5),
                        ],
                        Stroke::new(1.5, Color32::WHITE),
                    );
                }
                tab_p.text(
                    Pos2::new(tr_rect.center().x, tr_rect.center().y),
                    Align2::CENTER_CENTER,
                    *lbl,
                    FontId::proportional(13.5),
                    TEXT_PRIMARY,
                );
                if resp.clicked() {
                    *active_tab = *tab;
                    *bar_popup = ResultBarPopup::None;
                }
                tx += w + 2.0;
            }

            // --- TAB CONTENT AREA (`y = tab_strip_rect.bottom() .. full.bottom()`) ---
            let body_rect = Rect::from_min_max(
                Pos2::new(full.left(), tab_strip_rect.bottom()),
                full.max,
            );
            let mut body_ui = ui.new_child(egui::UiBuilder::new().max_rect(body_rect));
            match *active_tab {
                ResultTab::NextStep => {
                    // Classic Windows circular radio buttons matching `media_1798164732928_ff220aa6.png`:
                    // x = +24px, y0 = +31px, y1 = +67px (36px pitch!)
                    let mut ry = body_rect.top() + 31.0;
                    if has_next {
                        let r1 = draw_win_radio(
                            &mut body_ui,
                            Pos2::new(body_rect.left() + 24.0, ry),
                            tr(lang, "Go to the next lesson", "Lanjut ke pelajaran berikutnya"),
                            *go_next_selected,
                            "rt_res_radio_next",
                        );
                        if r1.clicked() {
                            *go_next_selected = true;
                        }
                        if r1.double_clicked() {
                            *go_next_selected = true;
                            action = ResultAction::GoOn;
                        }
                        ry += 36.0;
                    } else {
                        *go_next_selected = false;
                    }
                    let r2 = draw_win_radio(
                        &mut body_ui,
                        Pos2::new(body_rect.left() + 24.0, ry),
                        tr(lang, "Try again", "Coba lagi"),
                        !*go_next_selected,
                        "rt_res_radio_retry",
                    );
                    if r2.clicked() {
                        *go_next_selected = false;
                    }
                    if r2.double_clicked() {
                        *go_next_selected = false;
                        action = ResultAction::TryAgain;
                    }
                }
                ResultTab::Detailed => {
                    let pad = body_rect.shrink2(Vec2::new(26.0, 18.0));
                    let mut sub = body_ui.new_child(egui::UiBuilder::new().max_rect(pad));
                    egui::ScrollArea::vertical().show(&mut sub, |ui| {
                        let rows: &[(&str, String)] = &[
                            (tr(lang, "Overall rating", "Nilai keseluruhan"), format!("{:.0}% ({})", result.overall_pct.round(), result.rating.label(lang))),
                            (tr(lang, "Speed (WPM)", "Kecepatan (WPM)"), format!("{:.1} WPM", result.wpm)),
                            (tr(lang, "Net speed (Net WPM)", "Kecepatan bersih (Net WPM)"), format!("{:.1} WPM", result.net_wpm)),
                            (tr(lang, "Characters per minute (CPM)", "Karakter per menit (CPM)"), format!("{:.1} CPM", result.cpm)),
                            (tr(lang, "Keystrokes per minute (KPM)", "Ketukan per menit (KPM)"), format!("{:.1} KPM", result.kpm)),
                            (tr(lang, "Accuracy", "Akurasi"), format!("{:.1}%", result.accuracy_pct)),
                            (tr(lang, "Errors", "Kesalahan"), format!("{:.1}% ({} {})", result.errors_pct, result.error_keystrokes, tr(lang, "keystrokes", "ketukan"))),
                            (tr(lang, "Slowdown", "Perlambatan"), format!("{:.1}% ({} {})", result.slowdown_pct, result.delayed_chars, tr(lang, "characters", "karakter"))),
                            (tr(lang, "Characters typed", "Karakter diketik"), format!("{} / {}", result.correct_chars, result.total_chars)),
                            (tr(lang, "Total keystrokes", "Total ketukan"), format!("{}", result.total_keystrokes)),
                            (tr(lang, "Time spent", "Waktu dihabiskan"), format!("{:.1} {}", result.duration_sec, tr(lang, "sec", "detik"))),
                        ];
                        let table_w = pad.width().min(560.0);
                        for (i, (k, v)) in rows.iter().enumerate() {
                            let (rr, _) = ui.allocate_exact_size(Vec2::new(table_w, 28.0), Sense::hover());
                            if i % 2 == 1 {
                                ui.painter().rect_filled(rr, CornerRadius::ZERO, Color32::from_rgb(0xF8, 0xF8, 0xF8));
                            }
                            ui.painter().line_segment(
                                [rr.left_bottom(), rr.right_bottom()],
                                Stroke::new(1.0, Color32::from_rgb(0xEE, 0xEE, 0xEE)),
                            );
                            ui.painter().text(
                                Pos2::new(rr.left() + 8.0, rr.center().y),
                                Align2::LEFT_CENTER,
                                *k,
                                FontId::proportional(13.5),
                                Color32::from_rgb(0x33, 0x33, 0x33),
                            );
                            ui.painter().text(
                                Pos2::new(rr.right() - 8.0, rr.center().y),
                                Align2::RIGHT_CENTER,
                                v,
                                FontId::proportional(13.5),
                                TEXT_PRIMARY,
                            );
                        }
                        ui.add_space(12.0);
                        if ui
                            .link(egui::RichText::new(tr(lang, "Open full student statistics →", "Buka statistik siswa lengkap →")).size(13.5))
                            .clicked()
                        {
                            action = ResultAction::ViewStatistics;
                        }
                    });
                }
                ResultTab::Errors => {
                    let pad = body_rect.shrink2(Vec2::new(26.0, 18.0));
                    let mut sub = body_ui.new_child(egui::UiBuilder::new().max_rect(pad));
                    let mut weak: Vec<(&String, u32, u32, u32)> = result
                        .key_stats
                        .iter()
                        .filter(|(_, s)| s.errors > 0 || s.delays > 0)
                        .map(|(k, s)| (k, s.hits, s.errors, s.delays))
                        .collect();
                    weak.sort_by(|a, b| b.2.cmp(&a.2).then(b.3.cmp(&a.3)));

                    if weak.is_empty() {
                        sub.label(
                            egui::RichText::new(tr(
                                lang,
                                "Excellent! No typing errors or slowdowns were recorded in this lesson.",
                                "Luar biasa! Tidak ada kesalahan maupun perlambatan pada pelajaran ini.",
                            ))
                            .color(RAPID_GREEN)
                            .size(14.0),
                        );
                    } else {
                        egui::ScrollArea::vertical().show(&mut sub, |ui| {
                            let table_w = pad.width().min(520.0);
                            let (hdr, _) = ui.allocate_exact_size(Vec2::new(table_w, 28.0), Sense::hover());
                            ui.painter().rect_filled(hdr, CornerRadius::ZERO, Color32::from_rgb(0xF3, 0xF3, 0xF3));
                            ui.painter().line_segment([hdr.left_bottom(), hdr.right_bottom()], Stroke::new(1.0, Color32::from_rgb(0xDF, 0xDF, 0xDF)));
                            for (dx, lbl) in [
                                (10.0, tr(lang, "Character", "Karakter")),
                                (150.0, tr(lang, "Typed", "Diketik")),
                                (270.0, tr(lang, "Errors", "Kesalahan")),
                                (390.0, tr(lang, "Slowdowns", "Perlambatan")),
                            ] {
                                ui.painter().text(
                                    Pos2::new(hdr.left() + dx, hdr.center().y),
                                    Align2::LEFT_CENTER,
                                    lbl,
                                    FontId::proportional(13.5),
                                    TEXT_PRIMARY,
                                );
                            }
                            for (i, (k, hits, errs, dels)) in weak.iter().enumerate() {
                                let (rr, _) = ui.allocate_exact_size(Vec2::new(table_w, 27.0), Sense::hover());
                                if i % 2 == 1 {
                                    ui.painter().rect_filled(rr, CornerRadius::ZERO, Color32::from_rgb(0xF9, 0xF9, 0xF9));
                                }
                                ui.painter().line_segment([rr.left_bottom(), rr.right_bottom()], Stroke::new(1.0, Color32::from_rgb(0xEE, 0xEE, 0xEE)));
                                let disp = match k.as_str() {
                                    " " => "Space".to_string(),
                                    "\n" => "Enter ↵".to_string(),
                                    "\t" => "Tab →".to_string(),
                                    other => other.to_string(),
                                };
                                ui.painter().text(Pos2::new(rr.left() + 12.0, rr.center().y), Align2::LEFT_CENTER, disp, FontId::monospace(14.0), TEXT_PRIMARY);
                                ui.painter().text(Pos2::new(rr.left() + 150.0, rr.center().y), Align2::LEFT_CENTER, format!("{hits}"), FontId::proportional(13.5), TEXT_PRIMARY);
                                ui.painter().text(
                                    Pos2::new(rr.left() + 270.0, rr.center().y),
                                    Align2::LEFT_CENTER,
                                    format!("{errs}"),
                                    FontId::proportional(13.5),
                                    if *errs > 0 { Color32::from_rgb(0xDC, 0x24, 0x24) } else { Color32::from_rgb(0x70, 0x70, 0x70) },
                                );
                                ui.painter().text(
                                    Pos2::new(rr.left() + 390.0, rr.center().y),
                                    Align2::LEFT_CENTER,
                                    format!("{dels}"),
                                    FontId::proportional(13.5),
                                    if *dels > 0 { Color32::from_rgb(0xD8, 0x7A, 0x00) } else { Color32::from_rgb(0x70, 0x70, 0x70) },
                                );
                            }
                        });
                    }
                }
            }

            // --- DROPDOWN POPUPS FOR THE 4 BAR `▾` ARROWS ---
            let mut pop_rect_opt: Option<Rect> = None;
            let anchor_for = |kind: ResultBarPopup| -> Rect {
                arrow_rects
                    .iter()
                    .find(|(k, _)| *k == kind)
                    .map(|(_, r)| *r)
                    .unwrap_or(Rect::NOTHING)
            };
            match *bar_popup {
                ResultBarPopup::Speed => {
                    let ar = anchor_for(ResultBarPopup::Speed);
                    let w = 180.0;
                    let r = egui::Area::new(Id::unique("rt_res_speed_pop"))
                        .order(Order::Foreground)
                        .fixed_pos(Pos2::new((ar.right() - w).max(8.0), ar.bottom() + 2.0))
                        .show(ui.ctx(), |ui| {
                            rapid_popup_frame().show(ui, |ui| {
                                ui.spacing_mut().item_spacing = Vec2::ZERO;
                                for (u, lbl) in [
                                    (SpeedUnit::Wpm, "Speed (WPM)"),
                                    (SpeedUnit::NetWpm, "Net speed (WPM)"),
                                    (SpeedUnit::Cpm, "Speed (CPM)"),
                                    (SpeedUnit::Kpm, "Speed (KPM)"),
                                ] {
                                    if res_popup_row(ui, w - 6.0, lbl, settings.speed_unit == u) {
                                        settings.speed_unit = u;
                                        *bar_popup = ResultBarPopup::None;
                                        action = ResultAction::SettingsChanged;
                                    }
                                }
                            });
                        })
                        .response
                        .rect;
                    pop_rect_opt = Some(r);
                }
                ResultBarPopup::Accuracy => {
                    let ar = anchor_for(ResultBarPopup::Accuracy);
                    let w = 174.0;
                    let r = egui::Area::new(Id::unique("rt_res_acc_pop"))
                        .order(Order::Foreground)
                        .fixed_pos(Pos2::new((ar.right() - w).max(8.0), ar.bottom() + 2.0))
                        .show(ui.ctx(), |ui| {
                            rapid_popup_frame().show(ui, |ui| {
                                ui.spacing_mut().item_spacing = Vec2::ZERO;
                                for (u, lbl) in [
                                    (AccuracyUnit::AccuracyPct, "Accuracy (% words)"),
                                    (AccuracyUnit::ErrorsPct, "Errors (% words)"),
                                ] {
                                    if res_popup_row(ui, w - 6.0, lbl, settings.accuracy_unit == u) {
                                        settings.accuracy_unit = u;
                                        *bar_popup = ResultBarPopup::None;
                                        action = ResultAction::SettingsChanged;
                                    }
                                }
                            });
                        })
                        .response
                        .rect;
                    pop_rect_opt = Some(r);
                }
                ResultBarPopup::Overall | ResultBarPopup::Slowdown => {
                    let ar = anchor_for(*bar_popup);
                    let lbl = if *bar_popup == ResultBarPopup::Overall {
                        "Overall rating (%)"
                    } else {
                        "Slowdown (% words)"
                    };
                    let w = 178.0;
                    let r = egui::Area::new(Id::unique("rt_res_info_pop"))
                        .order(Order::Foreground)
                        .fixed_pos(Pos2::new((ar.right() - w).max(8.0), ar.bottom() + 2.0))
                        .show(ui.ctx(), |ui| {
                            rapid_popup_frame().show(ui, |ui| {
                                ui.spacing_mut().item_spacing = Vec2::ZERO;
                                if res_popup_row(ui, w - 6.0, lbl, true) {
                                    *bar_popup = ResultBarPopup::None;
                                }
                            });
                        })
                        .response
                        .rect;
                    pop_rect_opt = Some(r);
                }
                ResultBarPopup::None => {}
            }

            if *bar_popup != ResultBarPopup::None && ui.input(|i| i.pointer.any_click()) {
                if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                    let in_pop = pop_rect_opt.map(|r| r.contains(pos)).unwrap_or(false);
                    let in_arr = keep_rects.iter().any(|r| r.contains(pos));
                    if !in_pop && !in_arr {
                        *bar_popup = ResultBarPopup::None;
                    }
                }
            }
        });

    action
}

fn res_popup_row(ui: &mut Ui, content_w: f32, label: &str, selected: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(content_w, 31.0), Sense::click());
    let draw_rect = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.bottom() - 3.0));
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
        FontId::proportional(15.0),
        fg,
    );
    resp.clicked()
}

/// Samples exact RapidTyping 5.5 Red -> Orange -> Yellow -> Lime -> Green scale (`0x1401488ab`).
fn sample_rating_gradient(t: f32) -> Color32 {
    let stops: &[(f32, Color32)] = &[
        (0.00, Color32::from_rgb(0xFF, 0x23, 0x23)),
        (0.25, Color32::from_rgb(0xF5, 0x85, 0x12)),
        (0.50, Color32::from_rgb(0xEB, 0xE9, 0x00)),
        (0.75, Color32::from_rgb(0x8B, 0xD0, 0x00)),
        (1.00, Color32::from_rgb(0x26, 0xB2, 0x00)),
    ];
    let u = t.clamp(0.0, 1.0);
    for pair in stops.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        if u <= t1 {
            let local = ((u - t0) / (t1 - t0).max(0.0001)).clamp(0.0, 1.0);
            return blend_color(c0, c1, local);
        }
    }
    stops.last().unwrap().1
}

/// Draws one RapidTyping 5.5 horizontal pill gradient `RatingBar` (`0x1401484b0..0x140149640`):
/// smooth horizontal Red->Yellow->Green mesh, rounded endcaps, optional `•••` red ellipsis,
/// black threshold dots + labels below, `#0094FF` hollow blue indicator ring, bold colored
/// top-right label, and tiny clickable `▾` dropdown arrow.
#[allow(clippy::too_many_arguments)]
fn draw_rating_bar(
    ui: &mut Ui,
    painter: &Painter,
    bar_left: f32,
    bar_right: f32,
    bar_top: f32,
    bar_h: f32,
    value_t: f32,
    title: &str,
    show_left_dots: bool,
    ticks: &[(f32, &str, Align2)],
    _id_salt: &str,
) -> Rect {
    let cy = bar_top + bar_h * 0.5;
    let r_cap = bar_h * 0.5;
    let bar_w = (bar_right - bar_left).max(40.0);

    // Optional `•••` three red dots on the left (`Accuracy` & `Slowdown` bars)
    if show_left_dots {
        let red = Color32::from_rgb(0xF2, 0x26, 0x26);
        for dx in [-19.0_f32, -12.0, -5.0] {
            painter.circle_filled(Pos2::new(bar_left + dx, cy), 1.9, red);
        }
    }

    // Horizontal 5-stop smooth gradient pill bar
    let stops: &[(f32, Color32)] = &[
        (0.00, Color32::from_rgb(0xFF, 0x23, 0x23)),
        (0.25, Color32::from_rgb(0xF5, 0x85, 0x12)),
        (0.50, Color32::from_rgb(0xEB, 0xE9, 0x00)),
        (0.75, Color32::from_rgb(0x8B, 0xD0, 0x00)),
        (1.00, Color32::from_rgb(0x26, 0xB2, 0x00)),
    ];
    let inner_l = bar_left + r_cap;
    let inner_r = bar_right - r_cap;
    painter.circle_filled(Pos2::new(inner_l, cy), r_cap, stops[0].1);
    painter.circle_filled(Pos2::new(inner_r, cy), r_cap, stops.last().unwrap().1);

    let mut mesh = Mesh::default();
    let span = (inner_r - inner_l).max(1.0);
    for pair in stops.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        let x0 = inner_l + span * t0;
        let x1 = inner_l + span * t1;
        let v = mesh.vertices.len() as u32;
        mesh.vertices.push(Vertex { pos: Pos2::new(x0, bar_top), uv: egui::epaint::WHITE_UV, color: c0 });
        mesh.vertices.push(Vertex { pos: Pos2::new(x1, bar_top), uv: egui::epaint::WHITE_UV, color: c1 });
        mesh.vertices.push(Vertex { pos: Pos2::new(x1, bar_top + bar_h), uv: egui::epaint::WHITE_UV, color: c1 });
        mesh.vertices.push(Vertex { pos: Pos2::new(x0, bar_top + bar_h), uv: egui::epaint::WHITE_UV, color: c0 });
        mesh.add_triangle(v, v + 1, v + 2);
        mesh.add_triangle(v, v + 2, v + 3);
    }
    painter.add(Shape::mesh(mesh));

    // Tick dots on bar + labels underneath
    let dot_r = if bar_h > 7.0 { 2.3 } else { 1.8 };
    let lbl_y = bar_top + bar_h + if bar_h > 7.0 { 11.0 } else { 8.0 };
    for &(frac, lbl, align) in ticks {
        let tx = inner_l + span * frac.clamp(0.0, 1.0);
        // Skip tick dot if covered by blue indicator ring
        let marker_x = inner_l + span * value_t.clamp(0.0, 1.0);
        if (tx - marker_x).abs() > 6.0 {
            painter.circle_filled(Pos2::new(tx, cy), dot_r, Color32::BLACK);
        }
        let lx = match align {
            Align2::LEFT_TOP => bar_left - 24.0,
            Align2::RIGHT_TOP => bar_right + 22.0,
            _ => tx,
        };
        painter.text(
            Pos2::new(lx, lbl_y),
            align,
            lbl,
            FontId::proportional(13.5),
            Color32::from_rgb(0x1C, 0x1C, 0x1C),
        );
    }

    // Blue hollow indicator ring (`#0094FF` outer + white center hole!)
    let marker_x = inner_l + span * value_t.clamp(0.0, 1.0);
    let (ring_outer, ring_inner) = if bar_h > 7.0 { (7.5, 3.8) } else { (5.4, 2.6) };
    painter.circle_filled(Pos2::new(marker_x, cy), ring_outer, Color32::from_rgb(0x00, 0x94, 0xFF));
    painter.circle_filled(Pos2::new(marker_x, cy), ring_inner, Color32::WHITE);

    // Bold colored label right-aligned above right end (synthetic bold via 0.6px horizontal double-stamp!)
    let title_col = if value_t >= 0.92 {
        RAPID_GREEN
    } else if value_t <= 0.35 {
        Color32::from_rgb(0xDC, 0x20, 0x20)
    } else {
        let c = sample_rating_gradient(value_t);
        Color32::from_rgb(
            (c.r() as f32 * 0.85) as u8,
            (c.g() as f32 * 0.78) as u8,
            (c.b() as f32 * 0.78) as u8,
        )
    };
    let title_pos = Pos2::new(bar_right + 22.0, bar_top - if bar_h > 7.0 { 16.0 } else { 15.0 });
    painter.text(title_pos, Align2::RIGHT_CENTER, title, FontId::proportional(13.5), title_col);
    painter.text(
        Pos2::new(title_pos.x + 0.65, title_pos.y),
        Align2::RIGHT_CENTER,
        title,
        FontId::proportional(13.5),
        title_col,
    );

    // Tiny black dropdown triangle `▾` at right of bar
    let ax = bar_right + 17.0;
    let arrow_hit = Rect::from_center_size(Pos2::new(ax, cy), Vec2::new(20.0, 20.0));
    if ui.rect_contains_pointer(arrow_hit) {
        painter.rect_filled(arrow_hit, CornerRadius::same(2), Color32::from_rgb(0xEB, 0xEE, 0xF2));
    }
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(ax - 4.0, cy - 1.8),
            Pos2::new(ax + 4.0, cy - 1.8),
            Pos2::new(ax, cy + 2.8),
        ],
        Color32::BLACK,
        Stroke::NONE,
    ));

    let _ = bar_w;
    arrow_hit
}

/// Exact RapidTyping 5.5 5-Star Growing Crescent Arc + Orange Ring Emblem (`Awards\Default\1-1\1001.png`
/// extracted 128x128 coordinates & 10 half-star levels from `0x140066273..0x1400662f0`), with
/// our Sepuluh Jari circular logo centered inside the orange swoosh ring!
fn draw_rapid_award_emblem(
    painter: &Painter,
    rect: Rect,
    overall_pct: f32,
    app_icon: Option<&egui::TextureHandle>,
) {
    let sx = rect.width() / 128.0;
    let sy = rect.height() / 128.0;
    let s = sx.min(sy);
    let origin = rect.min;

    // 10 half-star levels (`1..=10`), exact `0x140066273` mapping
    let half_stars = ((overall_pct / 10.0).ceil() as usize).clamp(1, 10);

    // Exact 5 star centers & outer radii extracted from `1001.png` (128x128 cell)
    let stars: [(f32, f32, f32); 5] = [
        (12.5, 74.0, 12.0), // bottom-left (smallest)
        (13.5, 40.0, 14.0), // mid-left
        (48.5, 15.5, 16.0), // top
        (94.0, 29.5, 18.0), // top-right
        (105.5, 76.0, 20.5), // bottom-right (largest)
    ];

    let orange = Color32::from_rgb(0xFF, 0x6A, 0x00);
    let gray = Color32::from_rgb(0xCC, 0xCC, 0xCC);

    for (idx, &(cx, cy, r_out)) in stars.iter().enumerate() {
        let center = Pos2::new(origin.x + cx * s, origin.y + cy * s);
        let ro = r_out * s;
        let ri = ro * 0.42;
        let star_units = (idx + 1) * 2;
        if half_stars >= star_units {
            draw_five_point_star(painter, center, ro, ri, orange, None);
        } else if half_stars + 1 == star_units {
            // Half-filled star (left orange, right gray — exact `1001.png` odd frames!)
            draw_five_point_star(painter, center, ro, ri, gray, None);
            let left_clip = Rect::from_min_max(
                Pos2::new(center.x - ro - 2.0, center.y - ro - 2.0),
                Pos2::new(center.x, center.y + ro + 2.0),
            );
            draw_five_point_star(painter, center, ro, ri, orange, Some(left_clip));
        } else {
            draw_five_point_star(painter, center, ro, ri, gray, None);
        }
    }

    // Center Orange Swoosh Ring at `(52.5, 96.0)` radius `28.5` (exact `1001.png` bounds!)
    let ring_c = Pos2::new(origin.x + 52.5 * s, origin.y + 96.0 * s);
    let ring_r = 28.0 * s;
    // Outer crescent swoosh (thick on left/top/bottom, tapering cleanly on right!)
    draw_orange_swoosh_ring(painter, ring_c, ring_r, orange);

    // Inner white disc + Sepuluh Jari logo icon (tucked cleanly inside the orange swoosh ring!)
    let inner_r = 22.0 * s;
    painter.circle_filled(ring_c, inner_r, Color32::WHITE);
    if let Some(tex) = app_icon {
        let icon_r = Rect::from_center_size(ring_c, Vec2::splat(inner_r * 1.50));
        painter.image(
            tex.id(),
            icon_r,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        painter.circle_filled(ring_c, inner_r * 0.85, Color32::from_rgb(0x1E, 0x56, 0xD9));
    }
}

fn draw_five_point_star(
    painter: &Painter,
    center: Pos2,
    r_outer: f32,
    r_inner: f32,
    color: Color32,
    clip: Option<Rect>,
) {
    let p = match clip {
        Some(c) => painter.with_clip_rect(c),
        None => painter.clone(),
    };
    let mut ring = Vec::with_capacity(10);
    for i in 0..10 {
        let angle = -std::f32::consts::FRAC_PI_2 + (i as f32) * std::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { r_outer } else { r_inner };
        ring.push(Pos2::new(center.x + angle.cos() * r, center.y + angle.sin() * r));
    }
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: center, uv: egui::epaint::WHITE_UV, color });
    for pt in &ring {
        mesh.vertices.push(Vertex { pos: *pt, uv: egui::epaint::WHITE_UV, color });
    }
    for i in 0..10u32 {
        let next = (i + 1) % 10;
        mesh.add_triangle(0, 1 + i, 1 + next);
    }
    p.add(Shape::mesh(mesh));
}

fn draw_orange_swoosh_ring(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    // Primary thick ring slightly offset up-left (creates the authentic tapered orange crescent!)
    painter.circle_stroke(
        Pos2::new(center.x - radius * 0.05, center.y - radius * 0.02),
        radius * 0.92,
        Stroke::new((radius * 0.16).max(2.6), color),
    );
    // Secondary thin outer accent arc along bottom-left (`1001.png` signature double-crescent)
    let mut pts = Vec::with_capacity(20);
    for i in 0..=18 {
        let a = std::f32::consts::PI * 0.42 + (i as f32 / 18.0) * std::f32::consts::PI * 0.58;
        let r = radius * 1.07;
        pts.push(Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r));
    }
    painter.add(Shape::Path(egui::epaint::PathShape::line(
        pts,
        Stroke::new((radius * 0.08).max(1.5), color),
    )));
}

/// Classic native Windows radio button (`13px` ring + `6px` black dot when selected, exact match!)
fn draw_win_radio(ui: &mut Ui, top_left: Pos2, label: &str, selected: bool, id_salt: &str) -> egui::Response {
    let tw = ui
        .painter()
        .layout_no_wrap(label.to_string(), FontId::proportional(14.0), TEXT_PRIMARY)
        .size()
        .x;
    let hit = Rect::from_min_size(top_left, Vec2::new(22.0 + tw + 8.0, 20.0));
    let resp = ui.interact(hit, Id::unique(id_salt), Sense::click());
    let c = Pos2::new(hit.left() + 6.5, hit.center().y);
    let ring_col = if resp.hovered() {
        Color32::from_rgb(0x00, 0x78, 0xD4)
    } else {
        Color32::from_rgb(0x33, 0x33, 0x33)
    };
    ui.painter().circle_filled(c, 6.5, Color32::WHITE);
    ui.painter().circle_stroke(c, 6.5, Stroke::new(1.1, ring_col));
    if selected {
        ui.painter().circle_filled(c, 3.1, Color32::BLACK);
    }
    ui.painter().text(
        Pos2::new(hit.left() + 20.0, hit.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.0),
        TEXT_PRIMARY,
    );
    resp
}
