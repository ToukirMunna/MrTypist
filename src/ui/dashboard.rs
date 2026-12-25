use crate::domain::TypingStats;
use crate::ui::theme::{card_frame, format_duration, format_int_commas, ThemeColors};
use eframe::egui::{self, RichText, Vec2};

pub fn render(
    ui: &mut egui::Ui,
    c: ThemeColors,
    stats: &TypingStats,
    today_summary: &str,
    on_reset: &mut bool,
) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Live Typing Overview")
                        .size(22.0)
                        .strong()
                        .color(c.text_primary),
                );
                ui.label(
                    RichText::new(today_summary)
                        .size(12.5)
                        .color(c.text_secondary),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(RichText::new("Reset Session").size(12.5)).clicked() {
                    *on_reset = true;
                }
            });
        });

        ui.add_space(16.0);

        // Hero live speed card
        card_frame(c, 12, 24, 20).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let dot_color = if stats.is_typing { c.accent } else { c.idle };
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(9.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 4.0, dot_color);
                        ui.label(
                            RichText::new("LIVE TYPING SPEED")
                                .size(11.0)
                                .strong()
                                .color(c.text_muted),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{}", stats.live_wpm.round() as i32))
                                .size(54.0)
                                .strong()
                                .color(c.text_primary),
                        );
                        ui.label(
                            RichText::new("WPM")
                                .size(15.0)
                                .strong()
                                .color(c.text_secondary),
                        );
                    });
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            ui.label(
                                RichText::new("SESSION PEAK")
                                    .size(10.5)
                                    .strong()
                                    .color(c.text_muted),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("WPM")
                                    .size(12.0)
                                    .color(c.text_secondary),
                            );
                            ui.label(
                                RichText::new(format!("{}", stats.peak_wpm.round() as i32))
                                    .size(32.0)
                                    .strong()
                                    .color(c.accent),
                            );
                        });
                    });
                });
            });
        });

        ui.add_space(14.0);

        let gap = 10.0;
        let col_w = ((ui.available_width() - gap * 2.0) / 3.0).max(120.0);
        let cadence = if stats.avg_inter_key_ms > 0.0 {
            format!("{:.0} ms", stats.avg_inter_key_ms)
        } else {
            "--".to_string()
        };

        ui.horizontal(|ui| {
            metric_card(ui, c, col_w, "SESSION AVG", &format!("{}", stats.avg_wpm.round() as i32), "WPM");
            ui.add_space(gap);
            metric_card(ui, c, col_w, "LIVE THROUGHPUT", &format!("{}", stats.live_cpm), "CPM");
            ui.add_space(gap);
            metric_card(ui, c, col_w, "ACTIVE TIME", &format_duration(stats.active_seconds), "");
        });

        ui.add_space(10.0);

        ui.horizontal(|ui| {
            metric_card(ui, c, col_w, "KEYSTROKES", &format_int_commas(stats.total_keys as i64), "");
            ui.add_space(gap);
            metric_card(ui, c, col_w, "BACKSPACE RATIO", &format!("{:.1}%", stats.backspace_ratio), "");
            ui.add_space(gap);
            metric_card(ui, c, col_w, "AVG KEY CADENCE", &cadence, "");
        });

        ui.add_space(14.0);

        card_frame(c, 10, 16, 14).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("TYPING FLOW & BURSTS (SESSION)")
                    .size(10.5)
                    .strong()
                    .color(c.text_muted),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "Avg burst: {:.0} keys  |  Longest: {} keys  |  Pauses: {}",
                    stats.avg_burst_keys, stats.longest_burst_keys, stats.pause_count
                ))
                .monospace()
                .size(12.5)
                .color(c.text_secondary),
            );
        });

        ui.add_space(10.0);

        card_frame(c, 10, 16, 14).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("KEY CATEGORY BREAKDOWN (SESSION)")
                    .size(10.5)
                    .strong()
                    .color(c.text_muted),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(format!(
                    "Letters {}  |  Digits {}  |  Punct {}  |  Space {}  |  Bksp {}",
                    stats.letters_count,
                    stats.digits_count,
                    stats.punctuation_count,
                    stats.whitespace_count,
                    stats.backspace_count
                ))
                .monospace()
                .size(12.5)
                .color(c.text_secondary),
            );
        });
    });
}

fn metric_card(ui: &mut egui::Ui, c: ThemeColors, width: f32, label: &str, value: &str, unit: &str) {
    card_frame(c, 10, 16, 14).show(ui, |ui| {
        ui.set_width((width - 34.0).max(80.0));
        ui.label(RichText::new(label).size(10.5).strong().color(c.text_muted));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(value).size(24.0).strong().color(c.text_primary));
            if !unit.is_empty() {
                ui.label(RichText::new(unit).size(12.0).color(c.text_secondary));
            }
        });
    });
}
