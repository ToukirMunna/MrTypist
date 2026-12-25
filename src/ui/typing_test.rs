use crate::domain::{CaretStyle, TestContentType, TestMode, TypingTestEngine};
use crate::services::StorageService;
use crate::ui::theme::{accent_card_frame, card_frame, ThemeColors};
use eframe::egui::{self, Color32, Key, Mesh, Pos2, Rect, RichText, Sense, Stroke, TextFormat, Vec2};

pub struct TypingTestView {
    pub engine: TypingTestEngine,
    pub selected_mode: TestMode,
    pub selected_content: TestContentType,
    pub include_punctuation: bool,
    pub include_numbers: bool,
    pub custom_text_input: String,
    pub focused: bool,
    pub saved_current: bool,
    pub weak_key_note: Option<String>,
    pub pb_before_test: Option<f64>,
    tab_armed: bool,
}

impl TypingTestView {
    pub fn new() -> Self {
        let mut engine = TypingTestEngine::new();
        engine.start(TestMode::Time30, TestContentType::Words, None);
        Self {
            engine,
            selected_mode: TestMode::Time30,
            selected_content: TestContentType::Words,
            include_punctuation: false,
            include_numbers: false,
            custom_text_input: String::new(),
            focused: true,
            saved_current: false,
            weak_key_note: None,
            pb_before_test: None,
            tab_armed: false,
        }
    }

