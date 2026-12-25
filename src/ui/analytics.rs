use crate::domain::{calculate_streaks, AppUsageStat, DailyStat, HourlyStat, TestResult, WeakKeyStat};
use crate::services::StorageService;
use crate::ui::theme::{card_frame, format_int_commas, ThemeColors};
use chrono::{Datelike, Duration as ChronoDuration, Local, NaiveDate};
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AnalyticsRange {
    Days7,
    Days30,
    Days90,
    All,
}

impl AnalyticsRange {
    fn label(self) -> &'static str {
        match self {
            Self::Days7 => "7D",
            Self::Days30 => "30D",
            Self::Days90 => "90D",
            Self::All => "ALL",
        }
    }

    fn max_days(self) -> Option<usize> {
        match self {
            Self::Days7 => Some(7),
            Self::Days30 => Some(30),
            Self::Days90 => Some(90),
            Self::All => None,
        }
    }
}

pub struct AnalyticsView {
    range: AnalyticsRange,
    all_daily: Vec<DailyStat>,
    daily_filtered: Vec<DailyStat>,
    heatmap_map: HashMap<NaiveDate, DailyStat>,
    heatmap_max_keys: i32,
    hourly: Vec<HourlyStat>,
    apps: Vec<AppUsageStat>,
    weak_keys: Vec<WeakKeyStat>,
    tests: Vec<TestResult>,
    range_keys: String,
    range_hours: String,
    range_peak: String,
    avg_bk_rate: String,
    peak_hour_label: String,
    streak_text: String,
    week_delta_text: String,
    long_term_cadence: String,
    category_mix_text: String,
}

impl AnalyticsView {
    pub fn new(storage: &StorageService) -> Self {
        let mut v = Self {
            range: AnalyticsRange::Days30,
            all_daily: Vec::new(),
            daily_filtered: Vec::new(),
            heatmap_map: HashMap::new(),
            heatmap_max_keys: 1,
            hourly: Vec::new(),
            apps: Vec::new(),
            weak_keys: Vec::new(),
            tests: Vec::new(),
            range_keys: "0".into(),
            range_hours: "0.0 hrs".into(),
            range_peak: "0 WPM".into(),
            avg_bk_rate: "0.0%".into(),
            peak_hour_label: "--".into(),
            streak_text: "0d (Best 0d)".into(),
            week_delta_text: "--".into(),
            long_term_cadence: "--".into(),
            category_mix_text: "Letters 0%  |  Digits 0%  |  Punct 0%  |  Space 0%".into(),
        };
        v.load(storage);
        v
    }

