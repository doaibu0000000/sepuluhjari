use crate::data::i18n::tr;
use crate::domain::metrics::{LessonResult, OverallRating};
use crate::domain::profile::LanguageCode;
use crate::presentation::dialogs::chrome::show_rapid_dialog;
use crate::presentation::theme::rapid_button;
use egui::{Color32, CornerRadius, Pos2, Rect, Sense, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultTab {
    Results,
    Detailed,
    Errors,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultAction {
    None,
    TryAgain,
    GoOn,
    ViewStatistics,
}

#[allow(clippy::too_many_arguments)]
pub fn show_result_dialog(
    ctx: &egui::Context,
    result: &LessonResult,
    has_next: bool,
    accent: [u8; 3],
    lang: LanguageCode,
    active_tab: &mut ResultTab,
    app_icon: Option<&egui::TextureHandle>,
) -> ResultAction {
    let title = format!(
        "{}  —  {} ({})",
        tr(lang, "Results", "Hasil Latihan"),
        result.course_name,
        result.lesson_label
    );

    let banner_col = match result.rating {
        OverallRating::Excellent => Color32::from_rgb(0x2E, 0xA0, 0x3C),
        OverallRating::Good => Color32::from_rgb(0x1E, 0x82, 0xD8),
        OverallRating::Ok => Color32::from_rgb(0xD9, 0x8C, 0x16),
        OverallRating::CouldBeBetter => Color32::from_rgb(0xCC, 0x2B, 0x2B),
    };

    let (action_opt, closed) = show_rapid_dialog(
        ctx,
        "rt_result_dialog",
        &title,
        accent,
        Vec2::new(600.0, 485.0),
        app_icon,
        |ui| {
            // Rating banner inside dialog
            let (br, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 58.0), Sense::hover());
            ui.painter().rect_filled(br, CornerRadius::same(4), banner_col);
            ui.painter().text(
                Pos2::new(br.left() + 16.0, br.center().y),
                egui::Align2::LEFT_CENTER,
                result.rating.label(lang),
                egui::FontId::proportional(22.0),
                Color32::WHITE,
            );
            let stars: String = (0..3)
                .map(|i| if i < result.rating.stars() { '★' } else { '☆' })
                .collect();
            ui.painter().text(
                Pos2::new(br.right() - 16.0, br.center().y),
                egui::Align2::RIGHT_CENTER,
                stars,
                egui::FontId::proportional(24.0),
                Color32::from_rgb(0xFD, 0xE0, 0x47),
            );
            ui.add_space(10.0);

            // 3 RapidTyping tabs
            ui.horizontal(|ui| {
                for (tab, en, id) in [
                    (ResultTab::Results, "Results", "Hasil"),
                    (ResultTab::Detailed, "Detailed statistics", "Statistik Detail"),
                    (ResultTab::Errors, "Errors overview", "Ringkasan Kesalahan"),
                ] {
                    if ui
                        .selectable_label(*active_tab == tab, egui::RichText::new(tr(lang, en, id)).strong())
                        .clicked()
                    {
                        *active_tab = tab;
                    }
                }
            });
            ui.separator();
            ui.add_space(6.0);

            match *active_tab {
                ResultTab::Results => {
                    draw_bar(
                        ui,
                        tr(lang, "Overall rating", "Nilai keseluruhan"),
                        &format!("{:.0}% ({})", result.overall_pct, result.rating.label(lang)),
                        result.overall_pct / 100.0,
                        banner_col,
                    );
                    ui.add_space(8.0);
                    draw_bar(
                        ui,
                        tr(lang, "Speed", "Kecepatan"),
                        &format!("{:.0} WPM  ({:.0} CPM  |  Net {:.0} WPM)", result.wpm, result.cpm, result.net_wpm),
                        (result.wpm / 65.0).clamp(0.05, 1.0),
                        Color32::from_rgb(0x28, 0xB4, 0x3C),
                    );
                    ui.add_space(8.0);
                    draw_bar(
                        ui,
                        tr(lang, "Accuracy", "Akurasi"),
                        &format!("{:.1}%  ({} / {} chars)", result.accuracy_pct, result.correct_chars, result.total_chars),
                        result.accuracy_pct / 100.0,
                        if result.accuracy_pct >= 95.0 {
                            Color32::from_rgb(0x1E, 0x82, 0xE6)
                        } else {
                            Color32::from_rgb(0xE8, 0x8A, 0x16)
                        },
                    );
                    ui.add_space(8.0);
                    draw_bar(
                        ui,
                        tr(lang, "Slowdown", "Perlambatan"),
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
                    egui::Grid::new("res_det_grid")
                        .num_columns(2)
                        .spacing([30.0, 6.0])
                        .striped(true)
                        .show(ui, |ui| {
                            let rows: &[(&str, String)] = &[
                                ("Gross Speed (WPM)", format!("{:.1} WPM", result.wpm)),
                                ("Net Speed (WPM)", format!("{:.1} WPM", result.net_wpm)),
                                ("Characters / min (CPM)", format!("{:.1} CPM", result.cpm)),
                                ("Keystrokes / min (KPM)", format!("{:.1} KPM", result.kpm)),
                                ("Accuracy", format!("{:.1}%", result.accuracy_pct)),
                                ("Errors", format!("{:.1}% ({} keystrokes)", result.errors_pct, result.error_keystrokes)),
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
                        ui.add_space(18.0);
                        ui.label(
                            egui::RichText::new(tr(
                                lang,
                                "Perfect! Zero errors and zero slowdowns on every key!",
                                "Sempurna! Nol kesalahan dan nol perlambatan pada semua tombol!",
                            ))
                            .color(Color32::from_rgb(0x16, 0x80, 0x34))
                            .strong()
                            .size(14.5),
                        );
                    } else {
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            egui::Grid::new("res_err_tbl").num_columns(3).spacing([28.0, 5.0]).striped(true).show(ui, |ui| {
                                ui.strong("Key");
                                ui.strong("Errors");
                                ui.strong("Slowdowns");
                                ui.end_row();
                                for (k, errs, dels) in weak {
                                    let disp = match k.as_str() {
                                        " " => "Space".to_string(),
                                        "\n" => "Enter ↵".to_string(),
                                        "\t" => "Tab →".to_string(),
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
            ResultAction::None
        },
        |ui, act| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if has_next {
                    if ui
                        .add_sized([124.0, 30.0], rapid_button(tr(lang, "Go on  ▶", "Lanjut  ▶"), true))
                        .clicked()
                    {
                        *act = ResultAction::GoOn;
                    }
                }
                if ui
                    .add_sized([114.0, 30.0], rapid_button(tr(lang, "Try again", "Ulangi"), false))
                    .clicked()
                {
                    *act = ResultAction::TryAgain;
                }
                if ui
                    .add_sized([114.0, 30.0], rapid_button(tr(lang, "Statistics", "Statistik"), false))
                    .clicked()
                {
                    *act = ResultAction::ViewStatistics;
                }
            });
        },
    );

    if closed {
        return ResultAction::TryAgain;
    }
    action_opt.unwrap_or(ResultAction::None)
}

fn draw_bar(ui: &mut Ui, label: &str, value: &str, frac: f32, fill: Color32) {
    ui.horizontal(|ui| {
        ui.strong(label);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(value);
        });
    });
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(3), Color32::from_rgb(0xE8, 0xEC, 0xF0));
    let w = (rect.width() * frac.clamp(0.0, 1.0)).max(6.0);
    ui.painter().rect_filled(Rect::from_min_size(rect.min, Vec2::new(w, rect.height())), CornerRadius::same(3), fill);
}
