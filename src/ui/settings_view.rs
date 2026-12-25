use crate::domain::AppThemeMode;
use crate::services::settings::normalize_app_name;
use crate::services::storage_export::{open_folder, pick_json_file};
use crate::services::{startup_service, SharedState};
use crate::ui::theme::{card_frame, ThemeColors};
use eframe::egui::{self, CornerRadius, RichText, Stroke};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResetTarget {
    Tests,
    WeakKeys,
    AppStats,
    TodayStats,
}

#[derive(Default)]
pub struct SettingsActions {
    pub data_changed: bool,
}

#[derive(Default)]
pub struct SettingsView {
    exclude_input: String,
    status_message: Option<(bool, String)>,
    pending_reset: Option<ResetTarget>,
}

impl SettingsView {
    pub fn render(&mut self, ui: &mut egui::Ui, c: ThemeColors, shared: &Arc<SharedState>) -> SettingsActions {
        let mut cfg = shared.settings.lock().unwrap().clone();
        let mut changed = false;
        let mut excluded_changed = false;
        let mut actions = SettingsActions::default();

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(4.0);
            ui.label(RichText::new("Settings").size(22.0).strong().color(c.text_primary));
            ui.label(
                RichText::new("Appearance, tray behavior, app exclusions, and data management.")
                    .size(12.5)
                    .color(c.text_secondary),
            );
            ui.add_space(18.0);

            // Appearance & startup
            card_frame(c, 12, 20, 18).show(ui, |ui| {
                ui.set_width(ui.available_width().min(640.0));
                ui.vertical(|ui| {
                    ui.label(RichText::new("THEME").size(10.5).strong().color(c.text_muted));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        for (lbl, mode) in [
                            ("System", AppThemeMode::System),
                            ("Light", AppThemeMode::Light),
                            ("Dark", AppThemeMode::Dark),
                        ] {
                            let sel = cfg.theme_mode == mode;
                            let btn = egui::Button::new(
                                RichText::new(lbl)
                                    .size(12.5)
                                    .color(if sel { c.accent } else { c.text_primary }),
                            )
                            .fill(if sel { c.accent_soft } else { c.container })
                            .stroke(Stroke::new(1.0_f32, if sel { c.accent } else { c.outline }))
                            .min_size(egui::Vec2::new(78.0, 32.0));
                            if ui.add(btn).clicked() {
                                cfg.theme_mode = mode;
                                changed = true;
                            }
                        }
                    });

                    ui.add_space(16.0);
                    changed |= ui
                        .checkbox(
                            &mut cfg.minimize_to_tray,
                            RichText::new("Minimize to system tray when closing main window (keeps tracking & HUD active)")
                                .size(13.0)
                                .color(c.text_primary),
                        )
                        .changed();

                    ui.add_space(10.0);
                    let mut startup = startup_service::is_enabled();
                    if ui
                        .checkbox(
                            &mut startup,
                            RichText::new("Start MrTypist automatically with Windows (background mode)")
                                .size(13.0)
                                .color(c.text_primary),
                        )
                        .changed()
                    {
                        startup_service::set_enabled(startup);
                    }
                });
            });

            ui.add_space(14.0);

            // App exclusion list
            card_frame(c, 12, 20, 18).show(ui, |ui| {
                ui.set_width(ui.available_width().min(640.0));
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("APP EXCLUSION LIST (AUTO-PAUSE)")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Tracking automatically pauses while any listed process is focused (e.g. KeePass, Bitwarden, 1Password).")
                            .size(12.0)
                            .color(c.text_secondary),
                    );
                    ui.add_space(10.0);

                    ui.horizontal(|ui| {
                        let te = egui::TextEdit::singleline(&mut self.exclude_input)
                            .hint_text("Process name (without or with .exe)")
                            .desired_width(260.0);
                        let resp = ui.add(te);
                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if ui.button(RichText::new("Add").size(12.5)).clicked() || enter {
                            let clean = normalize_app_name(&self.exclude_input);
                            if !clean.is_empty()
                                && !cfg
                                    .excluded_apps
                                    .iter()
                                    .any(|x| normalize_app_name(x) == clean)
                            {
                                cfg.excluded_apps.push(self.exclude_input.trim().to_string());
                                cfg.excluded_apps.sort_by_key(|s| s.to_ascii_lowercase());
                                changed = true;
                                excluded_changed = true;
                            }
                            self.exclude_input.clear();
                        }
                    });

                    ui.add_space(10.0);
                    if cfg.excluded_apps.is_empty() {
                        ui.label(
                            RichText::new("No excluded apps configured.")
                                .size(12.0)
                                .color(c.text_muted),
                        );
                    } else {
                        let mut remove_idx: Option<usize> = None;
                        ui.horizontal_wrapped(|ui| {
                            for (idx, name) in cfg.excluded_apps.iter().enumerate() {
                                egui::Frame::NONE
                                    .fill(c.container)
                                    .stroke(Stroke::new(1.0_f32, c.outline))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(10, 5))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(name).size(12.0).color(c.text_primary));
                                            if ui
                                                .small_button(RichText::new("x").size(11.0).color(c.text_muted))
                                                .clicked()
                                            {
                                                remove_idx = Some(idx);
                                            }
                                        });
                                    });
                            }
                        });
                        if let Some(i) = remove_idx {
                            cfg.excluded_apps.remove(i);
                            changed = true;
                            excluded_changed = true;
                        }
                    }
                });
            });

            ui.add_space(14.0);

            // Data export & granular reset
            card_frame(c, 12, 20, 18).show(ui, |ui| {
                ui.set_width(ui.available_width().min(640.0));
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("DATA EXPORT & MANAGEMENT")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(RichText::new("Export CSV").size(12.5)).clicked() {
                            match shared.storage.export_csv() {
                                Ok(dir) => {
                                    self.status_message = Some((
                                        true,
                                        format!("Exported daily, apps, and test CSVs to {}", dir.display()),
                                    ));
                                }
                                Err(e) => self.status_message = Some((false, e)),
                            }
                        }
                        if ui.button(RichText::new("Export JSON").size(12.5)).clicked() {
                            match shared.storage.export_json() {
                                Ok(file) => {
                                    self.status_message = Some((
                                        true,
                                        format!("Exported JSON backup to {}", file.display()),
                                    ));
                                }
                                Err(e) => self.status_message = Some((false, e)),
                            }
                        }
                        if ui.button(RichText::new("Import JSON").size(12.5)).clicked() {
                            if let Some(path) = pick_json_file() {
                                match shared.storage.import_json(&path) {
                                    Ok(summary) => {
                                        self.status_message = Some((true, summary));
                                        actions.data_changed = true;
                                    }
                                    Err(e) => self.status_message = Some((false, e)),
                                }
                            }
                        }
                        if ui.button(RichText::new("Open Data Folder").size(12.5)).clicked() {
                            open_folder(&shared.storage.data_dir());
                        }
                    });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("GRANULAR RESET")
                            .size(10.0)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(6.0);

                    if let Some(target) = self.pending_reset {
                        let desc = match target {
                            ResetTarget::Tests => "Clear all saved typing test history?",
                            ResetTarget::WeakKeys => "Clear all recorded weak-key statistics?",
                            ResetTarget::AppStats => "Clear all per-app typing statistics?",
                            ResetTarget::TodayStats => "Reset today's keystroke and session stats?",
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(desc).size(12.5).color(c.error));
                            let confirm_btn = egui::Button::new(
                                RichText::new("Confirm Reset").size(12.0).color(c.error),
                            )
                            .stroke(Stroke::new(1.0_f32, c.error));
                            if ui.add(confirm_btn).clicked() {
                                match target {
                                    ResetTarget::Tests => {
                                        shared.storage.clear_test_history();
                                        self.status_message = Some((true, "Typing test history cleared.".into()));
                                    }
                                    ResetTarget::WeakKeys => {
                                        shared.storage.clear_weak_keys();
                                        self.status_message = Some((true, "Weak-key statistics cleared.".into()));
                                    }
                                    ResetTarget::AppStats => {
                                        shared.storage.clear_app_stats();
                                        self.status_message = Some((true, "Per-app statistics cleared.".into()));
                                    }
                                    ResetTarget::TodayStats => {
                                        shared.reset_today_stats();
                                        self.status_message = Some((true, "Today's statistics reset.".into()));
                                    }
                                }
                                self.pending_reset = None;
                                actions.data_changed = true;
                            }
                            if ui.button(RichText::new("Cancel").size(12.0)).clicked() {
                                self.pending_reset = None;
                            }
                        });
                    } else {
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(RichText::new("Clear Test History").size(12.0)).clicked() {
                                self.pending_reset = Some(ResetTarget::Tests);
                            }
                            if ui.button(RichText::new("Clear Weak Keys").size(12.0)).clicked() {
                                self.pending_reset = Some(ResetTarget::WeakKeys);
                            }
                            if ui.button(RichText::new("Clear App Stats").size(12.0)).clicked() {
                                self.pending_reset = Some(ResetTarget::AppStats);
                            }
                            if ui.button(RichText::new("Reset Today's Stats").size(12.0)).clicked() {
                                self.pending_reset = Some(ResetTarget::TodayStats);
                            }
                        });
                    }

                    if let Some((ok, msg)) = &self.status_message {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(msg)
                                .size(12.0)
                                .color(if *ok { c.accent } else { c.error }),
                        );
                    }
                });
            });

            ui.add_space(14.0);

            // Privacy card
            card_frame(c, 12, 20, 18).show(ui, |ui| {
                ui.set_width(ui.available_width().min(640.0));
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("PRIVACY & LOCAL DATA")
                            .size(10.5)
                            .strong()
                            .color(c.text_muted),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Global background tracking only records timestamps and coarse key categories (letters, digits, punctuation, whitespace, backspace). Typed characters are never logged or stored outside the in-app Typing Test.")
                            .size(12.5)
                            .color(c.text_secondary),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Data stored locally in %LocalAppData%\\MrTypist\\mrtypist.db")
                            .monospace()
                            .size(11.5)
                            .color(c.text_muted),
                    );
                });
            });
        });

        if changed {
            {
                let mut lock = shared.settings.lock().unwrap();
                *lock = cfg;
                lock.save();
            }
            if excluded_changed {
                shared.sync_excluded_apps();
            }
            shared.notify_hud_changed();
        }

        actions
    }
}
