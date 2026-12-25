use crate::domain::TrayMetricMode;
use crate::services::win32::{
    to_wide, AppendMenuW, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos, PostMessageW,
    SetForegroundWindow, TrackPopupMenu, BOOL, DWORD, HBITMAP, HDC, HFONT, HGDIOBJ, HICON, HWND,
    POINT, UINT,
};
use std::ffi::c_void;

pub const WM_TRAY_CALLBACK: UINT = 0x8001;
pub const WM_LBUTTONDBLCLK: usize = 0x0203;
pub const WM_RBUTTONUP: usize = 0x0205;

pub const CMD_OPEN_MAIN: usize = 1001;
pub const CMD_TOGGLE_HUD: usize = 1002;
pub const CMD_EXIT: usize = 1003;
pub const CMD_TOGGLE_PAUSE: usize = 1004;
pub const CMD_TOGGLE_CLICK_THROUGH: usize = 1005;

const NIM_ADD: DWORD = 0;
const NIM_MODIFY: DWORD = 1;
const NIM_DELETE: DWORD = 2;
const NIF_MESSAGE: UINT = 0x01;
const NIF_ICON: UINT = 0x02;
const NIF_TIP: UINT = 0x04;
const NIF_INFO: UINT = 0x10;
const NIIF_INFO: DWORD = 0x01;
const MF_STRING: UINT = 0x0000;
const MF_CHECKED: UINT = 0x0008;
const MF_SEPARATOR: UINT = 0x0800;
const TPM_RIGHTBUTTON: UINT = 0x0002;
const TPM_BOTTOMALIGN: UINT = 0x0020;
const WM_NULL: UINT = 0x0000;

#[repr(C)]
struct NotifyIconDataW {
    cb_size: DWORD,
    hwnd: HWND,
    u_id: UINT,
    u_flags: UINT,
    u_callback_message: UINT,
    h_icon: HICON,
    sz_tip: [u16; 128],
    dw_state: DWORD,
    dw_state_mask: DWORD,
    sz_info: [u16; 256],
    u_version: UINT,
    sz_info_title: [u16; 64],
    dw_info_flags: DWORD,
    guid_item: [u8; 16],
    h_balloon_icon: HICON,
}

#[repr(C)]
struct IconInfo {
    f_icon: BOOL,
    x_hotspot: DWORD,
    y_hotspot: DWORD,
    hbm_mask: HBITMAP,
    hbm_color: HBITMAP,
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

pub struct TrayIcon {
    hwnd: HWND,
    current_icon: HICON,
    last_label: String,
    last_highlight: bool,
    last_tip: String,
}

impl TrayIcon {
    pub fn new(hwnd: HWND) -> Self {
        let icon = render_badge_icon("0", false);
        let tray = Self {
            hwnd,
            current_icon: icon,
            last_label: "0".to_string(),
            last_highlight: false,
            last_tip: "MrTypist: 0 WPM".to_string(),
        };
        let mut nid = tray.base_nid(NIF_MESSAGE | NIF_ICON | NIF_TIP);
        nid.h_icon = icon;
        write_tip(&mut nid.sz_tip, &tray.last_tip);
        unsafe {
            Shell_NotifyIconW(NIM_ADD, &nid);
        }
        tray
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        metric_mode: TrayMetricMode,
        live_wpm: i32,
        peak_wpm: i32,
        avg_wpm: i32,
        today_keys: i32,
        daily_goal: i32,
        is_typing: bool,
    ) {
        let goal = daily_goal.max(1);
        let goal_pct = ((today_keys as f64 * 100.0) / goal as f64).round() as i32;
        let (label, highlight) = match metric_mode {
            TrayMetricMode::LiveWpm => (live_wpm.clamp(0, 999).to_string(), is_typing),
            TrayMetricMode::TodayKeys => (format_compact_keys(today_keys), is_typing),
            TrayMetricMode::DailyGoalPercent => {
                let txt = if goal_pct >= 999 {
                    "999".to_string()
                } else {
                    format!("{}%", goal_pct.max(0))
                };
                (txt, goal_pct >= 100 || is_typing)
            }
        };

        let mut flags = 0u32;
        if label != self.last_label || highlight != self.last_highlight {
            self.last_label = label.clone();
            self.last_highlight = highlight;
            let new_icon = render_badge_icon(&label, highlight);
            if new_icon != 0 {
                let old = self.current_icon;
                self.current_icon = new_icon;
                if old != 0 {
                    unsafe { DestroyIcon(old) };
                }
                flags |= NIF_ICON;
            }
        }

        let mut tip = format!(
            "MrTypist: {live_wpm} WPM | Today {today_keys} ({goal_pct}%) | Peak {peak_wpm} | Avg {avg_wpm}"
        );
        if tip.len() > 120 {
            tip.truncate(120);
        }
        if tip != self.last_tip {
            self.last_tip = tip;
            flags |= NIF_TIP;
        }

        if flags != 0 {
            let mut nid = self.base_nid(flags);
            nid.h_icon = self.current_icon;
            write_tip(&mut nid.sz_tip, &self.last_tip);
            unsafe {
                Shell_NotifyIconW(NIM_MODIFY, &nid);
            }
        }
    }