    pub fn load(&mut self, storage: &StorageService) {
        self.all_daily = storage.get_recent_daily_stats(3650);

        self.heatmap_map.clear();
        self.heatmap_max_keys = 1;
        for d in &self.all_daily {
            if let Ok(dt) = NaiveDate::parse_from_str(&d.date, "%Y-%m-%d") {
                if d.total_keys > self.heatmap_max_keys {
                    self.heatmap_max_keys = d.total_keys;
                }
                self.heatmap_map.insert(dt, d.clone());
            }
        }

        let streaks = calculate_streaks(&self.all_daily, Local::now().date_naive());
        self.streak_text = format!(
            "{}d (Best {}d)",
            streaks.current_streak_days, streaks.best_streak_days
        );
        self.week_delta_text = if streaks.last_week_avg_wpm > 0.0 {
            let sign = if streaks.week_delta_percent >= 0.0 { "+" } else { "" };
            format!(
                "{:.0} WPM ({sign}{:.0}%)",
                streaks.this_week_avg_wpm, streaks.week_delta_percent
            )
        } else {
            format!("{:.0} WPM", streaks.this_week_avg_wpm)
        };

        self.hourly = storage.get_hourly_stats();
        let best_hour = self.hourly.iter().max_by(|a, b| {
            a.peak_wpm
                .partial_cmp(&b.peak_wpm)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        self.peak_hour_label = match best_hour {
            Some(h) if h.total_keys > 0 => format!("{:02}:00 ({:.0} WPM)", h.hour, h.peak_wpm),
            _ => "--".into(),
        };

        self.apps = storage.get_app_stats(8);
        self.weak_keys = storage.get_top_weak_keys(8);
        self.tests = storage.get_recent_tests(15);

        self.recompute_range();
    }

    fn recompute_range(&mut self) {
        self.daily_filtered = match self.range.max_days() {
            Some(n) => {
                let start = self.all_daily.len().saturating_sub(n);
                self.all_daily[start..].to_vec()
            }
            None => self.all_daily.clone(),
        };

        let total_keys: i64 = self.daily_filtered.iter().map(|d| d.total_keys as i64).sum();
        let total_bk: i64 = self.daily_filtered.iter().map(|d| d.backspace_keys as i64).sum();
        let total_sec: f64 = self.daily_filtered.iter().map(|d| d.active_seconds).sum();
        let peak = self
            .daily_filtered
            .iter()
            .map(|d| d.peak_wpm)
            .fold(0.0f64, f64::max);

        self.range_keys = format_int_commas(total_keys);
        self.range_hours = format!("{:.1} hrs", total_sec / 3600.0);
        self.range_peak = format!("{peak:.0} WPM");
        self.avg_bk_rate = if total_keys > 0 {
            format!("{:.1}%", (total_bk as f64 * 100.0) / total_keys as f64)
        } else {
            "0.0%".into()
        };

        let cad_days: Vec<f64> = self
            .daily_filtered
            .iter()
            .filter(|d| d.avg_cadence_ms > 0.0)
            .map(|d| d.avg_cadence_ms)
            .collect();
        self.long_term_cadence = if cad_days.is_empty() {
            "--".into()
        } else {
            format!("{:.0} ms", cad_days.iter().sum::<f64>() / cad_days.len() as f64)
        };

        let let_k: i64 = self.daily_filtered.iter().map(|d| d.letters_keys as i64).sum();
        let dig_k: i64 = self.daily_filtered.iter().map(|d| d.digits_keys as i64).sum();
        let pun_k: i64 = self.daily_filtered.iter().map(|d| d.punct_keys as i64).sum();
        let ws_k: i64 = self.daily_filtered.iter().map(|d| d.whitespace_keys as i64).sum();
        let cat_total = (let_k + dig_k + pun_k + ws_k).max(1) as f64;
        self.category_mix_text = format!(
            "Letters {:.0}%  |  Digits {:.0}%  |  Punct {:.0}%  |  Space {:.0}%",
            let_k as f64 * 100.0 / cat_total,
            dig_k as f64 * 100.0 / cat_total,
            pun_k as f64 * 100.0 / cat_total,
            ws_k as f64 * 100.0 / cat_total
        );
    }

    pub fn render(&mut self, ui: &mut egui::Ui, c: ThemeColors, storage: &StorageService) {
        let range_lbl = self.range.label();

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Typing Behavior & Analytics")
                            .size(22.0)
                            .strong()
                            .color(c.text_primary),
                    );
                    ui.label(
                        RichText::new("Streaks, activity heatmap, per-app speeds, weak keys, and history.")
                            .size(12.5)
                            .color(c.text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new("Refresh").size(12.5)).clicked() {
                        self.load(storage);
                    }
                    ui.add_space(8.0);
                    for r in [
                        AnalyticsRange::All,
                        AnalyticsRange::Days90,
                        AnalyticsRange::Days30,
                        AnalyticsRange::Days7,
                    ] {
                        let sel = self.range == r;
                        let btn = egui::Button::new(
                            RichText::new(r.label())
                                .size(11.5)
                                .color(if sel { c.accent } else { c.text_primary }),
                        )
                        .fill(if sel { c.accent_soft } else { c.container })
                        .stroke(Stroke::new(1.0_f32, if sel { c.accent } else { c.outline }))
                        .corner_radius(CornerRadius::same(6));
                        if ui.add(btn).clicked() && self.range != r {
                            self.range = r;
                            self.recompute_range();
                        }
                    }
                });
            });

            ui.add_space(16.0);

            ui.columns(4, |cols| {
                kpi(&mut cols[0], c, "STREAK", &self.streak_text, c.accent);
                kpi(&mut cols[1], c, "WEEK VS LAST", &self.week_delta_text, c.text_primary);
                kpi(&mut cols[2], c, "AVG CADENCE", &self.long_term_cadence, c.text_primary);
                kpi(&mut cols[3], c, "FASTEST HOUR", &self.peak_hour_label, c.text_primary);
            });
            ui.add_space(8.0);
            ui.columns(4, |cols| {
                kpi(&mut cols[0], c, &format!("{range_lbl} KEYS"), &self.range_keys, c.text_primary);
                kpi(&mut cols[1], c, "ACTIVE TIME", &self.range_hours, c.text_primary);
                kpi(&mut cols[2], c, "BEST PEAK", &self.range_peak, c.accent);
                kpi(&mut cols[3], c, "BACKSPACE RATE", &self.avg_bk_rate, c.text_primary);
            });

            ui.add_space(12.0);

            // Activity heatmap (last 26 weeks)
            card_frame(c, 12, 18, 14).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("ACTIVITY HEATMAP (LAST 26 WEEKS)")
                                .size(10.5)
                                .strong()
                                .color(c.text_muted),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new("More").size(10.0).color(c.text_muted));
                            for alpha in [255u8, 180, 115, 60, 0] {
                                let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                                let col = if alpha == 0 {
                                    c.container
                                } else {
                                    Color32::from_rgba_unmultiplied(
                                        c.accent.r(),
                                        c.accent.g(),
                                        c.accent.b(),
                                        alpha,
                                    )
                                };
                                ui.painter().rect_filled(r, CornerRadius::same(2), col);
                            }
                            ui.label(RichText::new("Less").size(10.0).color(c.text_muted));
                        });
                    });
                    ui.add_space(8.0);
                    render_activity_heatmap(
                        ui,
                        c,
                        &self.heatmap_map,
                        self.heatmap_max_keys,
                        26,
                    );
                });
            });

            ui.add_space(12.0);

            card_frame(c, 10, 16, 12).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!("{range_lbl} KEY CATEGORY MIX"))
                            .size(10.0)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(&self.category_mix_text)
                            .monospace()
                            .size(12.0)
                            .color(c.text_secondary),
                    );
                });
            });

            ui.add_space(12.0);

            // Speed by app & weak keys
            ui.columns(2, |cols| {
                card_frame(c, 12, 16, 14).show(&mut cols[0], |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("SPEED BY APP (ZERO-KEYLOGGING)")
                                .size(10.5)
                                .strong()
                                .color(c.text_muted),
                        );
                        ui.add_space(6.0);
                        if self.apps.is_empty() {
                            ui.label(RichText::new("No app activity yet.").size(12.0).color(c.text_muted));
                        } else {
                            for app in &self.apps {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(&app.app_name).size(12.0).color(c.text_primary));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} keys",
                                                format_int_commas(app.total_keys as i64)
                                            ))
                                            .size(11.5)
                                            .color(c.text_muted),
                                        );
                                        ui.add_space(8.0);
                                        ui.label(
                                            RichText::new(format!("{:.0} avg", app.avg_wpm))
                                                .size(12.0)
                                                .strong()
                                                .color(c.accent),
                                        );
                                    });
                                });
                                ui.separator();
                            }
                        }
                    });
                });

                card_frame(c, 12, 16, 14).show(&mut cols[1], |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("WEAK KEYS (FROM TYPING TESTS)")
                                .size(10.5)
                                .strong()
                                .color(c.text_muted),
                        );
                        ui.add_space(6.0);
                        if self.weak_keys.is_empty() {
                            ui.label(
                                RichText::new("No weak keys recorded yet.")
                                    .size(12.0)
                                    .color(c.text_muted),
                            );
                        } else {
                            for wk in &self.weak_keys {
                                ui.horizontal(|ui| {
                                    let k = if wk.key == ' ' {
                                        "Space".to_string()
                                    } else {
                                        wk.key.to_string()
                                    };
                                    ui.label(
                                        RichText::new(k)
                                            .monospace()
                                            .size(13.0)
                                            .strong()
                                            .color(c.text_primary),
                                    );
                                    ui.add_space(10.0);
                                    ui.label(
                                        RichText::new(format!("{} misses", wk.errors))
                                            .size(12.0)
                                            .color(c.text_secondary),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format!("{:.0}% err", wk.error_rate_percent))
                                                .size(12.0)
                                                .strong()
                                                .color(c.error),
                                        );
                                    });
                                });
                                ui.separator();
                            }
                        }
                    });
                });
            });

            ui.add_space(12.0);

            // Daily volume bars
            card_frame(c, 12, 18, 14).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(format!("DAILY KEYSTROKE VOLUME ({range_lbl})"))
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(10.0);
                    let max_daily = self
                        .daily_filtered
                        .iter()
                        .map(|d| d.total_keys)
                        .max()
                        .unwrap_or(1)
                        .max(1) as f32;
                    let bar_w = if self.daily_filtered.len() > 45 {
                        10.0
                    } else if self.daily_filtered.len() > 20 {
                        16.0
                    } else {
                        26.0
                    };
                    let gap = if self.daily_filtered.len() > 45 { 4.0 } else { 8.0 };
                    let items: Vec<(String, f32, String)> = self
                        .daily_filtered
                        .iter()
                        .map(|d| {
                            let lbl = if d.date.len() >= 10 {
                                if self.daily_filtered.len() > 45 {
                                    d.date[8..].to_string()
                                } else {
                                    d.date[5..].to_string()
                                }
                            } else {
                                d.date.clone()
                            };
                            let tip = format!(
                                "{}: {} keys | Peak {:.0} WPM",
                                d.date,
                                format_int_commas(d.total_keys as i64),
                                d.peak_wpm
                            );
                            (lbl, d.total_keys as f32 / max_daily, tip)
                        })
                        .collect();
                    render_bar_chart(ui, &items, bar_w, gap, 110.0, c.accent, c.text_muted);
                });
            });

            ui.add_space(12.0);

            // 24-hour bars
            card_frame(c, 12, 18, 14).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("ACTIVITY BY HOUR OF DAY (00-23)")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(10.0);
                    let max_hr = self
                        .hourly
                        .iter()
                        .map(|h| h.total_keys)
                        .max()
                        .unwrap_or(1)
                        .max(1) as f32;
                    let items: Vec<(String, f32, String)> = self
                        .hourly
                        .iter()
                        .map(|h| {
                            let lbl = format!("{:02}", h.hour);
                            let tip = format!(
                                "{:02}:00 - {} keys | Peak {:.0} WPM",
                                h.hour,
                                format_int_commas(h.total_keys as i64),
                                h.peak_wpm
                            );
                            (lbl, h.total_keys as f32 / max_hr, tip)
                        })
                        .collect();
                    render_bar_chart(ui, &items, 16.0, 6.0, 90.0, c.text_secondary, c.text_muted);
                });
            });

            ui.add_space(12.0);

            // Recent typing tests
            card_frame(c, 12, 18, 14).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("RECENT TYPING TESTS")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(6.0);
                    if self.tests.is_empty() {
                        ui.label(
                            RichText::new("No completed typing tests yet.")
                                .size(12.0)
                                .color(c.text_muted),
                        );
                    } else {
                        for t in &self.tests {
                            ui.horizontal(|ui| {
                                ui.add_sized(
                                    [90.0, 20.0],
                                    egui::Label::new(
                                        RichText::new(t.mode.as_str()).size(12.0).color(c.text_secondary),
                                    ),
                                );
                                ui.add_sized(
                                    [85.0, 20.0],
                                    egui::Label::new(
                                        RichText::new(t.content_type.as_str())
                                            .size(12.0)
                                            .color(c.text_muted),
                                    ),
                                );
                                ui.add_sized(
                                    [90.0, 20.0],
                                    egui::Label::new(
                                        RichText::new(format!("{:.0} WPM", t.net_wpm))
                                            .size(12.0)
                                            .strong()
                                            .color(c.accent),
                                    ),
                                );
                                ui.add_sized(
                                    [90.0, 20.0],
                                    egui::Label::new(
                                        RichText::new(format!("{:.1}% acc", t.accuracy_percent))
                                            .size(12.0)
                                            .color(c.text_primary),
                                    ),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("Cons {:.0}%", t.consistency_percent))
                                            .size(12.0)
                                            .color(c.text_muted),
                                    );
                                });
                            });
                            ui.separator();
                        }
                    }
                });
            });
        });
    }
}

