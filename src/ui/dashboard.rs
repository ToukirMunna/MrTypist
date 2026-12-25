use crate::domain::{
    calculate_streaks, AppUsageStat, DailyStat, StreakSummary, TestResult, TypingStats,
};
use crate::services::StorageService;
use crate::ui::theme::{card_frame, format_duration, format_int_commas, ThemeColors};
use chrono::Local;
use eframe::egui::{self, CornerRadius, Mesh, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2};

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
        let top_apps = storage.get_app_stats(4);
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

#[allow(clippy::too_many_arguments)]
pub fn render(
    ui: &mut egui::Ui,
    c: ThemeColors,
    stats: &TypingStats,
    history: &[f32],
    snap: &DashboardSnapshot,
    is_paused: bool,
    daily_goal: i32,
) -> DashboardActions {
    let mut actions = DashboardActions::default();

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(2.0);
        // Header
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Live Typing Overview")
                        .size(22.0)
                        .strong()
                        .color(c.text_primary),
                );
                ui.horizontal(|ui| {
                    let dot = if is_paused {
                        c.idle
                    } else if stats.is_typing {
                        c.accent
                    } else {
                        c.text_muted
                    };
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(rect.center(), 3.5, dot);
                    let status_text = if is_paused {
                        "Tracking paused"
                    } else if stats.is_typing {
                        "Typing live"
                    } else {
                        "Idle · listening globally"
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

        ui.add_space(14.0);

        // Hero Card: Live WPM + Peak + rolling 60s sparkline
        card_frame(c, 12, 22, 18).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("LIVE SPEED")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{}", stats.live_wpm.round() as i32))
                                .size(50.0)
                                .strong()
                                .color(c.text_primary),
                        );
                        ui.vertical(|ui| {
                            ui.add_space(14.0);
                            ui.label(
                                RichText::new("WPM")
                                    .size(14.0)
                                    .strong()
                                    .color(c.text_secondary),
                            );
                            ui.label(
                                RichText::new(format!("{} CPM", stats.live_cpm))
                                    .size(11.0)
                                    .color(c.text_muted),
                            );
                        });
                    });
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.vertical(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            ui.label(
                                RichText::new("SESSION PEAK")
                                    .size(10.0)
                                    .strong()
                                    .color(c.text_muted),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("WPM").size(11.5).color(c.text_secondary));
                            ui.label(
                                RichText::new(format!("{}", stats.peak_wpm.round() as i32))
                                    .size(30.0)
                                    .strong()
                                    .color(c.accent),
                            );
                        });
                    });
                });
            });

            ui.add_space(10.0);
            paint_sparkline(ui, c, history, stats.avg_wpm as f32, stats.is_typing);
        });

        ui.add_space(12.0);

        // 4-card KPI strip
        let gap = 10.0;
        let cw = ((ui.available_width() - gap * 3.0) / 4.0).max(110.0);
        ui.horizontal(|ui| {
            kpi_card(ui, c, cw, "SESSION AVG", &format!("{}", stats.avg_wpm.round() as i32), "WPM");
            ui.add_space(gap);
            kpi_card(ui, c, cw, "ACTIVE TIME", &format_duration(stats.active_seconds), "");
            ui.add_space(gap);
            kpi_card(ui, c, cw, "KEYSTROKES", &format_int_commas(stats.total_keys as i64), "");
            ui.add_space(gap);
            backspace_card(ui, c, cw, stats.backspace_ratio);
        });

        ui.add_space(12.0);

        // 2-column bottom row: Today & Streak | Top Apps & Last Test
        let col_gap = 12.0;
        let half = ((ui.available_width() - col_gap) / 2.0).max(200.0);

        ui.horizontal_top(|ui| {
            // Left column: Today & Streak + Daily Goal
            card_frame(c, 12, 18, 16).show(ui, |ui| {
                ui.set_width((half - 38.0).max(160.0));
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("TODAY & STREAK")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let streak_lbl = format!(
                            "{}d streak · Best {}d",
                            snap.streak.current_streak_days, snap.streak.best_streak_days
                        );
                        ui.label(RichText::new(streak_lbl).size(11.5).strong().color(c.accent));
                    });
                });

                ui.add_space(10.0);

                let today_keys = snap.today.total_keys.max(0);
                let today_mins = snap.today.active_seconds / 60.0;
                let mini_w = (ui.available_width() / 3.0).max(60.0);
                ui.horizontal(|ui| {
                    mini_stat(ui, c, mini_w, "Keys", &format_int_commas(today_keys as i64));
                    mini_stat(ui, c, mini_w, "Active", &format!("{today_mins:.1}m"));
                    mini_stat(ui, c, mini_w, "Peak", &format!("{:.0} WPM", snap.today.peak_wpm));
                });

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);

                // Daily keystroke goal progress
                let goal = daily_goal.max(500);
                let frac = (today_keys as f32 / goal as f32).clamp(0.0, 1.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("DAILY GOAL")
                            .size(10.0)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let small = |ui: &mut egui::Ui, lbl: &str| {
                            ui.add(
                                egui::Button::new(RichText::new(lbl).size(10.5))
                                    .min_size(Vec2::new(20.0, 18.0)),
                            )
                            .clicked()
                        };
                        if small(ui, "+") {
                            actions.goal_delta = 1000;
                        }
                        if small(ui, "-") {
                            actions.goal_delta = -1000;
                        }
                        ui.label(
                            RichText::new(format!(
                                "{} / {}",
                                format_int_commas(today_keys as i64),
                                format_int_commas(goal as i64)
                            ))
                            .size(11.0)
                            .color(c.text_secondary),
                        );
                    });
                });
                ui.add_space(6.0);
                paint_progress_bar(ui, c, frac, c.accent);
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("{:.0}% of daily target", frac * 100.0))
                        .size(11.0)
                        .color(c.text_muted),
                );
            });

            ui.add_space(col_gap);

            // Right column: Top Apps + Last Speed Test
            ui.vertical(|ui| {
                card_frame(c, 12, 18, 14).show(ui, |ui| {
                    ui.set_width((half - 38.0).max(160.0));
                    ui.label(
                        RichText::new("TOP APPS (ALL-TIME)")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(8.0);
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
                                        .size(12.0)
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
                                            .size(11.5)
                                            .strong()
                                            .color(c.accent),
                                    );
                                });
                            });
                            paint_thin_bar(ui, c, bar_frac, c.accent);
                            ui.add_space(5.0);
                        }
                    }
                });

                ui.add_space(10.0);

                // Last Speed Test snapshot card
                card_frame(c, 12, 18, 13).show(ui, |ui| {
                    ui.set_width((half - 38.0).max(160.0));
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
                    ui.add_space(4.0);
                    if let Some(t) = &snap.last_test {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{:.0} WPM", t.net_wpm))
                                    .size(18.0)
                                    .strong()
                                    .color(c.text_primary),
                            );
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(format!(
                                    "{:.1}% acc · {} · {}",
                                    t.accuracy_percent,
                                    t.mode.as_str(),
                                    t.content_type.as_str()
                                ))
                                .size(12.0)
                                .color(c.text_secondary),
                            );
                        });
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

