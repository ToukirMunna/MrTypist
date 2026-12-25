use crate::services::Palette;
use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, Visuals};

#[derive(Clone, Copy)]
pub struct ThemeColors {
    pub bg: Color32,
    pub surface: Color32,
    pub container: Color32,
    pub outline: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub error: Color32,
    pub idle: Color32,
}

impl From<Palette> for ThemeColors {
    fn from(p: Palette) -> Self {
        let rgb = |c: [u8; 3]| Color32::from_rgb(c[0], c[1], c[2]);
        Self {
            bg: rgb(p.bg),
            surface: rgb(p.surface),
            container: rgb(p.container),
            outline: rgb(p.outline),
            text_primary: rgb(p.text_primary),
            text_secondary: rgb(p.text_secondary),
            text_muted: rgb(p.text_muted),
            accent: rgb(p.accent),
            accent_soft: Color32::from_rgba_unmultiplied(
                p.accent_soft[0],
                p.accent_soft[1],
                p.accent_soft[2],
                p.accent_soft[3],
            ),
            error: rgb(p.error),
            idle: rgb(p.idle),
        }
    }
}

pub fn apply_palette(ctx: &egui::Context, p: Palette) -> ThemeColors {
    let c = ThemeColors::from(p);
    let mut visuals = if p.is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = c.bg;
    visuals.window_fill = c.surface;
    visuals.faint_bg_color = c.container;
    visuals.extreme_bg_color = c.bg;
    visuals.window_stroke = Stroke::new(1.0_f32, c.outline);

    visuals.widgets.noninteractive.bg_fill = c.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, c.outline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, c.text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = c.container;
    visuals.widgets.inactive.weak_bg_fill = c.container;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, c.outline);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, c.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(7);

    visuals.widgets.hovered.bg_fill = c.container;
    visuals.widgets.hovered.weak_bg_fill = c.container;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, c.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, c.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(7);

    visuals.widgets.active.bg_fill = c.accent_soft;
    visuals.widgets.active.weak_bg_fill = c.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, c.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, c.text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(7);

    visuals.selection.bg_fill = c.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, c.accent);

    ctx.set_visuals(visuals);
    c
}

pub fn card_frame(c: ThemeColors, radius: u8, pad_x: i8, pad_y: i8) -> egui::Frame {
    egui::Frame::NONE
        .fill(c.surface)
        .stroke(Stroke::new(1.0_f32, c.outline))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(Margin::symmetric(pad_x, pad_y))
}

pub fn accent_card_frame(c: ThemeColors, radius: u8, pad_x: i8, pad_y: i8) -> egui::Frame {
    egui::Frame::NONE
        .fill(c.surface)
        .stroke(Stroke::new(1.0_f32, c.accent))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(Margin::symmetric(pad_x, pad_y))
}

pub fn container_frame(c: ThemeColors, radius: u8, pad_x: i8, pad_y: i8) -> egui::Frame {
    egui::Frame::NONE
        .fill(c.container)
        .stroke(Stroke::new(1.0_f32, c.outline))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(Margin::symmetric(pad_x, pad_y))
}

pub fn format_duration(seconds: f64) -> String {
    let total = seconds.max(0.0) as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

pub fn format_int_commas(val: i64) -> String {
    let s = val.abs().to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3 + 1);
    if val < 0 {
        out.push('-');
    }
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