fn render_activity_heatmap(
    ui: &mut egui::Ui,
    c: ThemeColors,
    map: &HashMap<NaiveDate, DailyStat>,
    max_keys: i32,
    weeks: usize,
) {
    let today = Local::now().date_naive();
    let days_from_mon = today.weekday().num_days_from_monday() as i64;
    let current_week_start = today - ChronoDuration::days(days_from_mon);
    let grid_start = current_week_start - ChronoDuration::days((weeks as i64 - 1) * 7);

    let cell = 13.0_f32;
    let gap = 3.0_f32;
    let label_w = 28.0_f32;
    let month_h = 15.0_f32;
    let total_w = label_w + weeks as f32 * (cell + gap);
    let total_h = month_h + 7.0 * (cell + gap);

    egui::ScrollArea::horizontal().show(ui, |ui| {
        let (outer_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, total_h), Sense::hover());
        let painter = ui.painter();

        // Weekday labels
        for (row, lbl) in [(0, "Mon"), (2, "Wed"), (4, "Fri")] {
            let y = outer_rect.top() + month_h + row as f32 * (cell + gap) + cell * 0.5;
            painter.text(
                Pos2::new(outer_rect.left(), y),
                egui::Align2::LEFT_CENTER,
                lbl,
                egui::FontId::proportional(9.5),
                c.text_muted,
            );
        }

        let mut last_month = 0u32;
        for col in 0..weeks {
            let col_date = grid_start + ChronoDuration::days(col as i64 * 7);
            let x = outer_rect.left() + label_w + col as f32 * (cell + gap);

            if col_date.month() != last_month {
                last_month = col_date.month();
                let m_lbl = col_date.format("%b").to_string();
                painter.text(
                    Pos2::new(x, outer_rect.top() + 2.0),
                    egui::Align2::LEFT_TOP,
                    m_lbl,
                    egui::FontId::proportional(9.5),
                    c.text_muted,
                );
            }

            for row in 0..7 {
                let d = col_date + ChronoDuration::days(row as i64);
                if d > today {
                    continue;
                }
                let y = outer_rect.top() + month_h + row as f32 * (cell + gap);
                let cell_rect = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(cell));

                let stat = map.get(&d);
                let keys = stat.map(|s| s.total_keys).unwrap_or(0);
                let fill = if keys <= 0 {
                    c.container
                } else {
                    let frac = (keys as f32 / max_keys.max(1) as f32).clamp(0.0, 1.0);
                    let alpha = if frac < 0.25 {
                        65
                    } else if frac < 0.5 {
                        120
                    } else if frac < 0.75 {
                        185
                    } else {
                        255
                    };
                    Color32::from_rgba_unmultiplied(c.accent.r(), c.accent.g(), c.accent.b(), alpha)
                };

                let resp = ui.interact(
                    cell_rect,
                    ui.id().with(("hm", col, row)),
                    Sense::hover(),
                );
                painter.rect_filled(cell_rect, CornerRadius::same(3), fill);
                if resp.hovered() {
                    painter.rect_stroke(
                        cell_rect,
                        CornerRadius::same(3),
                        Stroke::new(1.0_f32, c.text_primary),
                        egui::StrokeKind::Inside,
                    );
                }

                let tip = match stat {
                    Some(s) if s.total_keys > 0 => format!(
                        "{}: {} keys | {:.1} min | Peak {:.0} WPM",
                        s.date,
                        format_int_commas(s.total_keys as i64),
                        s.active_seconds / 60.0,
                        s.peak_wpm
                    ),
                    _ => format!("{}: No activity", d.format("%Y-%m-%d")),
                };
                resp.on_hover_text(tip);
            }
        }
    });
}