    pub fn start_new_test(&mut self, storage: &StorageService) {
        self.pb_before_test = storage.get_best_test_wpm(self.selected_mode, self.selected_content);
        self.tab_armed = false;

        match self.selected_content {
            TestContentType::WeakKeys => {
                let top = storage.get_top_weak_keys(6);
                let chars: Vec<char> = top
                    .iter()
                    .map(|w| w.key)
                    .filter(|c| !c.is_whitespace())
                    .collect();
                if chars.is_empty() {
                    self.weak_key_note = Some(
                        "No weak keys recorded yet — using balanced words until you complete a test."
                            .to_string(),
                    );
                    self.engine
                        .start(self.selected_mode, TestContentType::WeakKeys, None);
                } else {
                    let preview = chars
                        .iter()
                        .map(|c| format!("'{c}'"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    self.weak_key_note = Some(format!("Targeting weak keys: {preview}"));
                    self.engine.start_weak_keys(self.selected_mode, &chars);
                }
            }
            TestContentType::Words => {
                self.weak_key_note = None;
                if self.include_punctuation || self.include_numbers {
                    self.engine.start_words_with_options(
                        self.selected_mode,
                        self.include_punctuation,
                        self.include_numbers,
                    );
                } else {
                    self.engine
                        .start(self.selected_mode, TestContentType::Words, None);
                }
            }
            TestContentType::Custom => {
                let trimmed = self.custom_text_input.trim();
                if trimmed.is_empty() {
                    self.weak_key_note = Some("Paste text below and click Use Text to practice it.".to_string());
                    self.engine
                        .start(self.selected_mode, TestContentType::Custom, None);
                } else {
                    self.weak_key_note = None;
                    let normalized = trimmed.split_whitespace().collect::<Vec<_>>().join(" ");
                    self.engine
                        .start(self.selected_mode, TestContentType::Custom, Some(&normalized));
                }
            }
            _ => {
                self.weak_key_note = None;
                self.engine
                    .start(self.selected_mode, self.selected_content, None);
            }
        }
        self.saved_current = false;
        self.focused = self.selected_content != TestContentType::Custom || !self.custom_text_input.trim().is_empty();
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

    pub fn render(
        &mut self,
        ui: &mut egui::Ui,
        c: ThemeColors,
        storage: &StorageService,
        caret_style: CaretStyle,
    ) {
        if self.focused && !ui.ctx().wants_keyboard_input() {
            let events = ui.input(|i| i.events.clone());
            for ev in events {
                match ev {
                    egui::Event::Key {
                        key: Key::Escape,
                        pressed: true,
                        ..
                    } => {
                        self.start_new_test(storage);
                    }
                    egui::Event::Key {
                        key: Key::Tab,
                        pressed: true,
                        ..
                    } => {
                        self.tab_armed = true;
                    }
                    egui::Event::Key {
                        key: Key::Enter,
                        pressed: true,
                        ..
                    } if self.tab_armed => {
                        self.start_new_test(storage);
                    }
                    egui::Event::Key {
                        key: Key::Backspace,
                        pressed: true,
                        ..
                    } => {
                        self.tab_armed = false;
                        self.engine.backspace();
                    }
                    egui::Event::Text(text) => {
                        self.tab_armed = false;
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
                        RichText::new("Click the text box below and start typing. Press Esc or Tab+Enter to restart.")
                            .size(12.5)
                            .color(c.text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new("New Test").size(12.5)).clicked() {
                        self.start_new_test(storage);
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
                            self.start_new_test(storage);
                        }
                    }

                    ui.add_space(10.0);
                    ui.label(RichText::new("TYPE").size(10.5).strong().color(c.text_muted));
                    let types = [
                        ("Words", TestContentType::Words),
                        ("Quotes", TestContentType::Quotes),
                        ("Code", TestContentType::Code),
                        ("Weak Keys", TestContentType::WeakKeys),
                        ("Custom", TestContentType::Custom),
                    ];
                    for (lbl, ct) in types {
                        let sel = self.selected_content == ct;
                        if chip_button(ui, c, lbl, sel) {
                            self.selected_content = ct;
                            self.start_new_test(storage);
                        }
                    }

                    if self.selected_content == TestContentType::Words {
                        ui.add_space(10.0);
                        ui.label(RichText::new("OPTS").size(10.5).strong().color(c.text_muted));
                        if chip_button(ui, c, "Punctuation", self.include_punctuation) {
                            self.include_punctuation = !self.include_punctuation;
                            self.start_new_test(storage);
                        }
                        if chip_button(ui, c, "Numbers", self.include_numbers) {
                            self.include_numbers = !self.include_numbers;
                            self.start_new_test(storage);
                        }
                    }
                });
            });

            if self.selected_content == TestContentType::Custom {
                ui.add_space(8.0);
                card_frame(c, 10, 14, 10).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical(|ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.custom_text_input)
                                .hint_text("Paste any paragraph or code snippet to practice...")
                                .desired_rows(2)
                                .desired_width(ui.available_width()),
                        );
                        ui.add_space(6.0);
                        if ui.button(RichText::new("Use Text").size(12.0).color(c.accent)).clicked() {
                            self.start_new_test(storage);
                            self.focused = true;
                        }
                    });
                });
            }

            if let Some(note) = &self.weak_key_note {
                ui.add_space(6.0);
                ui.label(RichText::new(note).size(11.5).color(c.text_secondary));
            }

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
                None => format!(
                    "{}/{}",
                    self.engine.typed_chars().len(),
                    self.engine.target_chars().len()
                ),
            };

            ui.columns(4, |cols| {
                kpi(&mut cols[0], c, "NET WPM", &format!("{:.0}", net.round()), c.accent);
                kpi(&mut cols[1], c, "RAW WPM", &format!("{:.0}", raw.round()), c.text_primary);
                kpi(&mut cols[2], c, "ACCURACY", &format!("{acc:.0}%"), c.text_primary);
                kpi(&mut cols[3], c, "REMAINING", &timer, c.text_primary);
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
                        caret_style,
                        c,
                    );
                    ui.label(job);
                })
                .response;

            if resp.interact(egui::Sense::click()).clicked() {
                self.focused = true;
                ui.memory_mut(|m| m.surrender_focus(ui.id()));
            }

            if self.engine.is_finished {
                if let Some(res) = &self.engine.last_result {
                    ui.add_space(14.0);
                    accent_card_frame(c, 12, 20, 16).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("TEST COMPLETE")
                                        .size(11.0)
                                        .strong()
                                        .color(c.accent),
                                );
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let pb_text = match self.pb_before_test {
                                        Some(prev) if res.net_wpm > prev => {
                                            format!("New Personal Best (+{:.1} WPM)", res.net_wpm - prev)
                                        }
                                        Some(prev) => {
                                            format!("{:+.1} WPM vs best ({:.0})", res.net_wpm - prev, prev)
                                        }
                                        None => "First recorded test in this mode".to_string(),
                                    };
                                    let pb_col = match self.pb_before_test {
                                        Some(prev) if res.net_wpm > prev => c.accent,
                                        None => c.accent,
                                        _ => c.text_secondary,
                                    };
                                    ui.label(RichText::new(pb_text).size(11.5).strong().color(pb_col));
                                });
                            });
                            ui.add_space(8.0);
                            ui.columns(4, |cols| {
                                result_stat(&mut cols[0], c, "Net WPM", &format!("{:.0}", res.net_wpm));
                                result_stat(&mut cols[1], c, "Raw WPM", &format!("{:.0}", res.raw_wpm));
                                result_stat(
                                    &mut cols[2],
                                    c,
                                    "Accuracy",
                                    &format!("{:.1}%", res.accuracy_percent),
                                );
                                result_stat(
                                    &mut cols[3],
                                    c,
                                    "Consistency",
                                    &format!("{:.0}%", res.consistency_percent),
                                );
                            });

                            if res.per_second_wpm.len() >= 2 {
                                ui.add_space(14.0);
                                ui.label(
                                    RichText::new("WPM OVER TIME (RAW PER SECOND)")
                                        .size(10.0)
                                        .strong()
                                        .color(c.text_muted),
                                );
                                ui.add_space(6.0);
                                render_wpm_curve(ui, c, &res.per_second_wpm);
                            }

                            ui.add_space(10.0);
                            let weak = if res.weak_keys.is_empty() {
                                "Zero missed keys.".to_string()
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
                            ui.label(
                                RichText::new(weak)
                                    .monospace()
                                    .size(12.0)
                                    .color(c.text_secondary),
                            );
                        });
                    });
                }
            }
        });
    }
}

