use crate::domain::{TestContentType, TestMode, TypingTestEngine};
use crate::services::StorageService;
use crate::ui::theme::{accent_card_frame, card_frame, ThemeColors};
use eframe::egui::{self, Color32, Key, RichText, Stroke, TextFormat};

pub struct TypingTestView {
    pub engine: TypingTestEngine,
    pub selected_mode: TestMode,
    pub selected_content: TestContentType,
    pub focused: bool,
    pub saved_current: bool,
}

impl TypingTestView {
    pub fn new() -> Self {
        let mut engine = TypingTestEngine::new();
        engine.start(TestMode::Time30, TestContentType::Words, None);
        Self {
            engine,
            selected_mode: TestMode::Time30,
            selected_content: TestContentType::Words,
            focused: true,
            saved_current: false,
        }
    }

    pub fn start_new_test(&mut self) {
        self.engine.start(self.selected_mode, self.selected_content, None);
        self.saved_current = false;
        self.focused = true;
    }

    pub fn is_active(&self) -> bool {
        self.engine.is_started && !self.engine.is_finished
    }

    pub fn tick(&mut self, storage: &StorageService) {
        if self.engine.is_started && !self.engine.is_finished {
            self.engine.tick();
            self.maybe_save_result(storage);
        }
    }

    fn maybe_save_result(&mut self, storage: &StorageService) {
        if self.engine.is_finished && !self.saved_current {
            if let Some(res) = &self.engine.last_result {
                storage.save_test_result(res);
                self.saved_current = true;
            }
        }
    }

    pub fn render(&mut self, ui: &mut egui::Ui, c: ThemeColors, storage: &StorageService) {
        if self.focused {
            let events = ui.input(|i| i.events.clone());
            for ev in events {
                match ev {
                    egui::Event::Key { key: Key::Escape, pressed: true, .. } => {
                        self.start_new_test();
                    }
                    egui::Event::Key { key: Key::Backspace, pressed: true, .. } => {
                        self.engine.backspace();
                    }
                    egui::Event::Text(text) => {
                        if !self.engine.is_finished {
                            for ch in text.chars() {
                                if !ch.is_control() {
                                    self.engine.type_char(ch);
                                }
                            }
                            self.maybe_save_result(storage);
                        }
                    }
                    _ => {}
                }
            }
        }

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Typing Speed Test")
                            .size(22.0)
                            .strong()
                            .color(c.text_primary),
                    );
                    ui.label(
                        RichText::new("Click the text box below and start typing. Press Esc to restart.")
                            .size(12.5)
                            .color(c.text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new("New Test").size(12.5)).clicked() {
                        self.start_new_test();
                    }
                });
            });

            ui.add_space(14.0);

            // Mode & content selector bar
            card_frame(c, 10, 12, 10).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("MODE").size(10.5).strong().color(c.text_muted));
                    let modes = [
                        ("15s", TestMode::Time15),
                        ("30s", TestMode::Time30),
                        ("60s", TestMode::Time60),
                        ("120s", TestMode::Time120),
                        ("10w", TestMode::Words10),
                        ("25w", TestMode::Words25),
                        ("50w", TestMode::Words50),
                        ("100w", TestMode::Words100),
                    ];
                    for (lbl, m) in modes {
                        let sel = self.selected_mode == m;
                        if chip_button(ui, c, lbl, sel) {
                            self.selected_mode = m;
                            self.start_new_test();
                        }
                    }

                    ui.add_space(10.0);
                    ui.label(RichText::new("TYPE").size(10.5).strong().color(c.text_muted));
                    let types = [
                        ("Words", TestContentType::Words),
                        ("Quotes", TestContentType::Quotes),
                        ("Code", TestContentType::Code),
                    ];
                    for (lbl, ct) in types {
                        let sel = self.selected_content == ct;
                        if chip_button(ui, c, lbl, sel) {
                            self.selected_content = ct;
                            self.start_new_test();
                        }
                    }
                });
            });

            ui.add_space(14.0);

            let (net, raw, acc) = self.engine.get_live_metrics();
            let timer = match self.engine.time_limit_seconds() {
                Some(limit) => {
                    let rem = if self.engine.is_started {
                        self.engine.remaining_seconds()
                    } else {
                        limit as f64
                    };
                    format!("{:.0}s", rem.ceil())
                }
                None => format!("{}/{}", self.engine.typed_chars().len(), self.engine.target_chars().len()),
            };

            let gap = 8.0;
            let cw = ((ui.available_width() - gap * 3.0) / 4.0).max(90.0);
            ui.horizontal(|ui| {
                kpi(ui, c, cw, "NET WPM", &format!("{:.0}", net.round()), c.accent);
                ui.add_space(gap);
                kpi(ui, c, cw, "RAW WPM", &format!("{:.0}", raw.round()), c.text_primary);
                ui.add_space(gap);
                kpi(ui, c, cw, "ACCURACY", &format!("{acc:.0}%"), c.text_primary);
                ui.add_space(gap);
                kpi(ui, c, cw, "REMAINING", &timer, c.text_primary);
            });

            ui.add_space(14.0);

            // Typing canvas with per-character coloring
            let border = if self.focused { c.accent } else { c.outline };
            let resp = egui::Frame::NONE
                .fill(c.surface)
                .stroke(Stroke::new(1.0_f32, border))
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::symmetric(22, 20))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let job = build_prompt_job(
                        self.engine.target_chars(),
                        self.engine.typed_chars(),
                        self.engine.is_finished,
                        c,
                    );
                    ui.label(job);
                })
                .response;

            if resp.interact(egui::Sense::click()).clicked() {
                self.focused = true;
            }

            if self.engine.is_finished {
                if let Some(res) = &self.engine.last_result {
                    ui.add_space(14.0);
                    accent_card_frame(c, 12, 20, 16).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new("TEST COMPLETE")
                                .size(11.0)
                                .strong()
                                .color(c.accent),
                        );
                        ui.add_space(8.0);
                        let rw = ((ui.available_width() - 24.0) / 4.0).max(80.0);
                        ui.horizontal(|ui| {
                            result_stat(ui, c, rw, "Net WPM", &format!("{:.0}", res.net_wpm));
                            result_stat(ui, c, rw, "Raw WPM", &format!("{:.0}", res.raw_wpm));
                            result_stat(ui, c, rw, "Accuracy", &format!("{:.1}%", res.accuracy_percent));
                            result_stat(ui, c, rw, "Consistency", &format!("{:.0}%", res.consistency_percent));
                        });
                        ui.add_space(8.0);
                        let weak = if res.weak_keys.is_empty() {
                            "Zero missed keys!".to_string()
                        } else {
                            res.weak_keys
                                .iter()
                                .map(|w| {
                                    let k = if w.key == ' ' {
                                        "Space".to_string()
                                    } else {
                                        w.key.to_string()
                                    };
                                    format!("'{k}' {:.0}% err", w.error_rate_percent)
                                })
                                .collect::<Vec<_>>()
                                .join("   ")
                        };
                        ui.label(RichText::new(weak).monospace().size(12.0).color(c.text_secondary));
                    });
                }
            }
        });
    }
}