fn kpi(ui: &mut egui::Ui, c: ThemeColors, label: &str, value: &str, val_color: Color32) {
    card_frame(c, 10, 14, 12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical(|ui| {
            ui.label(RichText::new(label).size(10.0).strong().color(c.text_muted));
            ui.add_space(3.0);
            ui.label(RichText::new(value).size(17.0).strong().color(val_color));
        });
    });
}

fn render_bar_chart(
    ui: &mut egui::Ui,
    items: &[(String, f32, String)],
    bar_w: f32,
    gap: f32,
    max_h: f32,
    bar_color: Color32,
    label_color: Color32,
) {
    if items.is_empty() {
        ui.label(
            RichText::new("No activity recorded yet.")
                .size(12.0)
                .color(label_color),
        );
        return;
    }
    egui::ScrollArea::horizontal().show(ui, |ui| {
        ui.horizontal(|ui| {
            for (lbl, frac, tip) in items {
                let bh = (frac.clamp(0.0, 1.0) * max_h).max(4.0);
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(bar_w, max_h + 18.0), Sense::hover());
                let bar_rect = Rect::from_min_max(
                    Pos2::new(rect.left(), rect.top() + (max_h - bh)),
                    Pos2::new(rect.right(), rect.top() + max_h),
                );
                ui.painter().rect_filled(
                    bar_rect,
                    CornerRadius {
                        nw: 3,
                        ne: 3,
                        sw: 0,
                        se: 0,
                    },
                    bar_color,
                );
                if resp.hovered() {
                    ui.painter().rect_stroke(
                        bar_rect,
                        CornerRadius::same(3),
                        Stroke::new(1.0_f32, label_color),
                        egui::StrokeKind::Outside,
                    );
                }
                ui.painter().text(
                    Pos2::new(rect.center().x, rect.top() + max_h + 10.0),
                    egui::Align2::CENTER_CENTER,
                    lbl,
                    egui::FontId::proportional(9.5),
                    label_color,
                );
                resp.on_hover_text(tip);
                ui.add_space(gap);
            }
        });
    });
}
