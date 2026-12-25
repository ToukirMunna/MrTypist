use crate::services::win32::hide_window;
use crate::services::{Palette, SharedState};
use crate::ui::analytics::AnalyticsView;
use crate::ui::dashboard;
use crate::ui::hud_settings;
use crate::ui::icons::{paint_nav_icon, NavIcon};
use crate::ui::settings_view;
use crate::ui::theme::{apply_palette, container_frame, format_int_commas, ThemeColors};
use crate::ui::typing_test::TypingTestView;
use chrono::Local;
use eframe::egui::{self, CornerRadius, Margin, RichText, Sense, Stroke, Vec2, ViewportCommand};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum NavSection {
    Dashboard,
    Test,
    Analytics,
    Hud,
    Settings,
}

pub struct MrTypistApp {
    shared: Arc<SharedState>,
    section: NavSection,
    test_view: TypingTestView,
    analytics_view: AnalyticsView,
    today_summary: String,
    last_summary_refresh: Instant,
    hwnd_captured: bool,
    start_minimized: bool,
}

impl MrTypistApp {
    pub fn new(shared: Arc<SharedState>, cc: &eframe::CreationContext<'_>, start_minimized: bool) -> Self {
        *shared.egui_ctx.lock().unwrap() = Some(cc.egui_ctx.clone());
        let analytics_view = AnalyticsView::new(&shared.storage);
        let today_summary = load_today_summary(&shared);
        Self {
            shared,
            section: NavSection::Dashboard,
            test_view: TypingTestView::new(),
            analytics_view,
            today_summary,
            last_summary_refresh: Instant::now(),
            hwnd_captured: false,
            start_minimized,
        }
    }

    fn capture_hwnd(&mut self, frame: &eframe::Frame) {
        if self.hwnd_captured {
            return;
        }
        if let Ok(wh) = frame.window_handle() {
            if let RawWindowHandle::Win32(h) = wh.as_raw() {
                let hwnd = h.hwnd.get();
                self.shared.main_hwnd.store(hwnd, Ordering::SeqCst);
                self.hwnd_captured = true;
                if self.start_minimized {
                    hide_window(hwnd);
                }
            }
        }
    }
}

