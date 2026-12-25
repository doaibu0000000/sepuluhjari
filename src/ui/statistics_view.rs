use crate::model::{LanguageCode, LessonResult, OverallRating};
use egui::{Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, epaint::PathShape};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsChartMode {
    Wpm,
    Accuracy,
    Slowdown,
}

pub enum StatsAction {
    None,
    ClearHistory,
    ExportCsv,
}

const HEATMAP_ROWS: [&[char]; 4] = [
    &['1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '-', '='],
    &['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p', '[', ']'],
    &['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', ';', '\''],
    &['z', 'x', 'c', 'v', 'b', 'n', 'm', ',', '.', '/'],
];

pub fn show_statistics_view(
    ui: &mut Ui,
    student_name: &str,
    results: &[LessonResult],
    lang: LanguageCode,
    chart_mode: &mut StatsChartMode,
) -> StatsAction {
    let mut action = StatsAction::None;

    egui::Frame::NONE
        .fill(Color32::from_rgb(0xF3, 0xF5, 0xF8))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            // Header
            ui.horizontal(|ui| {
                let heading = if lang == LanguageCode::En {
                    format!("Student Statistics  —  {student_name}")
                } else {
                    format!("Statistik Siswa  —  {student_name}")
                };
                ui.heading(egui::RichText::new(heading).strong().size(18.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !results.is_empty() {
                        if ui.button(if lang == LanguageCode::En { "Clear History" } else { "Hapus Riwayat" }).clicked() {
                            action = StatsAction::ClearHistory;
                        }
                        if ui.button(if lang == LanguageCode::En { "Export CSV..." } else { "Ekspor CSV..." }).clicked() {
                            action = StatsAction::ExportCsv;
                        }
                    }
                });
            });
            ui.add_space(10.0);

            // KPI Strip
            let count = results.len();
            let avg_wpm = if count > 0 { results.iter().map(|r| r.wpm).sum::<f32>() / count as f32 } else { 0.0 };
            let best_wpm = results.iter().map(|r| r.wpm).fold(0.0_f32, f32::max);
            let avg_acc = if count > 0 { results.iter().map(|r| r.accuracy_pct).sum::<f32>() / count as f32 } else { 0.0 };
            let total_sec: f32 = results.iter().map(|r| r.duration_sec).sum();

            ui.columns(5, |cols| {
                kpi_card(&mut cols[0], if lang == LanguageCode::En { "AVG WPM" } else { "RATA WPM" }, &format!("{:.1}", avg_wpm), Color32::from_rgb(0x16, 0x80, 0x34));
                kpi_card(&mut cols[1], if lang == LanguageCode::En { "BEST WPM" } else { "WPM TERBAIK" }, &format!("{:.1}", best_wpm), Color32::from_rgb(0x1D, 0x4E, 0xD8));
                kpi_card(&mut cols[2], if lang == LanguageCode::En { "AVG ACCURACY" } else { "AKURASI" }, &format!("{:.1}%", avg_acc), Color32::from_rgb(0xB4, 0x53, 0x09));
                kpi_card(&mut cols[3], if lang == LanguageCode::En { "TIME SPENT" } else { "TOTAL WAKTU" }, &format!("{}m {}s", (total_sec as u32) / 60, (total_sec as u32) % 60), Color32::from_rgb(0x33, 0x41, 0x55));
                kpi_card(&mut cols[4], if lang == LanguageCode::En { "SESSIONS" } else { "SESI SELESAI" }, &format!("{count}"), Color32::from_rgb(0x33, 0x41, 0x55));
            });

            ui.add_space(12.0);

            if results.is_empty() {
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0xDC, 0xE1, 0xE7)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(32))
                    .show(ui, |ui| {
                        ui.centered_and_justified(|ui| {
                            ui.label(
                                egui::RichText::new(if lang == LanguageCode::En {
                                    "No sessions completed yet. Finish a lesson to unlock progress charts and per-key heatmaps!"
                                } else {
                                    "Belum ada riwayat latihan. Selesaikan satu pelajaran untuk melihat grafik perkembangan & peta akurasi tombol!"
                                })
                                .color(Color32::from_rgb(0x64, 0x74, 0x8B))
                                .size(14.5),
                            );
                        });
                    });
                return;
            }

            egui::ScrollArea::vertical().show(ui, |ui| {
                // Row 1: Progress Chart + Per-Key Heatmap
                ui.columns(2, |cols| {
                    // Progress Chart Card
                    egui::Frame::NONE
                        .fill(Color32::WHITE)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0xDC, 0xE1, 0xE7)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::same(12))
                        .show(&mut cols[0], |ui| {
                            ui.horizontal(|ui| {
                                ui.strong(if lang == LanguageCode::En { "Progress Diagram" } else { "Grafik Perkembangan" });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.selectable_value(chart_mode, StatsChartMode::Slowdown, "Slowdown");
                                    ui.selectable_value(chart_mode, StatsChartMode::Accuracy, "Accuracy");
                                    ui.selectable_value(chart_mode, StatsChartMode::Wpm, "WPM");
                                });
                            });
                            ui.add_space(6.0);
                            draw_progress_chart(ui, results, *chart_mode);
                        });

                    // Per-Key Accuracy Heatmap Card
                    egui::Frame::NONE
                        .fill(Color32::WHITE)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0xDC, 0xE1, 0xE7)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::same(12))
                        .show(&mut cols[1], |ui| {
                            ui.strong(if lang == LanguageCode::En { "Per-Key Accuracy Heatmap" } else { "Peta Akurasi Tombol" });
                            ui.add_space(6.0);
                            draw_key_heatmap(ui, results);
                        });
                });

                ui.add_space(12.0);

                // Row 2: Full Session History Table
                egui::Frame::NONE
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0xDC, 0xE1, 0xE7)))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.strong(if lang == LanguageCode::En { "Session History" } else { "Riwayat Sesi" });
                        ui.add_space(8.0);
                        egui::Grid::new("stats_table")
                            .num_columns(7)
                            .spacing([18.0, 6.0])
                            .striped(true)
                            .show(ui, |ui| {
                                ui.strong(if lang == LanguageCode::En { "Date" } else { "Tanggal" });
                                ui.strong(if lang == LanguageCode::En { "Course / Lesson" } else { "Kursus / Pelajaran" });
                                ui.strong("WPM");
                                ui.strong("Net");
                                ui.strong("Acc %");
                                ui.strong("Slow %");
                                ui.strong(if lang == LanguageCode::En { "Rating" } else { "Nilai" });
                                ui.end_row();

                                for r in results.iter().rev() {
                                    let dt = chrono::DateTime::from_timestamp(r.timestamp, 0)
                                        .map(|d| d.format("%d %b %H:%M").to_string())
                                        .unwrap_or_default();
                                    ui.label(dt);
                                    ui.label(format!("{} — {}", r.course_name, r.lesson_label));
                                    ui.strong(format!("{:.0}", r.wpm));
                                    ui.label(format!("{:.0}", r.net_wpm));
                                    ui.label(format!("{:.1}%", r.accuracy_pct));
                                    ui.label(format!("{:.1}%", r.slowdown_pct));
                                    let rc = match r.rating {
                                        OverallRating::Excellent => Color32::from_rgb(0x16, 0x80, 0x34),
                                        OverallRating::Good => Color32::from_rgb(0x1D, 0x4E, 0xD8),
                                        OverallRating::Ok => Color32::from_rgb(0xB4, 0x62, 0x06),
                                        OverallRating::CouldBeBetter => Color32::from_rgb(0xC6, 0x28, 0x28),
                                    };
                                    ui.colored_label(rc, r.rating.label(lang));
                                    ui.end_row();
                                }
                            });
                    });
            });
        });

    action
}