fn kpi_card(ui: &mut egui::Ui, c: ThemeColors, width: f32, label: &str, value: &str, unit: &str) {
    card_frame(c, 10, 14, 12).show(ui, |ui| {
        ui.set_width((width - 30.0).max(70.0));
        ui.label(RichText::new(label).size(10.0).strong().color(c.text_muted));
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(value).size(22.0).strong().color(c.text_primary));
            if !unit.is_empty() {
                ui.label(RichText::new(unit).size(11.5).color(c.text_secondary));
            }
        });
    });
}

fn backspace_card(ui: &mut egui::Ui, c: ThemeColors, width: f32, ratio: f64) {
    let meter_color = if ratio <= 8.0 {
        c.accent
    } else if ratio <= 12.0 {
        c.text_secondary
    } else {
        c.error
    };
    card_frame(c, 10, 14, 12).show(ui, |ui| {
        ui.set_width((width - 30.0).max(70.0));
        ui.label(RichText::new("BACKSPACE RATE").size(10.0).strong().color(c.text_muted));
        ui.add_space(3.0);
        ui.label(
            RichText::new(format!("{ratio:.1}%"))
                .size(22.0)
                .strong()
                .color(c.text_primary),
        );
        ui.add_space(2.0);
        let frac = (ratio as f32 / 25.0).clamp(0.0, 1.0);
        paint_thin_bar(ui, c, frac, meter_color);
    });
}