    pub fn show_notification(&self, title: &str, body: &str) {
        let mut nid = self.base_nid(NIF_INFO);
        nid.dw_info_flags = NIIF_INFO;
        write_wide(&mut nid.sz_info_title, title);
        write_wide(&mut nid.sz_info, body);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    fn base_nid(&self, flags: UINT) -> NotifyIconDataW {
        NotifyIconDataW {
            cb_size: std::mem::size_of::<NotifyIconDataW>() as DWORD,
            hwnd: self.hwnd,
            u_id: 1,
            u_flags: flags,
            u_callback_message: WM_TRAY_CALLBACK,
            h_icon: 0,
            sz_tip: [0; 128],
            dw_state: 0,
            dw_state_mask: 0,
            sz_info: [0; 256],
            u_version: 0,
            sz_info_title: [0; 64],
            dw_info_flags: 0,
            guid_item: [0; 16],
            h_balloon_icon: 0,
        }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        let nid = self.base_nid(0);
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &nid);
            if self.current_icon != 0 {
                DestroyIcon(self.current_icon);
            }
        }
    }
}

/// Displays the tray context menu without holding any application mutex.
pub fn show_context_menu(hwnd: HWND, is_paused: bool, click_through: bool) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu == 0 {
            return;
        }
        let open = to_wide("Open MrTypist");
        let pause = to_wide(if is_paused { "Resume Tracking" } else { "Pause Tracking" });
        let hud = to_wide("Toggle Floating HUD");
        let ct = to_wide("Click-Through HUD");
        let exit = to_wide("Exit");
        AppendMenuW(menu, MF_STRING, CMD_OPEN_MAIN, open.as_ptr());
        AppendMenuW(menu, MF_STRING, CMD_TOGGLE_PAUSE, pause.as_ptr());
        AppendMenuW(menu, MF_STRING, CMD_TOGGLE_HUD, hud.as_ptr());
        AppendMenuW(
            menu,
            MF_STRING | if click_through { MF_CHECKED } else { 0 },
            CMD_TOGGLE_CLICK_THROUGH,
            ct.as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(menu, MF_STRING, CMD_EXIT, exit.as_ptr());

        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            0,
            hwnd,
            std::ptr::null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
    }
}

fn write_tip(dst: &mut [u16; 128], text: &str) {
    write_wide(dst, text);
}

fn write_wide(dst: &mut [u16], text: &str) {
    let w = to_wide(text);
    let n = w.len().min(dst.len() - 1);
    dst[..n].copy_from_slice(&w[..n]);
    dst[n] = 0;
}

fn format_compact_keys(keys: i32) -> String {
    let k = keys.max(0);
    if k < 1000 {
        k.to_string()
    } else if k < 10_000 {
        format!("{:.1}k", k as f64 / 1000.0)
    } else if k < 1_000_000 {
        format!("{}k", k / 1000)
    } else {
        format!("{}m", k / 1_000_000)
    }
}

