use crate::domain::{
    calculate_streaks, AppUsageStat, DailyStat, StreakSummary, TestResult, TypingStats,
};
use crate::services::StorageService;
use crate::ui::theme::{card_frame, format_duration, format_int_commas, ThemeColors};
use chrono::Local;
use eframe::egui::{self, CornerRadius, Rect, RichText, Sense, Stroke, Vec2};

#[derive(Default)]
pub struct DashboardSnapshot {
    pub today: DailyStat,
    pub streak: StreakSummary,
    pub top_apps: Vec<AppUsageStat>,
    pub last_test: Option<TestResult>,
}

impl DashboardSnapshot {
    pub fn load(storage: &StorageService) -> Self {
        let today_str = Local::now().format("%Y-%m-%d").to_string();
        let daily = storage.get_recent_daily_stats(60);
        let today = daily
            .iter()
            .find(|d| d.date == today_str)
            .cloned()
            .unwrap_or_default();
        let streak = calculate_streaks(&daily, Local::now().date_naive());
        let top_apps = storage.get_app_stats(5);
        let last_test = storage.get_recent_tests(1).into_iter().next();
        Self {
            today,
            streak,
            top_apps,
            last_test,
        }
    }
}

#[derive(Default)]
pub struct DashboardActions {
    pub reset_session: bool,
    pub toggle_pause: bool,
    pub open_test: bool,
    pub goal_delta: i32,
}

