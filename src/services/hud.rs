use crate::domain::TypingStats;
use crate::services::theme_service::Palette;
use crate::services::win32::{
    to_wide, AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos,
    GetModuleHandleW, GetSystemMetrics, PostMessageW, SetForegroundWindow, ShowWindow,
    SystemParametersInfoW, TrackPopupMenu, BOOL, DWORD, HBITMAP, HBRUSH, HCURSOR, HDC, HFONT,
    HGDIOBJ, HICON, HINSTANCE, HMENU, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, SW_HIDE, SW_SHOW,
    UINT, WPARAM,
};
use std::ffi::c_void;

pub const HUD_CMD_OPEN: usize = 2001;
pub const HUD_CMD_TOGGLE_STATS: usize = 2002;
pub const HUD_CMD_HIDE: usize = 2003;
pub const HUD_CMD_RESET: usize = 2004;
pub const HUD_CMD_TOGGLE_LOCK: usize = 2005;

const WS_POPUP: DWORD = 0x8000_0000;
const WS_EX_LAYERED: DWORD = 0x0008_0000;
const WS_EX_TOPMOST: DWORD = 0x0000_0008;
const WS_EX_TOOLWINDOW: DWORD = 0x0000_0080;
const WS_EX_TRANSPARENT: DWORD = 0x0000_0020;
const GWL_EXSTYLE: i32 = -20;
const SWP_FRAMECHANGED: UINT = 0x0020;
const HWND_TOPMOST: HWND = -1;
const HWND_NOTOPMOST: HWND = -2;
const SWP_NOMOVE: UINT = 0x0002;
const SWP_NOSIZE: UINT = 0x0001;
const SWP_NOACTIVATE: UINT = 0x0010;
const ULW_ALPHA: DWORD = 0x0000_0002;
const WM_NULL: UINT = 0x0000;
const WM_NCLBUTTONDOWN: UINT = 0x00A1;
const HTCAPTION: WPARAM = 2;
const MF_STRING: UINT = 0x0000;
const MF_CHECKED: UINT = 0x0008;
const MF_SEPARATOR: UINT = 0x0800;
const TPM_RIGHTBUTTON: UINT = 0x0002;
const SPI_GETWORKAREA: UINT = 0x0030;
const SM_XVIRTUALSCREEN: i32 = 76;
const SM_YVIRTUALSCREEN: i32 = 77;
const SM_CXVIRTUALSCREEN: i32 = 78;
const SM_CYVIRTUALSCREEN: i32 = 79;

const HUD_WIDTH: i32 = 228;
const HUD_HEIGHT_COMPACT: i32 = 52;
const HUD_HEIGHT_EXPANDED: i32 = 78;

#[repr(C)]
struct WndClassExW {
    cb_size: UINT,
    style: UINT,
    lpfn_wnd_proc: extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HCURSOR,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: HICON,
}

#[repr(C)]
struct BlendFunction {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}

#[repr(C)]
struct BitmapInfoHeader {
    bi_size: DWORD,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: DWORD,
    bi_size_image: DWORD,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: DWORD,
    bi_clr_important: DWORD,
}

#[repr(C)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [u32; 1],
}

pub struct HudWindow {
    hwnd: HWND,
    visible: bool,
    topmost: bool,
    click_through: bool,
    show_stats: bool,
    width: i32,
    height: i32,
}

impl HudWindow {
    pub fn create(
        wnd_proc: extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT,
        left: Option<f64>,
        top: Option<f64>,
        topmost: bool,
        show_stats: bool,
    ) -> Self {
        let class_name = to_wide("MrTypistHudWindow");
        let title = to_wide("MrTypist HUD");
        let (x, y) = clamp_position(left, top);
        let height = if show_stats {
            HUD_HEIGHT_EXPANDED
        } else {
            HUD_HEIGHT_COMPACT
        };

        let hwnd = unsafe {
            let hinst = GetModuleHandleW(std::ptr::null());
            let wc = WndClassExW {
                cb_size: std::mem::size_of::<WndClassExW>() as UINT,
                style: 0,
                lpfn_wnd_proc: wnd_proc,
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: hinst,
                h_icon: 0,
                h_cursor: LoadCursorW(0, 32512 as *const u16),
                hbr_background: 0,
                lpsz_menu_name: std::ptr::null(),
                lpsz_class_name: class_name.as_ptr(),
                h_icon_sm: 0,
            };
            RegisterClassExW(&wc);

            let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | if topmost { WS_EX_TOPMOST } else { 0 };
            CreateWindowExW(
                ex,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                x,
                y,
                HUD_WIDTH,
                height,
                0,
                0,
                hinst,
                std::ptr::null(),
            )
        };

        Self {
            hwnd,
            visible: false,
            topmost,
            click_through: false,
            show_stats,
            width: HUD_WIDTH,
            height,
        }
    }