fn build_prompt_job(
    target: &[char],
    typed: &[char],
    is_finished: bool,
    c: ThemeColors,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let font = egui::FontId::monospace(18.5);
    let mut buf = String::with_capacity(4);

    for (i, &ch) in target.iter().enumerate() {
        buf.clear();
        buf.push(ch);
        let fmt = if i < typed.len() {
            if typed[i] == ch {
                TextFormat {
                    font_id: font.clone(),
                    color: c.text_primary,
                    line_height: Some(30.0),
                    ..Default::default()
                }
            } else {
                TextFormat {
                    font_id: font.clone(),
                    color: c.error,
                    underline: Stroke::new(1.5_f32, c.error),
                    line_height: Some(30.0),
                    ..Default::default()
                }
            }
        } else if i == typed.len() && !is_finished {
            TextFormat {
                font_id: font.clone(),
                color: c.accent,
                background: c.accent_soft,
                underline: Stroke::new(1.5_f32, c.accent),
                line_height: Some(30.0),
                ..Default::default()
            }
        } else {
            TextFormat {
                font_id: font.clone(),
                color: c.text_muted,
                line_height: Some(30.0),
                ..Default::default()
            }
        };
        job.append(&buf, 0.0, fmt);
    }
    job
}

fn chip_button(ui: &mut egui::Ui, c: ThemeColors, label: &str, selected: bool) -> bool {
    let btn = egui::Button::new(
        RichText::new(label)
            .size(12.0)
            .color(if selected { c.accent } else { c.text_primary }),
    )
    .fill(if selected { c.accent_soft } else { c.container })
    .stroke(Stroke::new(1.0_f32, if selected { c.accent } else { c.outline }))
    .corner_radius(egui::CornerRadius::same(6));
    ui.add(btn).clicked()
}

fn kpi(ui: &mut egui::Ui, c: ThemeColors, width: f32, label: &str, value: &str, val_color: Color32) {
    card_frame(c, 10, 14, 10).show(ui, |ui| {
        ui.set_width((width - 30.0).max(60.0));
        ui.label(RichText::new(label).size(10.0).strong().color(c.text_muted));
        ui.label(RichText::new(value).size(26.0).strong().color(val_color));
    });
}

fn result_stat(ui: &mut egui::Ui, c: ThemeColors, width: f32, label: &str, value: &str) {
    ui.vertical(|ui| {
        ui.set_width(width);
        ui.label(RichText::new(label).size(11.0).color(c.text_muted));
        ui.label(RichText::new(value).size(24.0).strong().color(c.text_primary));
    });
}