impl eframe::App for MrTypistApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.capture_hwnd(frame);

        // Handle close-to-tray cleanly
        if ctx.input(|i| i.viewport().close_requested()) {
            let minimize_to_tray = self.shared.settings.lock().unwrap().minimize_to_tray;
            let quitting = self.shared.quit_requested.load(Ordering::SeqCst);
            if !quitting && minimize_to_tray {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                let hwnd = self.shared.main_hwnd.load(Ordering::SeqCst);
                if hwnd != 0 {
                    hide_window(hwnd);
                }
                return;
            }
        }

        if self.shared.show_main_requested.swap(false, Ordering::SeqCst) {
            self.today_summary = load_today_summary(&self.shared);
        }

        let theme_mode = self.shared.settings.lock().unwrap().theme_mode;
        let palette = Palette::resolve(theme_mode);
        let c = apply_palette(ctx, palette);

        self.test_view.tick(&self.shared.storage);
        let stats = *self.shared.latest_stats.lock().unwrap();

        if self.section == NavSection::Dashboard
            && self.last_summary_refresh.elapsed() >= Duration::from_secs(5)
        {
            self.today_summary = load_today_summary(&self.shared);
            self.last_summary_refresh = Instant::now();
        }

        // Sidebar
        egui::SidePanel::left("sidebar")
            .exact_width(215.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(c.surface)
                    .stroke(Stroke::new(1.0_f32, c.outline))
                    .inner_margin(Margin::symmetric(14, 18)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.add_space(2.0);
                    ui.label(RichText::new("MrTypist").size(19.0).strong().color(c.text_primary));
                    ui.label(RichText::new("Typing Suite & HUD").size(11.5).color(c.text_muted));
                    ui.add_space(20.0);

                    let items = [
                        ("Dashboard", NavSection::Dashboard, NavIcon::Dashboard),
                        ("Typing Test", NavSection::Test, NavIcon::Test),
                        ("Analytics", NavSection::Analytics, NavIcon::Analytics),
                        ("Floating HUD", NavSection::Hud, NavIcon::Hud),
                        ("Settings", NavSection::Settings, NavIcon::Settings),
                    ];
                    for (label, target, icon) in items {
                        if nav_button(ui, c, label, icon, self.section == target) {
                            self.section = target;
                            if target == NavSection::Analytics {
                                self.analytics_view.load(&self.shared.storage);
                            } else if target == NavSection::Dashboard {
                                self.today_summary = load_today_summary(&self.shared);
                            }
                        }
                        ui.add_space(4.0);
                    }

                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                        container_frame(c, 10, 12, 10).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let mut hud_enabled = self.shared.settings.lock().unwrap().hud_enabled;
                            if ui
                                .checkbox(
                                    &mut hud_enabled,
                                    RichText::new("Floating HUD").size(12.5).color(c.text_primary),
                                )
                                .changed()
                            {
                                {
                                    let mut cfg = self.shared.settings.lock().unwrap();
                                    cfg.hud_enabled = hud_enabled;
                                    cfg.save();
                                }
                                self.shared.notify_hud_changed();
                            }
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                ui.painter().circle_filled(rect.center(), 3.5, c.accent);
                                ui.label(
                                    RichText::new("Background Tracker: Active")
                                        .size(10.5)
                                        .color(c.text_secondary),
                                );
                            });
                        });
                    });
                });
            });

        // Main content area
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(c.bg).inner_margin(Margin::symmetric(28, 22)))
            .show(ctx, |ui| match self.section {
                NavSection::Dashboard => {
                    let mut reset = false;
                    dashboard::render(ui, c, &stats, &self.today_summary, &mut reset);
                    if reset {
                        self.shared.reset_session();
                    }
                }
                NavSection::Test => {
                    self.test_view.render(ui, c, &self.shared.storage);
                }
                NavSection::Analytics => {
                    self.analytics_view.render(ui, c, &self.shared.storage);
                }
                NavSection::Hud => {
                    hud_settings::render(ui, c, &self.shared);
                }
                NavSection::Settings => {
                    settings_view::render(ui, c, &self.shared);
                }
            });

        let active = stats.is_typing || stats.live_wpm > 0.0 || self.test_view.is_active();
        let delay = if active {
            Duration::from_millis(100)
        } else {
            Duration::from_millis(500)
        };
        ctx.request_repaint_after(delay);
    }
}

fn nav_button(
    ui: &mut egui::Ui,
    c: ThemeColors,
    label: &str,
    icon: NavIcon,
    selected: bool,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, CornerRadius::same(8), c.accent_soft);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(8), c.container);
    }
    let fg = if selected { c.accent } else { c.text_secondary };
    let icon_rect = egui::Rect::from_center_size(egui::Pos2::new(rect.left() + 20.0, rect.center().y), Vec2::splat(16.0));
    paint_nav_icon(ui.painter(), icon_rect, icon, fg);
    ui.painter().text(
        egui::Pos2::new(rect.left() + 38.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(13.5),
        if selected { c.text_primary } else { c.text_secondary },
    );
    resp.clicked()
}

fn load_today_summary(shared: &Arc<SharedState>) -> String {
    let today = Local::now().format("%Y-%m-%d").to_string();
    let list = shared.storage.get_recent_daily_stats(7);
    match list.into_iter().find(|d| d.date == today) {
        Some(stat) => {
            let mins = stat.active_seconds / 60.0;
            format!(
                "Today: {} keys  |  {mins:.1} min active  |  Peak {:.0} WPM",
                format_int_commas(stat.total_keys as i64),
                stat.peak_wpm
            )
        }
        None => "Today: 0 keys  |  0.0 min active  |  Peak 0 WPM".to_string(),
    }
}