    pub fn is_toggle_button_hit(l_param: LPARAM) -> bool {
        let x = (l_param & 0xFFFF) as i16 as i32;
        let y = ((l_param >> 16) & 0xFFFF) as i16 as i32;
        x >= HUD_WIDTH - 34 && y <= 40
    }

    pub fn render(&mut self, stats: &TypingStats, palette: Palette, show_stats: bool, opacity: f64) {
        if self.hwnd == 0 {
            return;
        }
        self.show_stats = show_stats;
        let h = if show_stats {
            HUD_HEIGHT_EXPANDED
        } else {
            HUD_HEIGHT_COMPACT
        };
        self.height = h;
        let w = self.width;
        let alpha_const = (opacity.clamp(0.35, 1.0) * 255.0).round() as u8;

        unsafe {
            let screen_dc = GetDC(0);
            let mem_dc = CreateCompatibleDC(screen_dc);
            let bmi = BitmapInfo {
                bmi_header: BitmapInfoHeader {
                    bi_size: std::mem::size_of::<BitmapInfoHeader>() as DWORD,
                    bi_width: w,
                    bi_height: -h,
                    bi_planes: 1,
                    bi_bit_count: 32,
                    bi_compression: 0,
                    bi_size_image: 0,
                    bi_x_pels_per_meter: 0,
                    bi_y_pels_per_meter: 0,
                    bi_clr_used: 0,
                    bi_clr_important: 0,
                },
                bmi_colors: [0],
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(mem_dc, &bmi, 0, &mut bits, 0, 0);
            if bmp == 0 || bits.is_null() {
                DeleteDC(mem_dc);
                ReleaseDC(0, screen_dc);
                return;
            }
            let old_bmp = SelectObject(mem_dc, bmp);
            let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (w * h) as usize);

            paint_pill_background(pixels, w, h, palette, stats.is_typing, show_stats);

            let live_str = format!("{}", stats.live_wpm.round() as i32);
            let peak_str = format!("{}", stats.peak_wpm.round() as i32);
            let live_w = (live_str.len() as i32 * 16).max(20);

            blend_text(pixels, w, h, &live_str, 26, 6, live_w + 10, 34, 28, 600, "Segoe UI", palette.text_primary, 0);
            blend_text(pixels, w, h, "WPM", 26 + live_w + 2, 21, 40, 16, 10, 700, "Segoe UI", palette.text_secondary, 0);
            blend_text(pixels, w, h, "PEAK", 122, 10, 48, 13, 9, 700, "Segoe UI", palette.text_muted, 0);
            blend_text(pixels, w, h, &peak_str, 122, 22, 56, 18, 14, 600, "Segoe UI", palette.accent, 0);

            if show_stats {
                let total_secs = stats.active_seconds.max(0.0) as u64;
                let hrs = total_secs / 3600;
                let mins = (total_secs % 3600) / 60;
                let secs = total_secs % 60;
                let time_str = if hrs > 0 {
                    format!("{hrs:02}:{mins:02}:{secs:02}")
                } else {
                    format!("{mins:02}:{secs:02}")
                };
                let avg = stats.avg_wpm.round() as i32;
                let line = format!("AVG {avg} · {} CPM · {} KEYS · {time_str}", stats.live_cpm, stats.total_keys);
                blend_text(pixels, w, h, &line, 12, 52, w - 24, 18, 11, 500, "Consolas", palette.text_secondary, 0);
            }

            let mut src_pt = POINT { x: 0, y: 0 };
            let mut sz = SIZE { cx: w, cy: h };
            let blend = BlendFunction {
                blend_op: 0,
                blend_flags: 0,
                source_constant_alpha: alpha_const,
                alpha_format: 1,
            };
            UpdateLayeredWindow(
                self.hwnd,
                screen_dc,
                std::ptr::null(),
                &mut sz,
                mem_dc,
                &mut src_pt,
                0,
                &blend,
                ULW_ALPHA,
            );

            SelectObject(mem_dc, old_bmp);
            DeleteObject(bmp);
            DeleteDC(mem_dc);
            ReleaseDC(0, screen_dc);
        }
    }
}