fn kpi_card(ui: &mut Ui, label: &str, value: &str, color: Color32) {
    egui::Frame::NONE
        .fill(Color32::WHITE)
        .stroke(Stroke::new(1.0, Color32::from_rgb(0xDC, 0xE1, 0xE7)))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(egui::RichText::new(label).size(11.0).color(Color32::from_rgb(0x64, 0x74, 0x8B)).strong());
            ui.label(egui::RichText::new(value).size(22.0).color(color).strong());
        });
}

fn draw_progress_chart(ui: &mut Ui, results: &[LessonResult], mode: StatsChartMode) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 175.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(0xFA, 0xFB, 0xFC));

    let recent = if results.len() > 20 { &results[results.len() - 20..] } else { results };
    let max_val = match mode {
        StatsChartMode::Wpm => recent.iter().map(|r| r.wpm).fold(40.0_f32, f32::max),
        StatsChartMode::Accuracy | StatsChartMode::Slowdown => 100.0,
    };
    let stroke_col = match mode {
        StatsChartMode::Wpm => Color32::from_rgb(0x1E, 0x82, 0xE6),
        StatsChartMode::Accuracy => Color32::from_rgb(0x26, 0xA6, 0x38),
        StatsChartMode::Slowdown => Color32::from_rgb(0xE8, 0x8A, 0x16),
    };

    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + 34.0, rect.top() + 12.0),
        Pos2::new(rect.right() - 12.0, rect.bottom() - 16.0),
    );

    for step in 0..=4 {
        let frac = step as f32 / 4.0;
        let y = plot.bottom() - frac * plot.height();
        p.line_segment([Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)], Stroke::new(1.0, Color32::from_rgb(0xE5, 0xE9, 0xEF)));
        p.text(
            Pos2::new(plot.left() - 6.0, y),
            Align2::RIGHT_CENTER,
            format!("{:.0}", frac * max_val),
            FontId::proportional(10.0),
            Color32::from_rgb(0x64, 0x74, 0x8B),
        );
    }

    let pts: Vec<Pos2> = recent
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let x = if recent.len() == 1 {
                plot.center().x
            } else {
                plot.left() + (i as f32 / (recent.len() - 1) as f32) * plot.width()
            };
            let v = match mode {
                StatsChartMode::Wpm => r.wpm,
                StatsChartMode::Accuracy => r.accuracy_pct,
                StatsChartMode::Slowdown => r.slowdown_pct,
            };
            let y = plot.bottom() - (v / max_val).clamp(0.0, 1.0) * plot.height();
            Pos2::new(x, y)
        })
        .collect();

    if pts.len() > 1 {
        p.add(Shape::Path(PathShape::line(pts.clone(), Stroke::new(2.4, stroke_col))));
    }
    for pt in pts {
        p.circle_filled(pt, 4.0, Color32::WHITE);
        p.circle_stroke(pt, 4.0, Stroke::new(2.2, stroke_col));
    }
}