fn render_wpm_curve(ui: &mut egui::Ui, c: ThemeColors, series: &[f64]) {
    let height = 110.0_f32;
    let width = ui.available_width().max(220.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height + 20.0), Sense::hover());

    let plot = Rect::from_min_max(
        Pos2::new(rect.left() + 34.0, rect.top() + 8.0),
        Pos2::new(rect.right() - 10.0, rect.top() + height - 6.0),
    );
    let painter = ui.painter();

    painter.rect_filled(plot, egui::CornerRadius::same(6), c.container);
    painter.rect_stroke(
        plot,
        egui::CornerRadius::same(6),
        Stroke::new(1.0_f32, c.outline),
        egui::StrokeKind::Inside,
    );

    let max_val = series
        .iter()
        .copied()
        .fold(20.0_f64, f64::max)
        .max(20.0)
        * 1.15;
    let grid_max = (max_val / 10.0).ceil() * 10.0;

    // Horizontal reference lines (0, 50%, 100%)
    for frac in [0.0_f32, 0.5_f32, 1.0_f32] {
        let y = plot.bottom() - frac * plot.height();
        if frac > 0.0 && frac < 1.0 {
            painter.line_segment(
                [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
                Stroke::new(1.0_f32, c.outline),
            );
        }
        let lbl = format!("{:.0}", grid_max * frac as f64);
        painter.text(
            Pos2::new(plot.left() - 6.0, y),
            egui::Align2::RIGHT_CENTER,
            lbl,
            egui::FontId::proportional(10.0),
            c.text_muted,
        );
    }

    let n = series.len();
    let mut pts: Vec<Pos2> = Vec::with_capacity(n);
    let mut peak_idx = 0usize;
    let mut peak_val = -1.0_f64;

    for (i, &val) in series.iter().enumerate() {
        let t = if n > 1 {
            i as f32 / (n - 1) as f32
        } else {
            0.5
        };
        let x = plot.left() + t * plot.width();
        let fy = (val / grid_max).clamp(0.0, 1.0) as f32;
        let y = plot.bottom() - fy * plot.height();
        pts.push(Pos2::new(x, y));
        if val > peak_val {
            peak_val = val;
            peak_idx = i;
        }
    }

    // Translucent area fill using triangle strip mesh
    let fill_color = Color32::from_rgba_unmultiplied(c.accent.r(), c.accent.g(), c.accent.b(), 36);
    let mut mesh = Mesh::default();
    for i in 0..pts.len() {
        let p = pts[i];
        let base = Pos2::new(p.x, plot.bottom());
        mesh.colored_vertex(p, fill_color);
        mesh.colored_vertex(base, Color32::from_rgba_unmultiplied(c.accent.r(), c.accent.g(), c.accent.b(), 6));
        if i + 1 < pts.len() {
            let k = (i * 2) as u32;
            mesh.add_triangle(k, k + 1, k + 2);
            mesh.add_triangle(k + 2, k + 1, k + 3);
        }
    }
    painter.add(egui::Shape::mesh(mesh));

    // Line stroke
    painter.add(egui::Shape::line(pts.clone(), Stroke::new(2.0_f32, c.accent)));

    // Peak marker
    if let Some(&pp) = pts.get(peak_idx) {
        painter.circle_filled(pp, 3.8, c.accent);
        painter.circle_stroke(pp, 3.8, Stroke::new(1.5_f32, c.surface));
    }

    // Time axis labels
    let mid_sec = (n as f32 / 2.0).ceil() as usize;
    for (x, text, align) in [
        (plot.left(), "1s".to_string(), egui::Align2::LEFT_TOP),
        (plot.center().x, format!("{mid_sec}s"), egui::Align2::CENTER_TOP),
        (plot.right(), format!("{n}s"), egui::Align2::RIGHT_TOP),
    ] {
        painter.text(
            Pos2::new(x, plot.bottom() + 4.0),
            align,
            text,
            egui::FontId::proportional(10.0),
            c.text_muted,
        );
    }

    // Hover crosshair & tooltip
    if let Some(pos) = resp.hover_pos() {
        if plot.contains(pos) && n > 1 {
            let frac = ((pos.x - plot.left()) / plot.width()).clamp(0.0, 1.0);
            let idx = (frac * (n - 1) as f32).round() as usize;
            let p = pts[idx];
            painter.line_segment(
                [Pos2::new(p.x, plot.top()), Pos2::new(p.x, plot.bottom())],
                Stroke::new(1.0_f32, c.text_muted),
            );
            painter.circle_filled(p, 4.0, c.text_primary);
            resp.on_hover_text(format!("Second {} — {:.0} WPM", idx + 1, series[idx]));
        }
    }
}