impl Drop for HudWindow {
    fn drop(&mut self) {
        if self.hwnd != 0 {
            unsafe { DestroyWindow(self.hwnd) };
            self.hwnd = 0;
        }
    }
}

impl HudWindow {
    pub fn set_visible(&mut self, visible: bool) {
        if self.visible == visible || self.hwnd == 0 {
            return;
        }
        self.visible = visible;
        unsafe {
            ShowWindow(self.hwnd, if visible { SW_SHOW } else { SW_HIDE });
        }
    }

    pub fn set_topmost(&mut self, topmost: bool) {
        if self.topmost == topmost || self.hwnd == 0 {
            return;
        }
        self.topmost = topmost;
        unsafe {
            SetWindowPos(
                self.hwnd,
                if topmost { HWND_TOPMOST } else { HWND_NOTOPMOST },
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn set_click_through(&mut self, click_through: bool) {
        if self.click_through == click_through || self.hwnd == 0 {
            return;
        }
        self.click_through = click_through;
        unsafe {
            let ex = GetWindowLongW(self.hwnd, GWL_EXSTYLE) as DWORD;
            let next = if click_through {
                ex | WS_EX_TRANSPARENT
            } else {
                ex & !WS_EX_TRANSPARENT
            };
            SetWindowLongW(self.hwnd, GWL_EXSTYLE, next as i32);
            SetWindowPos(
                self.hwnd,
                0,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

/// Begins a native window drag without holding any application mutex.
pub fn begin_drag(hwnd: HWND) {
    unsafe {
        ReleaseCapture();
        SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION, 0);
    }
}

/// Reads a window's screen position directly from its HWND.
pub fn get_window_position(hwnd: HWND) -> Option<(f64, f64)> {
    if hwnd == 0 {
        return None;
    }
    let mut r = RECT::default();
    unsafe {
        if GetWindowRect(hwnd, &mut r) != 0 {
            return Some((r.left as f64, r.top as f64));
        }
    }
    None
}

/// Displays the HUD right-click context menu without holding any application mutex.
pub fn show_context_menu(hwnd: HWND, show_stats: bool, lock_position: bool) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu == 0 {
            return;
        }
        let open = to_wide("Open MrTypist");
        let stats = to_wide("Show Stats");
        let lock = to_wide("Lock Position");
        let hide = to_wide("Hide HUD");
        let reset = to_wide("Reset Session");
        AppendMenuW(menu, MF_STRING, HUD_CMD_OPEN, open.as_ptr());
        AppendMenuW(
            menu,
            MF_STRING | if show_stats { MF_CHECKED } else { 0 },
            HUD_CMD_TOGGLE_STATS,
            stats.as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING | if lock_position { MF_CHECKED } else { 0 },
            HUD_CMD_TOGGLE_LOCK,
            lock.as_ptr(),
        );
        AppendMenuW(menu, MF_STRING, HUD_CMD_HIDE, hide.as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, HUD_CMD_RESET, reset.as_ptr());

        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(menu, TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, std::ptr::null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
    }
}

fn clamp_position(left: Option<f64>, top: Option<f64>) -> (i32, i32) {
    unsafe {
        if let (Some(l), Some(t)) = (left, top) {
            let min_x = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let min_y = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let max_x = min_x + GetSystemMetrics(SM_CXVIRTUALSCREEN) - 120;
            let max_y = min_y + GetSystemMetrics(SM_CYVIRTUALSCREEN) - 60;
            return (
                (l as i32).clamp(min_x, max_x.max(min_x)),
                (t as i32).clamp(min_y, max_y.max(min_y)),
            );
        }
        let mut wa = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut RECT as *mut c_void, 0);
        (wa.right - HUD_WIDTH - 24, wa.bottom - HUD_HEIGHT_EXPANDED - 24)
    }
}

fn paint_pill_background(pixels: &mut [u32], w: i32, h: i32, p: Palette, is_typing: bool, show_stats: bool) {
    let radius = 12.0f32;
    let [br, bg, bb, ba] = p.hud_bg;
    let [or, og, ob] = p.outline;
    let [dr, dg, db] = if is_typing { p.accent } else { p.idle };

    for y in 0..h {
        for x in 0..w {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let cx = fx.clamp(radius, w as f32 - radius);
            let cy = fy.clamp(radius, h as f32 - radius);
            let dist = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt() - radius;
            let coverage = (0.5 - dist).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                pixels[(y * w + x) as usize] = 0;
                continue;
            }
            let is_border = dist > -1.15;
            let (mut r, mut g, mut b, mut a) = if is_border {
                (or as f32, og as f32, ob as f32, 240.0 * coverage)
            } else {
                (br as f32, bg as f32, bb as f32, ba as f32 * coverage)
            };

            if show_stats && y == 46 && x >= 12 && x < w - 12 {
                r = or as f32;
                g = og as f32;
                b = ob as f32;
                a = 220.0;
            }

            // Status dot on left
            let dot_d = ((fx - 15.0).powi(2) + (fy - 24.0).powi(2)).sqrt() - 3.3;
            let dot_cov = (0.5 - dot_d).clamp(0.0, 1.0);
            if dot_cov > 0.0 {
                r = r * (1.0 - dot_cov) + dr as f32 * dot_cov;
                g = g * (1.0 - dot_cov) + dg as f32 * dot_cov;
                b = b * (1.0 - dot_cov) + db as f32 * dot_cov;
                a = a.max(255.0 * dot_cov);
            }

            // Chevron toggle glyph at top-right (vector lines, zero emojis)
            let chev_x = w as f32 - 20.0;
            let chev_y = 22.0;
            let hit_chev = if show_stats {
                let d1 = dist_segment(fx, fy, chev_x - 4.0, chev_y - 2.0, chev_x, chev_y + 2.5);
                let d2 = dist_segment(fx, fy, chev_x, chev_y + 2.5, chev_x + 4.0, chev_y - 2.0);
                d1.min(d2)
            } else {
                let d1 = dist_segment(fx, fy, chev_x - 2.0, chev_y - 4.0, chev_x + 2.5, chev_y);
                let d2 = dist_segment(fx, fy, chev_x + 2.5, chev_y, chev_x - 2.0, chev_y + 4.0);
                d1.min(d2)
            };
            let chev_cov = (1.15 - hit_chev).clamp(0.0, 1.0);
            if chev_cov > 0.0 {
                let [mr, mg, mb] = p.text_muted;
                r = r * (1.0 - chev_cov) + mr as f32 * chev_cov;
                g = g * (1.0 - chev_cov) + mg as f32 * chev_cov;
                b = b * (1.0 - chev_cov) + mb as f32 * chev_cov;
                a = a.max(255.0 * chev_cov);
            }

            let af = a.clamp(0.0, 255.0) / 255.0;
            let pa = a.round() as u32;
            let pr = (r * af).round() as u32;
            let pg = (g * af).round() as u32;
            let pb = (b * af).round() as u32;
            pixels[(y * w + x) as usize] = (pa << 24) | (pr << 16) | (pg << 8) | pb;
        }
    }
}

fn dist_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay).max(0.001)).clamp(0.0, 1.0);
    ((pax - bax * h).powi(2) + (pay - bay * h).powi(2)).sqrt()
}