fn draw_key_heatmap(ui: &mut Ui, results: &[LessonResult]) {
    let mut agg: HashMap<char, (u32, u32)> = HashMap::new();
    for r in results {
        for (k, st) in &r.key_stats {
            if let Some(ch) = k.chars().next() {
                let entry = agg.entry(ch.to_ascii_lowercase()).or_insert((0, 0));
                entry.0 += st.hits;
                entry.1 += st.errors;
            }
        }
    }

    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 175.0), Sense::hover());
    let p = ui.painter_at(rect);
    let cell = ((rect.width() - 40.0) / 13.0).clamp(22.0, 32.0);
    let gap = 3.0;

    for (r_idx, row) in HEATMAP_ROWS.iter().enumerate() {
        let indent = r_idx as f32 * (cell * 0.38);
        for (c_idx, &ch) in row.iter().enumerate() {
            let x = rect.left() + 8.0 + indent + c_idx as f32 * (cell + gap);
            let y = rect.top() + 10.0 + r_idx as f32 * (cell + gap);
            let kr = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(cell));

            let (bg, fg) = match agg.get(&ch) {
                Some(&(hits, errs)) if hits + errs > 0 => {
                    let acc = hits as f32 * 100.0 / (hits + errs) as f32;
                    if acc >= 95.0 {
                        (Color32::from_rgb(0x86, 0xEF, 0xAC), Color32::from_rgb(0x14, 0x53, 0x2D))
                    } else if acc >= 85.0 {
                        (Color32::from_rgb(0xFD, 0xE0, 0x47), Color32::from_rgb(0x71, 0x3F, 0x12))
                    } else {
                        (Color32::from_rgb(0xFC, 0xA5, 0xA5), Color32::from_rgb(0x7F, 0x1D, 0x1D))
                    }
                }
                _ => (Color32::from_rgb(0xEE, 0xF1, 0xF5), Color32::from_rgb(0x64, 0x74, 0x8B)),
            };

            p.rect(kr, CornerRadius::same(3), bg, Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 0, 0, 25)), StrokeKind::Inside);
            p.text(kr.center(), Align2::CENTER_CENTER, ch.to_ascii_uppercase().to_string(), FontId::proportional(11.5), fg);
        }
    }

    let leg_y = rect.bottom() - 12.0;
    p.text(
        Pos2::new(rect.left() + 8.0, leg_y),
        Align2::LEFT_CENTER,
        "Green >=95%   |   Yellow 85-94%   |   Red <85%   |   Grey Untested",
        FontId::proportional(11.0),
        Color32::from_rgb(0x55, 0x60, 0x70),
    );
}