fn render_badge_icon(text: &str, highlight: bool) -> HICON {
    let size = 32i32;
    let font_px = match text.len() {
        1 => 30,
        2 => 23,
        3 => 17,
        _ => 13,
    };
    let (r, g, b): (u32, u32, u32) = if highlight {
        (52, 211, 153)
    } else {
        (229, 231, 235)
    };

    unsafe {
        let dc = CreateCompatibleDC(0);
        if dc == 0 {
            return 0;
        }
        let bmi = BitmapInfo {
            bmi_header: BitmapInfoHeader {
                bi_size: std::mem::size_of::<BitmapInfoHeader>() as DWORD,
                bi_width: size,
                bi_height: -size,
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
        let color_bmp = CreateDIBSection(dc, &bmi, 0, &mut bits, 0, 0);
        if color_bmp == 0 || bits.is_null() {
            DeleteDC(dc);
            return 0;
        }
        let old_bmp = SelectObject(dc, color_bmp);
        let pixels = std::slice::from_raw_parts_mut(bits as *mut u32, (size * size) as usize);
        pixels.fill(0);

        let face = to_wide("Segoe UI");
        let font = CreateFontW(-font_px, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 4, 0, face.as_ptr());
        let old_font = SelectObject(dc, font);
        SetBkMode(dc, 1);
        SetTextColor(dc, 0x00FF_FFFF);

        let mut rect = crate::services::win32::RECT {
            left: -2,
            top: 0,
            right: size + 2,
            bottom: size,
        };
        let wtext = to_wide(text);
        DrawTextW(dc, wtext.as_ptr(), -1, &mut rect, 0x01 | 0x04 | 0x20 | 0x100);

        for px in pixels.iter_mut() {
            let lum = (*px & 0xFF).max((*px >> 8) & 0xFF).max((*px >> 16) & 0xFF);
            if lum > 0 {
                let pr = (r * lum) / 255;
                let pg = (g * lum) / 255;
                let pb = (b * lum) / 255;
                *px = (lum << 24) | (pr << 16) | (pg << 8) | pb;
            } else {
                *px = 0;
            }
        }

        SelectObject(dc, old_font);
        DeleteObject(font);
        SelectObject(dc, old_bmp);

        let mask_bmp = CreateBitmap(size, size, 1, 1, std::ptr::null());
        let info = IconInfo {
            f_icon: 1,
            x_hotspot: 0,
            y_hotspot: 0,
            hbm_mask: mask_bmp,
            hbm_color: color_bmp,
        };
        let icon = CreateIconIndirect(&info);

        DeleteObject(mask_bmp);
        DeleteObject(color_bmp);
        DeleteDC(dc);
        icon
    }
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dw_message: DWORD, lp_data: *const NotifyIconDataW) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn DeleteDC(hdc: HDC) -> BOOL;
    fn SelectObject(hdc: HDC, h: HGDIOBJ) -> HGDIOBJ;
    fn DeleteObject(ho: HGDIOBJ) -> BOOL;
    fn CreateDIBSection(
        hdc: HDC,
        lpbmi: *const BitmapInfo,
        usage: UINT,
        ppv_bits: *mut *mut c_void,
        h_section: isize,
        offset: DWORD,
    ) -> HBITMAP;
    fn CreateBitmap(n_width: i32, n_height: i32, n_planes: UINT, n_bit_count: UINT, lp_bits: *const c_void) -> HBITMAP;
    fn CreateFontW(
        c_height: i32, c_width: i32, c_escapement: i32, c_orientation: i32, c_weight: i32,
        b_italic: DWORD, b_underline: DWORD, b_strike_out: DWORD, i_char_set: DWORD,
        i_out_precision: DWORD, i_clip_precision: DWORD, i_quality: DWORD, i_pitch_and_family: DWORD,
        psz_face_name: *const u16,
    ) -> HFONT;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn CreateIconIndirect(piconinfo: *const IconInfo) -> HICON;
    fn DrawTextW(
        hdc: HDC, lpch_text: *const u16, cch_text: i32,
        lprc: *mut crate::services::win32::RECT, format: UINT,
    ) -> i32;
}
