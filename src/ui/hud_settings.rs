use crate::domain::{CaretStyle, TrayMetricMode};
use crate::services::SharedState;
use crate::ui::theme::{card_frame, ThemeColors};
use eframe::egui::{self, CornerRadius, RichText, Stroke};
use std::sync::Arc;

pub fn render(ui: &mut egui::Ui, c: ThemeColors, shared: &Arc<SharedState>) {
    let mut cfg = shared.settings.lock().unwrap().clone();
    let mut changed = false;

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(4.0);
        ui.label(
            RichText::new("Floating HUD & Tray")
                .size(22.0)
                .strong()
                .color(c.text_primary),
        );
        ui.label(
            RichText::new("Control the always-on-top mini speedometer pill and system tray badge.")
                .size(12.5)
                .color(c.text_secondary),
        );
        ui.add_space(18.0);

        card_frame(c, 12, 20, 20).show(ui, |ui| {
            ui.set_width(ui.available_width().min(600.0));
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("FLOATING HUD")
                        .size(10.5)
                        .strong()
                        .color(c.text_muted),
                );
                ui.add_space(10.0);

                changed |= ui
                    .checkbox(
                        &mut cfg.hud_enabled,
                        RichText::new("Enable Floating HUD").size(14.0).color(c.text_primary),
                    )
                    .changed();
                ui.add_space(10.0);
                changed |= ui
                    .checkbox(
                        &mut cfg.hud_show_stats,
                        RichText::new("Show expanded stats bar (AVG, CPM, KEYS, TIME)")
                            .size(13.5)
                            .color(c.text_primary),
                    )
                    .changed();
                ui.add_space(10.0);
                changed |= ui
                    .checkbox(
                        &mut cfg.hud_topmost,
                        RichText::new("Keep HUD always on top of other windows")
                            .size(13.5)
                            .color(c.text_primary),
                    )
                    .changed();
                ui.add_space(10.0);
                changed |= ui
                    .checkbox(
                        &mut cfg.hud_lock_position,
                        RichText::new("Lock HUD position (prevent accidental dragging)")
                            .size(13.5)
                            .color(c.text_primary),
                    )
                    .changed();
                ui.add_space(10.0);
                changed |= ui
                    .checkbox(
                        &mut cfg.hud_click_through,
                        RichText::new("Click-through mode (mouse clicks pass through pill; toggle back here or in tray)")
                            .size(13.5)
                            .color(c.text_primary),
                    )
                    .changed();
                ui.add_space(10.0);
                changed |= ui
                    .checkbox(
                        &mut cfg.hud_auto_hide_enabled,
                        RichText::new("Auto-hide HUD when idle (reappears when you type)")
                            .size(13.5)
                            .color(c.text_primary),
                    )
                    .changed();

                if cfg.hud_auto_hide_enabled {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Idle delay")
                                .size(12.5)
                                .color(c.text_secondary),
                        );
                        let mut secs = cfg.hud_auto_hide_seconds.clamp(2, 60);
                        let slider = egui::Slider::new(&mut secs, 2..=60).suffix("s");
                        if ui.add(slider).changed() {
                            cfg.hud_auto_hide_seconds = secs;
                            changed = true;
                        }
                    });
                }

                ui.add_space(16.0);
                ui.label(
                    RichText::new("HUD Opacity")
                        .size(12.5)
                        .strong()
                        .color(c.text_secondary),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let mut pct = (cfg.hud_opacity * 100.0).round() as i32;
                    let slider = egui::Slider::new(&mut pct, 35..=100).step_by(5.0).suffix("%");
                    if ui.add(slider).changed() {
                        cfg.hud_opacity = (pct as f64) / 100.0;
                        changed = true;
                    }
                });
            });
        });

        ui.add_space(14.0);

        card_frame(c, 12, 20, 18).show(ui, |ui| {
            ui.set_width(ui.available_width().min(600.0));
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("SYSTEM TRAY ICON METRIC")
                        .size(10.5)
                        .strong()
                        .color(c.text_muted),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    for (lbl, mode) in [
                        ("Live WPM", TrayMetricMode::LiveWpm),
                        ("Today's Keys", TrayMetricMode::TodayKeys),
                        ("Daily Goal %", TrayMetricMode::DailyGoalPercent),
                    ] {
                        let sel = cfg.tray_metric_mode == mode;
                        let btn = egui::Button::new(
                            RichText::new(lbl)
                                .size(12.5)
                                .color(if sel { c.accent } else { c.text_primary }),
                        )
                        .fill(if sel { c.accent_soft } else { c.container })
                        .stroke(Stroke::new(1.0_f32, if sel { c.accent } else { c.outline }))
                        .corner_radius(CornerRadius::same(7))
                        .min_size(egui::Vec2::new(104.0, 32.0));
                        if ui.add(btn).clicked() {
                            cfg.tray_metric_mode = mode;
                            changed = true;
                        }
                    }
                });
                ui.add_space(8.0);
                let hint = match cfg.tray_metric_mode {
                    TrayMetricMode::LiveWpm => "Displays your real-time WPM in the taskbar tray (highlights while typing).",
                    TrayMetricMode::TodayKeys => "Displays today's compact keystroke count (e.g. 4.2k) in the tray.",
                    TrayMetricMode::DailyGoalPercent => "Displays progress toward your daily keystroke goal (highlights at 100%).",
                };
                ui.label(RichText::new(hint).size(12.0).color(c.text_secondary));
            });
        });

        ui.add_space(14.0);

        card_frame(c, 12, 20, 18).show(ui, |ui| {
            ui.set_width(ui.available_width().min(600.0));
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("TRACKER ERGONOMICS & SHORTCUTS")
                        .size(10.5)
                        .strong()
                        .color(c.text_muted),
                );
                ui.add_space(10.0);
                changed |= ui
                    .checkbox(
                        &mut cfg.global_pause_hotkey_enabled,
                        RichText::new("Enable global Pause/Resume hotkey (Ctrl+Alt+P)")
                            .size(13.0)
                            .color(c.text_primary),
                    )
                    .changed();
                ui.add_space(10.0);
                changed |= ui
                    .checkbox(
                        &mut cfg.break_reminder_enabled,
                        RichText::new("Show tray break reminder after sustained typing")
                            .size(13.0)
                            .color(c.text_primary),
                    )
                    .changed();
                if cfg.break_reminder_enabled {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Remind after").size(12.5).color(c.text_secondary));
                        let mut mins = cfg.break_reminder_minutes.clamp(10, 180);
                        if ui.add(egui::Slider::new(&mut mins, 10..=180).suffix(" min")).changed() {
                            cfg.break_reminder_minutes = mins;
                            changed = true;
                        }
                    });
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Idle timeout (Active Time)").size(12.5).color(c.text_secondary));
                    let mut secs = cfg.idle_timeout_seconds.clamp(2, 30);
                    if ui.add(egui::Slider::new(&mut secs, 2..=30).suffix("s")).changed() {
                        cfg.idle_timeout_seconds = secs;
                        changed = true;
                    }
                });
                ui.add_space(14.0);
                ui.label(RichText::new("TYPING TEST CARET STYLE").size(10.0).strong().color(c.text_muted));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    for (lbl, style) in [
                        ("Underline", CaretStyle::Underline),
                        ("Block", CaretStyle::Block),
                        ("Highlight", CaretStyle::Bar),
                    ] {
                        let sel = cfg.test_caret_style == style;
                        let btn = egui::Button::new(
                            RichText::new(lbl)
                                .size(12.0)
                                .color(if sel { c.accent } else { c.text_primary }),
                        )
                        .fill(if sel { c.accent_soft } else { c.container })
                        .stroke(Stroke::new(1.0_f32, if sel { c.accent } else { c.outline }))
                        .corner_radius(CornerRadius::same(6));
                        if ui.add(btn).clicked() {
                            cfg.test_caret_style = style;
                            changed = true;
                        }
                    }
                });
            });
        });
    });

    if changed {
        {
            let mut lock = shared.settings.lock().unwrap();
            *lock = cfg;
            lock.save();
        }
        shared.notify_hud_changed();
    }
}
