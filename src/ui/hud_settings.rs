use crate::services::SharedState;
use crate::ui::theme::{card_frame, ThemeColors};
use eframe::egui::{self, RichText};
use std::sync::Arc;

pub fn render(ui: &mut egui::Ui, c: ThemeColors, shared: &Arc<SharedState>) {
    let mut cfg = shared.settings.lock().unwrap().clone();
    let mut changed = false;

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(4.0);
        ui.label(
            RichText::new("Floating HUD")
                .size(22.0)
                .strong()
                .color(c.text_primary),
        );
        ui.label(
            RichText::new("Control the always-on-top mini speedometer pill.")
                .size(12.5)
                .color(c.text_secondary),
        );
        ui.add_space(18.0);

        card_frame(c, 12, 20, 20).show(ui, |ui| {
            ui.set_max_width(580.0);
            ui.set_width(ui.available_width().min(580.0));

            changed |= ui
                .checkbox(&mut cfg.hud_enabled, RichText::new("Enable Floating HUD").size(14.0).color(c.text_primary))
                .changed();
            ui.add_space(12.0);
            changed |= ui
                .checkbox(&mut cfg.hud_show_stats, RichText::new("Show expanded stats bar (AVG, CPM, KEYS, TIME)").size(13.5).color(c.text_primary))
                .changed();
            ui.add_space(12.0);
            changed |= ui
                .checkbox(&mut cfg.hud_topmost, RichText::new("Keep HUD always on top of other windows").size(13.5).color(c.text_primary))
                .changed();

            ui.add_space(16.0);
            ui.label(RichText::new("HUD Opacity").size(12.5).strong().color(c.text_secondary));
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

    if changed {
        {
            let mut lock = shared.settings.lock().unwrap();
            *lock = cfg;
            lock.save();
        }
        shared.notify_hud_changed();
    }
}
