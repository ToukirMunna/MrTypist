use crate::domain::AppThemeMode;
use crate::services::{startup_service, SharedState};
use crate::ui::theme::{card_frame, ThemeColors};
use eframe::egui::{self, RichText, Stroke};
use std::sync::Arc;

pub fn render(ui: &mut egui::Ui, c: ThemeColors, shared: &Arc<SharedState>) {
    let mut cfg = shared.settings.lock().unwrap().clone();
    let mut changed = false;

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(4.0);
        ui.label(RichText::new("Settings").size(22.0).strong().color(c.text_primary));
        ui.label(
            RichText::new("Appearance, tray behavior, and privacy.")
                .size(12.5)
                .color(c.text_secondary),
        );
        ui.add_space(18.0);

        card_frame(c, 12, 20, 20).show(ui, |ui| {
            ui.set_width(ui.available_width().min(600.0));
            ui.label(RichText::new("THEME").size(11.0).strong().color(c.text_muted));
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

        ui.add_space(14.0);

        card_frame(c, 12, 20, 20).show(ui, |ui| {
            ui.set_width(ui.available_width().min(600.0));
            ui.label(
                RichText::new("PRIVACY & LOCAL DATA")
                    .size(11.0)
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

    if changed {
        {
            let mut lock = shared.settings.lock().unwrap();
            *lock = cfg;
            lock.save();
        }
        shared.notify_hud_changed();
    }
}