#[allow(clippy::too_many_arguments)]
fn blend_text(
    dst: &mut [u32], dst_w: i32, dst_h: i32, text: &str,
    ox: i32, oy: i32, bw: i32, bh: i32, px_size: i32, weight: i32,
    family: &str, color: [u8; 3], fmt_flags: UINT,
) {
    unsafe {
        let dc = CreateCompatibleDC(0);
        if dc == 0 {
            return;
        }
        let bmi = BitmapInfo {
            bmi_header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as DWORD,
                bi_width: bw,
                bi_height: -bh,
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: 0,
                bi_size_image: 0,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            bmi_colors: [0],
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bmi, 0, &mut bits, 0, 0);
        if bmp == 0 || bits.is_null() {
            DeleteDC(dc);
            return;
        }
        let old_bmp = SelectObject(dc, bmp);
        let mask = std::slice::from_raw_parts_mut(bits as *mut u32, (bw * bh) as usize);
        mask.fill(0);

        let face = to_wide(family);
        let font = CreateFontW(-px_size, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 4, 0, face.as_ptr());
        let old_font = SelectObject(dc, font);
        SetBkMode(dc, 1);
        SetTextColor(dc, 0x00FF_FFFF);

        let mut rc = RECT { left: 0, top: 0, right: bw, bottom: bh };
        let wtext = to_wide(text);
        DrawTextW(dc, wtext.as_ptr(), -1, &mut rc, 0x20 | 0x100 | 0x800 | fmt_flags);

        for y in 0..bh {
            let dy = oy + y;
            if dy < 0 || dy >= dst_h {
                continue;
            }
            for x in 0..bw {
                let dx = ox + x;
                if dx < 0 || dx >= dst_w {
                    continue;
                }
                let px = mask[(y * bw + x) as usize];
                let lum = (px & 0xFF).max((px >> 8) & 0xFF).max((px >> 16) & 0xFF);
                if lum == 0 {
                    continue;
                }
                let cov = lum as f32 / 255.0;
                let di = (dy * dst_w + dx) as usize;
                let dpx = dst[di];
                let da = ((dpx >> 24) & 0xFF) as f32;
                let dr = ((dpx >> 16) & 0xFF) as f32;
                let dg = ((dpx >> 8) & 0xFF) as f32;
                let db = (dpx & 0xFF) as f32;

                let nr = dr * (1.0 - cov) + color[0] as f32 * cov;
                let ng = dg * (1.0 - cov) + color[1] as f32 * cov;
                let nb = db * (1.0 - cov) + color[2] as f32 * cov;
                let na = da * (1.0 - cov) + 255.0 * cov;
                dst[di] = ((na.round() as u32) << 24)
                    | ((nr.round() as u32) << 16)
                    | ((ng.round() as u32) << 8)
                    | (nb.round() as u32);
            }
        }

        SelectObject(dc, old_font);
        DeleteObject(font);
        SelectObject(dc, old_bmp);
        DeleteObject(bmp);
        DeleteDC(dc);
    }
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(lpwcx: *const WndClassExW) -> u16;
    fn CreateWindowExW(
        dw_ex_style: DWORD, lp_class_name: *const u16, lp_window_name: *const u16, dw_style: DWORD,
        x: i32, y: i32, n_width: i32, n_height: i32, hwnd_parent: HWND, h_menu: HMENU,
        h_instance: HINSTANCE, lp_param: *const c_void,
    ) -> HWND;
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HCURSOR;
    fn SetWindowPos(hwnd: HWND, hwnd_after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: UINT) -> BOOL;
    fn GetWindowLongW(hwnd: HWND, n_index: i32) -> i32;
    fn SetWindowLongW(hwnd: HWND, n_index: i32, dw_new_long: i32) -> i32;
    fn GetWindowRect(hwnd: HWND, lp_rect: *mut RECT) -> BOOL;
    fn ReleaseCapture() -> BOOL;
    fn SendMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn GetDC(hwnd: HWND) -> HDC;
    fn ReleaseDC(hwnd: HWND, hdc: HDC) -> i32;
    fn UpdateLayeredWindow(
        hwnd: HWND, hdc_dst: HDC, ppt_dst: *const POINT, psize: *mut SIZE, hdc_src: HDC,
        ppt_src: *mut POINT, cr_key: u32, pblend: *const BlendFunction, dw_flags: DWORD,
    ) -> BOOL;
    fn DrawTextW(hdc: HDC, lpch_text: *const u16, cch_text: i32, lprc: *mut RECT, format: UINT) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> BOOL;
    fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    fn CreateDIBSection(
        hdc: HDC, lpbmi: *const BitmapInfo, usage: UINT,
        ppv_bits: *mut *mut c_void, h_section: isize, offset: DWORD,
    ) -> HBITMAP;
    fn CreateFontW(
        c_height: i32, c_width: i32, c_escapement: i32, c_orientation: i32, c_weight: i32,
        b_italic: DWORD, b_underline: DWORD, b_strike_out: DWORD, i_char_set: DWORD,
        i_out_precision: DWORD, i_clip_precision: DWORD, i_quality: DWORD, i_pitch_and_family: DWORD,
        psz_face_name: *const u16,
    ) -> HFONT;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
}