pub fn render(
    ui: &mut egui::Ui,
    c: ThemeColors,
    stats: &TypingStats,
    snap: &DashboardSnapshot,
    is_paused: bool,
    daily_goal: i32,
) -> DashboardActions {
    let mut actions = DashboardActions::default();

    egui::ScrollArea::vertical().show(ui, |ui| {
        // Header
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Dashboard")
                        .size(22.0)
                        .strong()
                        .color(c.text_primary),
                );
                ui.horizontal(|ui| {
                    let dot = if is_paused { c.idle } else { c.accent };
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 3.5, dot);
                    let status_text = if is_paused {
                        "Tracking paused"
                    } else {
                        "Background tracking active"
                    };
                    ui.label(RichText::new(status_text).size(12.0).color(c.text_secondary));
                });
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(RichText::new("Reset Session").size(12.0)).clicked() {
                    actions.reset_session = true;
                }
                ui.add_space(6.0);
                let pause_label = if is_paused { "Resume" } else { "Pause" };
                let pause_btn = egui::Button::new(
                    RichText::new(pause_label)
                        .size(12.0)
                        .color(if is_paused { c.accent } else { c.text_primary }),
                )
                .fill(if is_paused { c.accent_soft } else { c.container })
                .stroke(Stroke::new(1.0_f32, if is_paused { c.accent } else { c.outline }));
                if ui.add(pause_btn).clicked() {
                    actions.toggle_pause = true;
                }
            });
        });

        ui.add_space(18.0);

        // Row 1: 4 Today KPI cards (strictly equal columns, vertical layout inside each)
        let today_keys = snap.today.total_keys.max(0);
        let today_mins = snap.today.active_seconds / 60.0;
        ui.columns(4, |cols| {
            kpi_card(
                &mut cols[0],
                c,
                "TODAY'S KEYS",
                &format_int_commas(today_keys as i64),
                "",
                c.text_primary,
            );
            kpi_card(
                &mut cols[1],
                c,
                "ACTIVE TODAY",
                &format!("{today_mins:.1}"),
                "min",
                c.text_primary,
            );
            kpi_card(
                &mut cols[2],
                c,
                "TODAY'S PEAK",
                &format!("{:.0}", snap.today.peak_wpm),
                "WPM",
                c.accent,
            );
            kpi_card(
                &mut cols[3],
                c,
                "STREAK",
                &format!("{}", snap.streak.current_streak_days),
                &format!("days (best {})", snap.streak.best_streak_days),
                c.accent,
            );
        });

        ui.add_space(14.0);

        // Row 2: 2 balanced columns
        ui.columns(2, |cols| {
            // Left column: Daily Goal + Current Session
            cols[0].vertical(|ui| {
                card_frame(c, 12, 18, 16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let goal = daily_goal.max(500);
                    let frac = (today_keys as f32 / goal as f32).clamp(0.0, 1.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("DAILY KEYSTROKE GOAL")
                                .size(10.5)
                                .strong()
                                .color(c.text_muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("+").size(11.0))
                                        .min_size(Vec2::new(22.0, 20.0)),
                                )
                                .clicked()
                            {
                                actions.goal_delta = 1000;
                            }
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("-").size(11.0))
                                        .min_size(Vec2::new(22.0, 20.0)),
                                )
                                .clicked()
                            {
                                actions.goal_delta = -1000;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format_int_commas(today_keys as i64))
                                .size(26.0)
                                .strong()
                                .color(c.text_primary),
                        );
                        ui.label(
                            RichText::new(format!("/ {} keys", format_int_commas(goal as i64)))
                                .size(13.0)
                                .color(c.text_secondary),
                        );
                    });
                    ui.add_space(8.0);
                    paint_progress_bar(ui, c, frac, c.accent);
                    ui.add_space(6.0);
                    let pct_text = if frac >= 1.0 {
                        "Goal reached today".to_string()
                    } else {
                        format!("{:.0}% of daily target", frac * 100.0)
                    };
                    ui.label(RichText::new(pct_text).size(11.5).color(c.text_muted));
                });

                ui.add_space(12.0);

                // Current Session summary card
                card_frame(c, 12, 18, 16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("CURRENT SESSION")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(10.0);
                    ui.columns(2, |sc| {
                        mini_stat(
                            &mut sc[0],
                            c,
                            "Session Avg",
                            &format!("{} WPM", stats.avg_wpm.round() as i32),
                        );
                        mini_stat(
                            &mut sc[1],
                            c,
                            "Session Peak",
                            &format!("{} WPM", stats.peak_wpm.round() as i32),
                        );
                    });
                    ui.add_space(10.0);
                    ui.columns(2, |sc| {
                        mini_stat(
                            &mut sc[0],
                            c,
                            "Keystrokes",
                            &format_int_commas(stats.total_keys as i64),
                        );
                        mini_stat(
                            &mut sc[1],
                            c,
                            "Active Time",
                            &format_duration(stats.active_seconds),
                        );
                    });
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(8.0);
                    let ratio = stats.backspace_ratio;
                    let meter_color = if ratio <= 8.0 {
                        c.accent
                    } else if ratio <= 12.0 {
                        c.text_secondary
                    } else {
                        c.error
                    };
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Backspace Rate")
                                .size(11.5)
                                .color(c.text_secondary),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{ratio:.1}%"))
                                    .size(12.0)
                                    .strong()
                                    .color(c.text_primary),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    paint_thin_bar(ui, c, (ratio as f32 / 25.0).clamp(0.0, 1.0), meter_color);
                });

                ui.add_space(12.0);

                // Burst & Pause Rhythm card
                card_frame(c, 12, 18, 14).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("BURST & PAUSE RHYTHM")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(10.0);
                    ui.columns(2, |sc| {
                        mini_stat(
                            &mut sc[0],
                            c,
                            "Avg Burst",
                            &format!("{:.0} keys", stats.avg_burst_keys),
                        );
                        mini_stat(
                            &mut sc[1],
                            c,
                            "Longest Burst",
                            &format!("{} keys", stats.longest_burst_keys),
                        );
                    });
                    ui.add_space(8.0);
                    ui.columns(2, |sc| {
                        mini_stat(
                            &mut sc[0],
                            c,
                            "Pauses",
                            &format!("{}", stats.pause_count),
                        );
                        mini_stat(
                            &mut sc[1],
                            c,
                            "Shortcuts",
                            &format_int_commas(stats.shortcut_count as i64),
                        );
                    });
                });
            });

            // Right column: Top Apps + Last Typing Test
            cols[1].vertical(|ui| {
                card_frame(c, 12, 18, 16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("TOP APPS (ALL-TIME)")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(10.0);
                    if snap.top_apps.is_empty() {
                        ui.label(
                            RichText::new("Start typing in any app to see per-app speed.")
                                .size(12.0)
                                .color(c.text_muted),
                        );
                    } else {
                        let max_keys = snap
                            .top_apps
                            .iter()
                            .map(|a| a.total_keys)
                            .max()
                            .unwrap_or(1)
                            .max(1) as f32;
                        let total_keys = snap
                            .top_apps
                            .iter()
                            .map(|a| a.total_keys as i64)
                            .sum::<i64>()
                            .max(1) as f32;
                        for app in &snap.top_apps {
                            let share = (app.total_keys as f32 / total_keys) * 100.0;
                            let bar_frac = (app.total_keys as f32 / max_keys).clamp(0.04, 1.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&app.app_name)
                                        .size(12.5)
                                        .color(c.text_primary),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{share:.0}%"))
                                            .size(11.0)
                                            .color(c.text_muted),
                                    );
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(format!("{:.0} WPM", app.avg_wpm))
                                            .size(12.0)
                                            .strong()
                                            .color(c.accent),
                                    );
                                });
                            });
                            ui.add_space(2.0);
                            paint_thin_bar(ui, c, bar_frac, c.accent);
                            ui.add_space(8.0);
                        }
                    }
                });

                ui.add_space(12.0);

                // Last Typing Test snapshot card
                card_frame(c, 12, 18, 16).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("LAST TYPING TEST")
                                .size(10.5)
                                .strong()
                                .color(c.text_muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .button(RichText::new("Start Test").size(11.5).color(c.accent))
                                .clicked()
                            {
                                actions.open_test = true;
                            }
                        });
                    });
                    ui.add_space(6.0);
                    if let Some(t) = &snap.last_test {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{:.0} WPM", t.net_wpm))
                                    .size(22.0)
                                    .strong()
                                    .color(c.text_primary),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!("{:.1}% acc", t.accuracy_percent))
                                    .size(13.0)
                                    .color(c.text_secondary),
                            );
                        });
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(format!(
                                "{} · {} · Cons {:.0}%",
                                t.mode.as_str(),
                                t.content_type.as_str(),
                                t.consistency_percent
                            ))
                            .size(11.5)
                            .color(c.text_muted),
                        );
                    } else {
                        ui.label(
                            RichText::new("No completed speed tests yet.")
                                .size(12.0)
                                .color(c.text_muted),
                        );
                    }
                });
            });
        });
    });

    actions
}

