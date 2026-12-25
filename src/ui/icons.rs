use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

#[derive(Clone, Copy)]
pub enum NavIcon {
    Dashboard,
    Test,
    Analytics,
    Hud,
    Settings,
}

pub fn paint_nav_icon(painter: &egui::Painter, rect: Rect, icon: NavIcon, color: Color32) {
    let c = rect.center();
    let st = Stroke::new(1.5_f32, color);
    match icon {
        NavIcon::Dashboard => {
            let pts = vec![
                Pos2::new(c.x - 6.0, c.y + 0.5),
                Pos2::new(c.x, c.y - 5.5),
                Pos2::new(c.x + 6.0, c.y + 0.5),
            ];
            painter.add(egui::Shape::line(pts, st));
            let base = Rect::from_min_max(Pos2::new(c.x - 4.5, c.y), Pos2::new(c.x + 4.5, c.y + 6.0));
            painter.rect_stroke(base, 1.0, st, egui::StrokeKind::Middle);
        }
        NavIcon::Test => {
            let body = Rect::from_center_size(c, Vec2::new(14.0, 9.5));
            painter.rect_stroke(body, 2.0, st, egui::StrokeKind::Middle);
            for row in [-1.8f32, 1.8] {
                for col in [-4.0f32, -1.3, 1.3, 4.0] {
                    painter.rect_filled(
                        Rect::from_center_size(Pos2::new(c.x + col, c.y + row), Vec2::new(1.5, 1.5)),
                        0.5,
                        color,
                    );
                }
            }
        }
        NavIcon::Analytics => {
            let bars = [(-4.5f32, 4.5f32), (0.0, 9.0), (4.5, 6.5)];
            for (dx, h) in bars {
                let r = Rect::from_min_max(
                    Pos2::new(c.x + dx - 1.5, c.y + 5.5 - h),
                    Pos2::new(c.x + dx + 1.5, c.y + 5.5),
                );
                painter.rect_filled(r, 1.0, color);
            }
        }
        NavIcon::Hud => {
            let pill = Rect::from_center_size(Pos2::new(c.x, c.y - 1.0), Vec2::new(14.0, 9.0));
            painter.rect_stroke(pill, 2.0, st, egui::StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(c.x - 4.0, c.y + 5.5), Pos2::new(c.x + 4.0, c.y + 5.5)],
                st,
            );
        }
        NavIcon::Settings => {
            painter.circle_stroke(c, 3.2, st);
            for i in 0..8 {
                let ang = (i as f32) * std::f32::consts::FRAC_PI_4;
                let p0 = Pos2::new(c.x + ang.cos() * 4.5, c.y + ang.sin() * 4.5);
                let p1 = Pos2::new(c.x + ang.cos() * 6.5, c.y + ang.sin() * 6.5);
                painter.line_segment([p0, p1], Stroke::new(1.6_f32, color));
            }
        }
    }
}

/// Procedural 64x64 RGBA window icon matching Assets/app.svg.
pub fn build_app_icon() -> egui::IconData {
    let size = 64u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let scale = size as f32 / 256.0;

    let set_px = |buf: &mut [u8], x: u32, y: u32, r: u8, g: u8, b: u8, a: u8| {
        let i = ((y * size + x) * 4) as usize;
        buf[i] = r;
        buf[i + 1] = g;
        buf[i + 2] = b;
        buf[i + 3] = a;
    };

    let inside_rr = |px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, rad: f32| -> bool {
        let cx = px.clamp(x + rad, x + w - rad);
        let cy = py.clamp(y + rad, y + h - rad);
        (px - cx).powi(2) + (py - cy).powi(2) <= rad * rad
    };

    for y in 0..size {
        for x in 0..size {
            let sx = (x as f32 + 0.5) / scale;
            let sy = (y as f32 + 0.5) / scale;

            if !inside_rr(sx, sy, 12.0, 12.0, 232.0, 232.0, 52.0) {
                continue;
            }
            // Badge border/fill
            let mut col = if !inside_rr(sx, sy, 18.0, 18.0, 220.0, 220.0, 46.0) {
                [0x2F, 0x33, 0x3B, 0xFF]
            } else {
                [0x1A, 0x1C, 0x1E, 0xFF]
            };
            // Keycap skirt
            if inside_rr(sx, sy, 44.0, 52.0, 168.0, 156.0, 28.0) {
                col = if !inside_rr(sx, sy, 48.0, 56.0, 160.0, 148.0, 24.0) {
                    [0x2F, 0x33, 0x3B, 0xFF]
                } else {
                    [0x12, 0x13, 0x16, 0xFF]
                };
            }
            // Keycap top face
            if inside_rr(sx, sy, 44.0, 44.0, 168.0, 142.0, 26.0) {
                col = if !inside_rr(sx, sy, 49.0, 49.0, 158.0, 132.0, 21.0) {
                    [0x34, 0xD3, 0x99, 0xFF]
                } else {
                    [0x22, 0x24, 0x28, 0xFF]
                };
            }
            // Geometric 'T'
            if inside_rr(sx, sy, 78.0, 80.0, 76.0, 16.0, 4.0)
                || inside_rr(sx, sy, 108.0, 80.0, 16.0, 72.0, 4.0)
            {
                col = [0xF9, 0xFA, 0xFB, 0xFF];
            }
            // Emerald caret
            if inside_rr(sx, sy, 164.0, 76.0, 12.0, 80.0, 6.0) {
                col = [0x34, 0xD3, 0x99, 0xFF];
            }

            set_px(&mut rgba, x, y, col[0], col[1], col[2], col[3]);
        }
    }

    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}
