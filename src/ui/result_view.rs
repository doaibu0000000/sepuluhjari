use crate::model::{LanguageCode, LessonResult, OverallRating};
use egui::{Align2, Color32, CornerRadius, FontId, Id, Order, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultTab {
    Results,
    Detailed,
    Errors,
}

pub enum ResultAction {
    None,
    TryAgain,
    GoOn,
    ViewStatistics,
}

pub fn show_result_overlay(
    ctx: &egui::Context,
    result: &LessonResult,
    has_next: bool,
    lang: LanguageCode,
    active_tab: &mut ResultTab,
) -> ResultAction {
    let mut action = ResultAction::None;

    let screen = ctx.content_rect();
    egui::Area::new(Id::unique("rt_result_overlay"))
        .order(Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (bg_rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(bg_rect, CornerRadius::ZERO, Color32::from_rgba_unmultiplied(15, 22, 32, 150));

            let modal_w = 570.0_f32.min(screen.width() - 40.0);
            let modal_h = 460.0_f32.min(screen.height() - 40.0);
            let modal_rect = Rect::from_center_size(bg_rect.center(), Vec2::new(modal_w, modal_h));

            let banner_col = match result.rating {
                OverallRating::Excellent => Color32::from_rgb(0x2E, 0xA0, 0x3C),
                OverallRating::Good => Color32::from_rgb(0x1E, 0x82, 0xD8),
                OverallRating::Ok => Color32::from_rgb(0xD9, 0x8C, 0x16),
                OverallRating::CouldBeBetter => Color32::from_rgb(0xCC, 0x2B, 0x2B),
            };

            ui.painter().rect(
                modal_rect,
                CornerRadius::same(8),
                Color32::WHITE,
                Stroke::new(1.0, Color32::from_rgb(0xA8, 0xB2, 0xBE)),
                StrokeKind::Inside,
            );

            // Top Banner
            let banner_rect = Rect::from_min_size(modal_rect.min, Vec2::new(modal_w, 72.0));
            ui.painter().rect_filled(
                banner_rect,
                CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 },
                banner_col,
            );
            ui.painter().text(
                Pos2::new(banner_rect.left() + 20.0, banner_rect.top() + 20.0),
                Align2::LEFT_CENTER,
                format!("{}  —  {}", result.course_name, result.lesson_label),
                FontId::proportional(12.5),
                Color32::from_rgba_unmultiplied(255, 255, 255, 220),
            );
            ui.painter().text(
                Pos2::new(banner_rect.left() + 20.0, banner_rect.top() + 46.0),
                Align2::LEFT_CENTER,
                result.rating.label(lang),
                FontId::proportional(24.0),
                Color32::WHITE,
            );

            // Stars on right side of banner
            let stars = result.rating.stars();
            let star_str: String = (0..3).map(|i| if i < stars { '★' } else { '☆' }).collect();
            ui.painter().text(
                Pos2::new(banner_rect.right() - 22.0, banner_rect.center().y),
                Align2::RIGHT_CENTER,
                star_str,
                FontId::proportional(26.0),
                Color32::from_rgb(0xFD, 0xE0, 0x47),
            );

            // Inner content using child UI
            let body_rect = Rect::from_min_max(
                Pos2::new(modal_rect.left() + 18.0, banner_rect.bottom() + 10.0),
                Pos2::new(modal_rect.right() - 18.0, modal_rect.bottom() - 58.0),
            );
            let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(body_rect));
            child_ui.spacing_mut().item_spacing = Vec2::new(8.0, 10.0);

            // 3 RapidTyping Result Tabs (Results / Detailed statistics / Errors overview)
            child_ui.horizontal(|ui| {
                for (tab, en_l, id_l) in [
                    (ResultTab::Results, "Results", "Hasil"),
                    (ResultTab::Detailed, "Detailed statistics", "Statistik Detail"),
                    (ResultTab::Errors, "Errors overview", "Ringkasan Kesalahan"),
                ] {
                    let lbl = if lang == LanguageCode::En { en_l } else { id_l };
                    let sel = *active_tab == tab;
                    if ui.selectable_label(sel, egui::RichText::new(lbl).strong()).clicked() {
                        *active_tab = tab;
                    }
                }
            });
            child_ui.separator();

            match *active_tab {
                ResultTab::Results => {
                    draw_metric_bar(
                        &mut child_ui,
                        if lang == LanguageCode::En { "Overall rating" } else { "Nilai keseluruhan" },
                        &format!("{:.0}% ({})", result.overall_pct, result.rating.label(lang)),
                        result.overall_pct / 100.0,
                        banner_col,
                    );
                    draw_metric_bar(
                        &mut child_ui,
                        if lang == LanguageCode::En { "Speed" } else { "Kecepatan" },
                        &format!("{:.0} WPM  ({:.0} CPM  |  Net {:.0} WPM)", result.wpm, result.cpm, result.net_wpm),
                        (result.wpm / 65.0).clamp(0.05, 1.0),
                        Color32::from_rgb(0x28, 0xB4, 0x3C),
                    );
                    draw_metric_bar(
                        &mut child_ui,
                        if lang == LanguageCode::En { "Accuracy" } else { "Akurasi" },
                        &format!("{:.1}%  ({} / {} chars)", result.accuracy_pct, result.correct_chars, result.total_chars),
                        result.accuracy_pct / 100.0,
                        if result.accuracy_pct >= 95.0 {
                            Color32::from_rgb(0x1E, 0x82, 0xE6)
                        } else {
                            Color32::from_rgb(0xE8, 0x8A, 0x16)
                        },
                    );
                    draw_metric_bar(
                        &mut child_ui,
                        if lang == LanguageCode::En { "Slowdown" } else { "Perlambatan" },
                        &format!("{:.1}%  ({} delayed)", result.slowdown_pct, result.delayed_chars),
                        result.slowdown_pct / 100.0,
                        if result.slowdown_pct <= 10.0 {
                            Color32::from_rgb(0x4C, 0xAF, 0x50)
                        } else {
                            Color32::from_rgb(0xE5, 0x39, 0x35)
                        },
                    );
                }
                ResultTab::Detailed => {
                    egui::Grid::new("res_detailed_grid")
                        .num_columns(2)
                        .spacing([28.0, 7.0])
                        .striped(true)
                        .show(&mut child_ui, |ui| {
                            let rows: &[(&str, String)] = &[
                                ("Gross Speed (WPM)", format!("{:.1} WPM", result.wpm)),
                                ("Net Speed (WPM)", format!("{:.1} WPM", result.net_wpm)),
                                ("Characters / min (CPM)", format!("{:.1} CPM", result.cpm)),
                                ("Keystrokes / min (KPM)", format!("{:.1} KPM", result.kpm)),
                                ("Accuracy", format!("{:.1}%", result.accuracy_pct)),
                                ("Errors", format!("{:.1}% ({} errors)", result.errors_pct, result.error_keystrokes)),
                                ("Slowdown", format!("{:.1}% ({} chars)", result.slowdown_pct, result.delayed_chars)),
                                ("Characters typed", format!("{}", result.total_chars)),
                                ("Total keystrokes", format!("{}", result.total_keystrokes)),
                                ("Time spent", format!("{:.1} sec", result.duration_sec)),
                            ];
                            for (k, v) in rows {
                                ui.label(*k);
                                ui.strong(v);
                                ui.end_row();
                            }
                        });
                }
                ResultTab::Errors => {
                    let mut weak: Vec<(&String, u32, u32)> = result
                        .key_stats
                        .iter()
                        .filter(|(_, s)| s.errors > 0 || s.delays > 0)
                        .map(|(k, s)| (k, s.errors, s.delays))
                        .collect();
                    weak.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.cmp(&a.2)));

                    if weak.is_empty() {
                        child_ui.add_space(20.0);
                        child_ui.label(
                            egui::RichText::new(if lang == LanguageCode::En {
                                "Perfect! Zero errors and zero slowdowns on every key!"
                            } else {
                                "Sempurna! Nol kesalahan dan nol perlambatan di semua tombol!"
                            })
                            .color(Color32::from_rgb(0x16, 0x80, 0x34))
                            .strong()
                            .size(15.0),
                        );
                    } else {
                        egui::ScrollArea::vertical().show(&mut child_ui, |ui| {
                            egui::Grid::new("res_err_grid").num_columns(3).spacing([24.0, 6.0]).striped(true).show(ui, |ui| {
                                ui.strong("Key");
                                ui.strong("Errors");
                                ui.strong("Slowdowns");
                                ui.end_row();
                                for (k, errs, dels) in weak {
                                    let disp = match k.as_str() {
                                        " " => "Space".to_string(),
                                        "\n" => "Enter".to_string(),
                                        "\t" => "Tab".to_string(),
                                        other => other.to_string(),
                                    };
                                    ui.monospace(egui::RichText::new(disp).strong());
                                    ui.colored_label(
                                        if errs > 0 { Color32::from_rgb(0xCC, 0x22, 0x22) } else { Color32::GRAY },
                                        format!("{errs}"),
                                    );
                                    ui.colored_label(
                                        if dels > 0 { Color32::from_rgb(0xB4, 0x7A, 0x00) } else { Color32::GRAY },
                                        format!("{dels}"),
                                    );
                                    ui.end_row();
                                }
                            });
                        });
                    }
                }
            }

            // Bottom Footer Buttons
            let footer_rect = Rect::from_min_max(
                Pos2::new(modal_rect.left(), modal_rect.bottom() - 52.0),
                modal_rect.max,
            );
            ui.painter().rect_filled(
                footer_rect,
                CornerRadius { nw: 0, ne: 0, sw: 8, se: 8 },
                Color32::from_rgb(0xF3, 0xF5, 0xF8),
            );
            let mut footer_ui = ui.new_child(
                egui::UiBuilder::new().max_rect(footer_rect.shrink2(Vec2::new(18.0, 10.0))),
            );
            footer_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if has_next {
                    let go_lbl = if lang == LanguageCode::En { "Go on  ▶" } else { "Lanjut  ▶" };
                    let btn = egui::Button::new(egui::RichText::new(go_lbl).color(Color32::WHITE).strong())
                        .fill(Color32::from_rgb(0x2E, 0xA0, 0x3C));
                    if ui.add_sized([120.0, 32.0], btn).clicked() {
                        action = ResultAction::GoOn;
                    }
                }
                let try_lbl = if lang == LanguageCode::En { "↺  Try again" } else { "↺  Ulangi" };
                if ui.add_sized([115.0, 32.0], egui::Button::new(try_lbl)).clicked() {
                    action = ResultAction::TryAgain;
                }
                let st_lbl = if lang == LanguageCode::En { "Statistics" } else { "Statistik" };
                if ui.add_sized([105.0, 32.0], egui::Button::new(st_lbl)).clicked() {
                    action = ResultAction::ViewStatistics;
                }
            });
        });

    action
}

fn draw_metric_bar(ui: &mut Ui, label: &str, value: &str, frac: f32, fill_col: Color32) {
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.strong(label);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(value);
            });
        });
        let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), Sense::hover());
        ui.painter().rect_filled(bar_rect, CornerRadius::same(4), Color32::from_rgb(0xE8, 0xEC, 0xF0));
        let w = (bar_rect.width() * frac.clamp(0.0, 1.0)).max(6.0);
        ui.painter().rect_filled(
            Rect::from_min_size(bar_rect.min, Vec2::new(w, bar_rect.height())),
            CornerRadius::same(4),
            fill_col,
        );
    });
}