fn kpi_card(
    ui: &mut egui::Ui,
    c: ThemeColors,
    label: &str,
    value: &str,
    unit: &str,
    val_color: egui::Color32,
) {
    card_frame(c, 10, 14, 13).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical(|ui| {
            ui.label(RichText::new(label).size(10.0).strong().color(c.text_muted));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(value).size(24.0).strong().color(val_color));
                if !unit.is_empty() {
                    ui.label(RichText::new(unit).size(11.5).color(c.text_secondary));
                }
            });
        });
    });
}

fn mini_stat(ui: &mut egui::Ui, c: ThemeColors, label: &str, value: &str) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).size(11.0).color(c.text_muted));
        ui.add_space(2.0);
        ui.label(RichText::new(value).size(16.0).strong().color(c.text_primary));
    });
}

fn paint_progress_bar(ui: &mut egui::Ui, c: ThemeColors, frac: f32, fill: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), c.container);
    if frac > 0.005 {
        let w = (rect.width() * frac).max(6.0);
        let filled = Rect::from_min_size(rect.min, Vec2::new(w, rect.height()));
        ui.painter().rect_filled(filled, CornerRadius::same(4), fill);
    }
}

fn paint_thin_bar(ui: &mut egui::Ui, c: ThemeColors, frac: f32, fill: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 4.0), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(2), c.container);
    if frac > 0.005 {
        let w = (rect.width() * frac).max(4.0);
        let filled = Rect::from_min_size(rect.min, Vec2::new(w, rect.height()));
        ui.painter().rect_filled(filled, CornerRadius::same(2), fill);
    }
}