fn build_prompt_job(
    target: &[char],
    typed: &[char],
    is_finished: bool,
    caret_style: CaretStyle,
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
            match caret_style {
                CaretStyle::Underline => TextFormat {
                    font_id: font.clone(),
                    color: c.accent,
                    background: c.accent_soft,
                    underline: Stroke::new(2.0_f32, c.accent),
                    line_height: Some(30.0),
                    ..Default::default()
                },
                CaretStyle::Block => TextFormat {
                    font_id: font.clone(),
                    color: c.bg,
                    background: c.accent,
                    line_height: Some(30.0),
                    ..Default::default()
                },
                CaretStyle::Bar => TextFormat {
                    font_id: font.clone(),
                    color: c.accent,
                    background: c.accent_soft,
                    line_height: Some(30.0),
                    ..Default::default()
                },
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

fn kpi(ui: &mut egui::Ui, c: ThemeColors, label: &str, value: &str, val_color: Color32) {
    card_frame(c, 10, 14, 10).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.vertical(|ui| {
            ui.label(RichText::new(label).size(10.0).strong().color(c.text_muted));
            ui.label(RichText::new(value).size(26.0).strong().color(val_color));
        });
    });
}

fn result_stat(ui: &mut egui::Ui, c: ThemeColors, label: &str, value: &str) {
    ui.vertical(|ui| {
        ui.label(RichText::new(label).size(11.0).color(c.text_muted));
        ui.label(RichText::new(value).size(24.0).strong().color(c.text_primary));
    });
}