fn mini_stat(ui: &mut egui::Ui, c: ThemeColors, width: f32, label: &str, value: &str) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.label(RichText::new(label).size(11.0).color(c.text_muted));
        ui.label(RichText::new(value).size(15.5).strong().color(c.text_primary));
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

fn paint_sparkline(
    ui: &mut egui::Ui,
    c: ThemeColors,
    history: &[f32],
    avg_wpm: f32,
    is_typing: bool,
) {
    let height = 58.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, CornerRadius::same(8), c.container);
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, c.outline),
        egui::StrokeKind::Inside,
    );

    let pad_x = 8.0;
    let pad_y = 8.0;
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + pad_x, rect.top() + pad_y),
        Pos2::new(rect.right() - pad_x, rect.bottom() - pad_y),
    );

    let max_val = history
        .iter()
        .copied()
        .fold(avg_wpm.max(60.0), f32::max)
        .max(20.0)
        * 1.12;

    if avg_wpm > 1.0 {
        let ay = inner.bottom() - (avg_wpm / max_val).clamp(0.0, 1.0) * inner.height();
        let dash = 6.0;
        let mut x = inner.left();
        while x < inner.right() {
            let x2 = (x + dash).min(inner.right());
            painter.line_segment(
                [Pos2::new(x, ay), Pos2::new(x2, ay)],
                Stroke::new(1.0_f32, c.outline),
            );
            x += dash * 2.0;
        }
    }

    if history.len() >= 2 {
        let count = history.len();
        let mut pts = Vec::with_capacity(count);
        for (i, &v) in history.iter().enumerate() {
            let t = i as f32 / (count - 1) as f32;
            let x = inner.left() + t * inner.width();
            let y = inner.bottom() - (v / max_val).clamp(0.0, 1.0) * inner.height();
            pts.push(Pos2::new(x, y));
        }

        // Concave-safe triangle strip mesh under the line
        let mut mesh = Mesh::default();
        for i in 0..(pts.len() - 1) {
            let p0 = pts[i];
            let p1 = pts[i + 1];
            let b0 = Pos2::new(p0.x, inner.bottom());
            let b1 = Pos2::new(p1.x, inner.bottom());
            let base = mesh.vertices.len() as u32;
            mesh.colored_vertex(p0, c.accent_soft);
            mesh.colored_vertex(p1, c.accent_soft);
            mesh.colored_vertex(b0, c.accent_soft);
            mesh.colored_vertex(b1, c.accent_soft);
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base + 1, base + 3, base + 2);
        }
        painter.add(Shape::mesh(mesh));
        painter.add(Shape::line(pts.clone(), Stroke::new(1.8_f32, c.accent)));

        if let Some(&last) = pts.last() {
            let dot_col = if is_typing { c.accent } else { c.text_muted };
            painter.circle_filled(last, 3.0, dot_col);
        }
    } else {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "60s rolling WPM graph appears as you type",
            egui::FontId::proportional(11.0),
            c.text_muted,
        );
    }

    resp.on_hover_text(format!("Rolling 60s WPM · Scale max {:.0} WPM", max_val));
}
