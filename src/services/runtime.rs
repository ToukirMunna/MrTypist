use crate::domain::{KeyCategory, TypingStats, TypingTracker};
use crate::services::foreground_app::ForegroundAppService;
use crate::services::hud::{
    self, HudWindow, HUD_CMD_HIDE, HUD_CMD_OPEN, HUD_CMD_RESET, HUD_CMD_TOGGLE_LOCK,
    HUD_CMD_TOGGLE_STATS,
};
use crate::services::keyboard_hook;
use crate::services::settings::{normalize_app_name, AppSettings};
use crate::services::storage::StorageService;
use crate::services::theme_service::Palette;
use crate::services::tray::{
    self, TrayIcon, CMD_EXIT, CMD_OPEN_MAIN, CMD_TOGGLE_CLICK_THROUGH, CMD_TOGGLE_HUD,
    CMD_TOGGLE_PAUSE, WM_LBUTTONDBLCLK, WM_RBUTTONUP, WM_TRAY_CALLBACK,
};
use crate::services::win32::{
    restore_and_show_window, to_wide, DefWindowProcW, DispatchMessageW, GetCurrentThreadId,
    GetMessageW, GetModuleHandleW, KillTimer, PostMessageW, PostThreadMessageW, SetTimer,
    TranslateMessage, DWORD, HBRUSH, HCURSOR, HICON, HINSTANCE, HMENU, HWND, LPARAM, LRESULT, MSG,
    UINT, WPARAM,
};
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

const WM_CLOSE: UINT = 0x0010;
const WM_COMMAND: UINT = 0x0111;
const WM_TIMER: UINT = 0x0113;
const WM_QUIT: UINT = 0x0012;
const WM_LBUTTONDOWN: UINT = 0x0201;
const WM_RBUTTONUP_MSG: UINT = 0x0205;
const WM_EXITSIZEMOVE: UINT = 0x0232;
const WM_HOTKEY: UINT = 0x0312;
const WM_SYNC_HUD: UINT = 0x8002;
const TIMER_UI_TICK: usize = 1;
const TIMER_FLUSH_DB: usize = 2;
const HOTKEY_PAUSE_ID: i32 = 1;
const MOD_ALT: UINT = 0x0001;
const MOD_CONTROL: UINT = 0x0002;
const MOD_NOREPEAT: UINT = 0x4000;
const VK_P: UINT = 0x50;

#[derive(Default)]
struct PersistedCursor {
    keys: i32,
    bk: i32,
    letters: i32,
    digits: i32,
    punct: i32,
    ws: i32,
    shortcuts: i32,
    active_sec: f64,
}

pub struct SharedState {
    pub tracker: Mutex<TypingTracker>,
    pub settings: Mutex<AppSettings>,
    pub storage: StorageService,
    pub fg_app: Mutex<ForegroundAppService>,
    pub pending_app_keys: Mutex<HashMap<String, i32>>,
    pub latest_stats: Mutex<TypingStats>,
    pub main_hwnd: AtomicIsize,
    pub bg_thread_id: AtomicU32,
    pub msg_hwnd: AtomicIsize,
    pub egui_ctx: Mutex<Option<eframe::egui::Context>>,
    pub show_main_requested: AtomicBool,
    pub quit_requested: AtomicBool,
    pub tracking_paused: AtomicBool,
    pub active_app_excluded: AtomicBool,
    pub excluded_apps_lower: Mutex<Vec<String>>,
    cursor: Mutex<PersistedCursor>,
}

impl SharedState {
    pub fn new(settings: AppSettings, storage: StorageService) -> Arc<Self> {
        let excluded_apps_lower = settings.excluded_apps_normalized();
        Arc::new(Self {
            tracker: Mutex::new(TypingTracker::new()),
            settings: Mutex::new(settings),
            storage,
            fg_app: Mutex::new(ForegroundAppService::new()),
            pending_app_keys: Mutex::new(HashMap::new()),
            latest_stats: Mutex::new(TypingStats::default()),
            main_hwnd: AtomicIsize::new(0),
            bg_thread_id: AtomicU32::new(0),
            msg_hwnd: AtomicIsize::new(0),
            egui_ctx: Mutex::new(None),
            show_main_requested: AtomicBool::new(false),
            quit_requested: AtomicBool::new(false),
            tracking_paused: AtomicBool::new(false),
            active_app_excluded: AtomicBool::new(false),
            excluded_apps_lower: Mutex::new(excluded_apps_lower),
            cursor: Mutex::new(PersistedCursor::default()),
        })
    }

    pub fn sync_excluded_apps(&self) {
        let normalized = self.settings.lock().unwrap().excluded_apps_normalized();
        *self.excluded_apps_lower.lock().unwrap() = normalized;
    }

    pub fn is_app_excluded(&self, app_name: &str) -> bool {
        let norm = normalize_app_name(app_name);
        if norm.is_empty() {
            return false;
        }
        let list = self.excluded_apps_lower.lock().unwrap();
        list.iter().any(|item| item == &norm)
    }

    pub fn unflushed_key_delta(&self, total_keys: i32) -> i32 {
        let cur = self.cursor.lock().unwrap();
        if total_keys < cur.keys {
            total_keys.max(0)
        } else {
            (total_keys - cur.keys).max(0)
        }
    }

    pub fn reset_today_stats(&self) {
        self.storage.clear_today_stats();
        self.pending_app_keys.lock().unwrap().clear();
        *self.cursor.lock().unwrap() = PersistedCursor::default();
        self.reset_session();
    }

    pub fn notify_hud_changed(&self) {
        let hwnd = self.msg_hwnd.load(Ordering::Relaxed);
        if hwnd != 0 {
            unsafe {
                PostMessageW(hwnd, WM_SYNC_HUD, 0, 0);
            }
        }
    }

    pub fn request_show_main(&self) {
        self.show_main_requested.store(true, Ordering::SeqCst);
        let hwnd = self.main_hwnd.load(Ordering::Relaxed);
        if hwnd != 0 {
            restore_and_show_window(hwnd);
        }
        if let Some(ctx) = self.egui_ctx.lock().unwrap().as_ref() {
            ctx.request_repaint();
        }
    }

    pub fn request_quit(&self) {
        if self.quit_requested.swap(true, Ordering::SeqCst) {
            return;
        }
        // Release the global keyboard hook immediately so input/Explorer is never stalled.
        keyboard_hook::uninstall();
        self.flush_to_db();
        self.settings.lock().unwrap().save();

        let main_hwnd = self.main_hwnd.load(Ordering::Relaxed);
        if let Some(ctx) = self.egui_ctx.lock().unwrap().as_ref() {
            ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Close);
            ctx.request_repaint();
        }
        if main_hwnd != 0 {
            unsafe {
                PostMessageW(main_hwnd, WM_CLOSE, 0, 0);
            }
        }
    }

    pub fn reset_session(&self) {
        let stats = {
            let mut tr = self.tracker.lock().unwrap();
            tr.reset();
            tr.get_stats()
        };
        *self.latest_stats.lock().unwrap() = stats;
        self.notify_hud_changed();
    }

    pub fn flush_to_db(&self) {
        let stats = self.tracker.lock().unwrap().get_stats();
        let sec_delta = {
            let mut cur = self.cursor.lock().unwrap();
            if stats.total_keys < cur.keys {
                *cur = PersistedCursor::default();
            }
            let keys_delta = (stats.total_keys - cur.keys).max(0);
            let sd = (stats.active_seconds - cur.active_sec).max(0.0);
            if keys_delta > 0 || sd > 0.0 {
                self.storage.record_activity_delta(
                    keys_delta,
                    (stats.backspace_count - cur.bk).max(0),
                    sd,
                    stats.peak_wpm,
                    stats.avg_wpm,
                    (stats.letters_count - cur.letters).max(0),
                    (stats.digits_count - cur.digits).max(0),
                    (stats.punctuation_count - cur.punct).max(0),
                    (stats.whitespace_count - cur.ws).max(0),
                    stats.avg_inter_key_ms,
                    (stats.shortcut_count - cur.shortcuts).max(0),
                );
                cur.keys = stats.total_keys;
                cur.bk = stats.backspace_count;
                cur.letters = stats.letters_count;
                cur.digits = stats.digits_count;
                cur.punct = stats.punctuation_count;
                cur.ws = stats.whitespace_count;
                cur.shortcuts = stats.shortcut_count;
                cur.active_sec = stats.active_seconds;
            }
            sd
        };

        let snapshot: Option<HashMap<String, i32>> = {
            let mut map = self.pending_app_keys.lock().unwrap();
            if map.is_empty() {
                None
            } else {
                Some(std::mem::take(&mut *map))
            }
        };
        if let Some(apps) = snapshot {
            let total: i32 = apps.values().sum::<i32>().max(1);
            for (app, keys) in apps {
                self.storage.record_app_activity_delta(
                    &app,
                    keys,
                    sec_delta * (keys as f64 / total as f64),
                    stats.peak_wpm,
                    stats.avg_wpm,
                );
            }
        }
    }
}

struct BgContext {
    shared: Arc<SharedState>,
    tray: Option<TrayIcon>,
    hud: Option<HudWindow>,
    last_hud_render_active: bool,
    last_activity_instant: Instant,
    last_seen_keys: i32,
    today_db_keys: i32,
    last_today_refresh: Instant,
    hotkey_registered: bool,
    break_active_baseline_sec: f64,
    last_break_notify_instant: Instant,
}

static BG_CTX: OnceLock<Mutex<Option<BgContext>>> = OnceLock::new();

fn bg_slot() -> &'static Mutex<Option<BgContext>> {
    BG_CTX.get_or_init(|| Mutex::new(None))
}

pub struct BackgroundRuntime {
    shared: Arc<SharedState>,
    thread: Option<JoinHandle<()>>,
}

impl BackgroundRuntime {
    pub fn start(shared: Arc<SharedState>) -> Self {
        let s = Arc::clone(&shared);
        let thread = thread::spawn(move || {
            let tid = unsafe { GetCurrentThreadId() };
            s.bg_thread_id.store(tid, Ordering::SeqCst);

            let hwnd = create_message_window();
            s.msg_hwnd.store(hwnd, Ordering::SeqCst);

            let (
                hud_enabled,
                hud_left,
                hud_top,
                hud_topmost,
                hud_click_through,
                hud_show_stats,
                hud_opacity,
                theme_mode,
                hotkey_enabled,
                idle_timeout_secs,
            ) = {
                let cfg = s.settings.lock().unwrap();
                (
                    cfg.hud_enabled,
                    cfg.hud_left,
                    cfg.hud_top,
                    cfg.hud_topmost,
                    cfg.hud_click_through,
                    cfg.hud_show_stats,
                    cfg.hud_opacity,
                    cfg.theme_mode,
                    cfg.global_pause_hotkey_enabled,
                    cfg.idle_timeout_seconds,
                )
            };

            s.tracker
                .lock()
                .unwrap()
                .set_idle_threshold_seconds(idle_timeout_secs as f64);

            let tray = TrayIcon::new(hwnd);
            let mut hud = HudWindow::create(hud_wnd_proc, hud_left, hud_top, hud_topmost, hud_show_stats);
            hud.set_click_through(hud_click_through);
            let init_stats = s.tracker.lock().unwrap().get_stats();
            hud.render(&init_stats, Palette::resolve(theme_mode), hud_show_stats, hud_opacity);
            hud.set_visible(hud_enabled);

            let hotkey_registered = if hotkey_enabled {
                unsafe { RegisterHotKey(hwnd, HOTKEY_PAUSE_ID, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_P) != 0 }
            } else {
                false
            };

            let init_today_keys = s.storage.get_today_total_keys();
            *bg_slot().lock().unwrap() = Some(BgContext {
                shared: Arc::clone(&s),
                tray: Some(tray),
                hud: Some(hud),
                last_hud_render_active: false,
                last_activity_instant: Instant::now(),
                last_seen_keys: init_stats.total_keys,
                today_db_keys: init_today_keys,
                last_today_refresh: Instant::now(),
                hotkey_registered,
                break_active_baseline_sec: init_stats.active_seconds,
                last_break_notify_instant: Instant::now(),
            });

            let s_hook = Arc::clone(&s);
            keyboard_hook::install(move |cat: Option<KeyCategory>, is_shortcut: bool| {
                if s_hook.tracking_paused.load(Ordering::Relaxed) {
                    return;
                }
                let app = s_hook.fg_app.lock().unwrap().active_app_name();
                if s_hook.is_app_excluded(&app) {
                    s_hook.active_app_excluded.store(true, Ordering::Relaxed);
                    return;
                }
                s_hook.active_app_excluded.store(false, Ordering::Relaxed);
                if is_shortcut {
                    s_hook.tracker.lock().unwrap().record_shortcut();
                } else if let Some(c) = cat {
                    s_hook.tracker.lock().unwrap().record_keystroke(c);
                    *s_hook.pending_app_keys.lock().unwrap().entry(app).or_insert(0) += 1;
                }
            });

            unsafe {
                SetTimer(hwnd, TIMER_UI_TICK, 100, std::ptr::null());
                SetTimer(hwnd, TIMER_FLUSH_DB, 5000, std::ptr::null());
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                UnregisterHotKey(hwnd, HOTKEY_PAUSE_ID);
                KillTimer(hwnd, TIMER_UI_TICK);
                KillTimer(hwnd, TIMER_FLUSH_DB);
            }

            keyboard_hook::uninstall();
            s.flush_to_db();
            s.settings.lock().unwrap().save();
            *bg_slot().lock().unwrap() = None;
        });

        Self {
            shared,
            thread: Some(thread),
        }
    }

    pub fn shutdown(mut self) {
        let tid = self.shared.bg_thread_id.load(Ordering::SeqCst);
        if tid != 0 {
            unsafe {
                PostThreadMessageW(tid, WM_QUIT, 0, 0);
            }
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn sync_hud_and_tray(force_render: bool) {
    let mut guard = bg_slot().lock().unwrap();
    let Some(ctx) = guard.as_mut() else {
        return;
    };
    let stats = ctx.shared.tracker.lock().unwrap().get_stats();
    *ctx.shared.latest_stats.lock().unwrap() = stats;

    // Keep sidebar auto-pause status accurate even when user switches apps without typing.
    let active_app = ctx.shared.fg_app.lock().unwrap().active_app_name();
    let excluded = ctx.shared.is_app_excluded(&active_app);
    ctx.shared.active_app_excluded.store(excluded, Ordering::Relaxed);

    if force_render || ctx.last_today_refresh.elapsed() >= Duration::from_secs(5) {
        ctx.today_db_keys = ctx.shared.storage.get_today_total_keys();
        ctx.last_today_refresh = Instant::now();
    }
    let today_keys = ctx.today_db_keys + ctx.shared.unflushed_key_delta(stats.total_keys);

    let (
        enabled,
        show_stats,
        topmost,
        click_through,
        opacity,
        theme_mode,
        auto_hide_enabled,
        auto_hide_seconds,
        tray_metric_mode,
        daily_goal,
        hotkey_enabled,
        break_enabled,
        break_minutes,
        idle_timeout_secs,
    ) = {
        let cfg = ctx.shared.settings.lock().unwrap();
        (
            cfg.hud_enabled,
            cfg.hud_show_stats,
            cfg.hud_topmost,
            cfg.hud_click_through,
            cfg.hud_opacity,
            cfg.theme_mode,
            cfg.hud_auto_hide_enabled,
            cfg.hud_auto_hide_seconds,
            cfg.tray_metric_mode,
            cfg.daily_key_goal,
            cfg.global_pause_hotkey_enabled,
            cfg.break_reminder_enabled,
            cfg.break_reminder_minutes,
            cfg.idle_timeout_seconds,
        )
    };

    if force_render {
        ctx.shared
            .tracker
            .lock()
            .unwrap()
            .set_idle_threshold_seconds(idle_timeout_secs as f64);

        let msg_hwnd = ctx.shared.msg_hwnd.load(Ordering::Relaxed);
        if msg_hwnd != 0 && hotkey_enabled != ctx.hotkey_registered {
            if hotkey_enabled {
                ctx.hotkey_registered = unsafe {
                    RegisterHotKey(msg_hwnd, HOTKEY_PAUSE_ID, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_P) != 0
                };
            } else {
                unsafe { UnregisterHotKey(msg_hwnd, HOTKEY_PAUSE_ID) };
                ctx.hotkey_registered = false;
            }
        }
    }

    let is_active = stats.is_typing || stats.live_wpm > 0.0;
    if is_active || stats.total_keys != ctx.last_seen_keys {
        // Reset break baseline after a real >=3 minute idle pause.
        if ctx.last_activity_instant.elapsed() >= Duration::from_secs(180) {
            ctx.break_active_baseline_sec = stats.active_seconds;
        }
        ctx.last_activity_instant = Instant::now();
        ctx.last_seen_keys = stats.total_keys;
    }

    if break_enabled {
        if stats.active_seconds < ctx.break_active_baseline_sec {
            ctx.break_active_baseline_sec = stats.active_seconds;
        }
        let target_sec = break_minutes.clamp(10, 180) as f64 * 60.0;
        if stats.active_seconds - ctx.break_active_baseline_sec >= target_sec
            && ctx.last_break_notify_instant.elapsed() >= Duration::from_secs(60)
        {
            if let Some(tray) = ctx.tray.as_ref() {
                tray.show_notification(
                    "MrTypist Break Reminder",
                    &format!("You have been actively typing for {break_minutes} minutes. Consider a short rest."),
                );
            }
            ctx.break_active_baseline_sec = stats.active_seconds;
            ctx.last_break_notify_instant = Instant::now();
        }
    }

    if let Some(tray) = ctx.tray.as_mut() {
        tray.update(
            tray_metric_mode,
            stats.live_wpm.round() as i32,
            stats.peak_wpm.round() as i32,
            stats.avg_wpm.round() as i32,
            today_keys,
            daily_goal,
            stats.is_typing,
        );
    }

    let hud_should_show = if !enabled {
        false
    } else if auto_hide_enabled {
        let idle_limit = Duration::from_secs(auto_hide_seconds.clamp(2, 60) as u64);
        is_active || ctx.last_activity_instant.elapsed() < idle_limit
    } else {
        true
    };

    if let Some(hud) = ctx.hud.as_mut() {
        hud.set_topmost(topmost);
        hud.set_click_through(click_through);
        hud.set_visible(hud_should_show);
        if hud_should_show && (force_render || is_active || ctx.last_hud_render_active) {
            hud.render(&stats, Palette::resolve(theme_mode), show_stats, opacity);
        }
    }
    ctx.last_hud_render_active = is_active;
}

fn get_shared() -> Option<Arc<SharedState>> {
    bg_slot().lock().unwrap().as_ref().map(|c| Arc::clone(&c.shared))
}

extern "system" fn msg_wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            if w_param == TIMER_UI_TICK {
                sync_hud_and_tray(false);
            } else if w_param == TIMER_FLUSH_DB {
                if let Some(shared) = get_shared() {
                    shared.flush_to_db();
                }
            }
            0
        }
        WM_SYNC_HUD => {
            sync_hud_and_tray(true);
            0
        }
        WM_HOTKEY => {
            if w_param == HOTKEY_PAUSE_ID as usize {
                if let Some(shared) = get_shared() {
                    let cur = shared.tracking_paused.load(Ordering::Relaxed);
                    shared.tracking_paused.store(!cur, Ordering::Relaxed);
                    if let Some(ctx) = shared.egui_ctx.lock().unwrap().as_ref() {
                        ctx.request_repaint();
                    }
                }
            }
            0
        }
        WM_TRAY_CALLBACK => {
            let ev = l_param as usize;
            if ev == WM_LBUTTONDBLCLK {
                if let Some(shared) = get_shared() {
                    shared.request_show_main();
                }
            } else if ev == WM_RBUTTONUP {
                let (is_paused, click_through) = get_shared()
                    .map(|s| {
                        let p = s.tracking_paused.load(Ordering::Relaxed);
                        let ct = s.settings.lock().unwrap().hud_click_through;
                        (p, ct)
                    })
                    .unwrap_or((false, false));
                // MUST NOT hold bg_slot() mutex across modal TrackPopupMenu loop!
                tray::show_context_menu(hwnd, is_paused, click_through);
            }
            0
        }
        WM_COMMAND => {
            let cmd = w_param & 0xFFFF;
            if let Some(shared) = get_shared() {
                match cmd {
                    CMD_OPEN_MAIN => shared.request_show_main(),
                    CMD_TOGGLE_PAUSE => {
                        let cur = shared.tracking_paused.load(Ordering::Relaxed);
                        shared.tracking_paused.store(!cur, Ordering::Relaxed);
                    }
                    CMD_TOGGLE_HUD => {
                        {
                            let mut cfg = shared.settings.lock().unwrap();
                            cfg.hud_enabled = !cfg.hud_enabled;
                            cfg.save();
                        }
                        sync_hud_and_tray(true);
                    }
                    CMD_TOGGLE_CLICK_THROUGH => {
                        {
                            let mut cfg = shared.settings.lock().unwrap();
                            cfg.hud_click_through = !cfg.hud_click_through;
                            cfg.save();
                        }
                        sync_hud_and_tray(true);
                    }
                    CMD_EXIT => shared.request_quit(),
                    _ => {}
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
    }
}

extern "system" fn hud_wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            if HudWindow::is_toggle_button_hit(l_param) {
                if let Some(shared) = get_shared() {
                    let mut cfg = shared.settings.lock().unwrap();
                    cfg.hud_show_stats = !cfg.hud_show_stats;
                    cfg.save();
                }
                sync_hud_and_tray(true);
            } else {
                let locked = get_shared()
                    .map(|s| s.settings.lock().unwrap().hud_lock_position)
                    .unwrap_or(false);
                if !locked {
                    // MUST NOT hold bg_slot() mutex across modal drag loop!
                    hud::begin_drag(hwnd);
                }
            }
            0
        }
        WM_EXITSIZEMOVE => {
            if let Some((x, y)) = hud::get_window_position(hwnd) {
                if let Some(shared) = get_shared() {
                    let mut cfg = shared.settings.lock().unwrap();
                    cfg.hud_left = Some(x);
                    cfg.hud_top = Some(y);
                    cfg.save();
                }
            }
            0
        }
        WM_RBUTTONUP_MSG => {
            let (show_stats, lock_position) = get_shared()
                .map(|s| {
                    let cfg = s.settings.lock().unwrap();
                    (cfg.hud_show_stats, cfg.hud_lock_position)
                })
                .unwrap_or((true, false));
            // MUST NOT hold bg_slot() mutex across modal TrackPopupMenu loop!
            hud::show_context_menu(hwnd, show_stats, lock_position);
            0
        }
        WM_COMMAND => {
            let cmd = w_param & 0xFFFF;
            if let Some(shared) = get_shared() {
                match cmd {
                    HUD_CMD_OPEN => shared.request_show_main(),
                    HUD_CMD_TOGGLE_STATS => {
                        {
                            let mut cfg = shared.settings.lock().unwrap();
                            cfg.hud_show_stats = !cfg.hud_show_stats;
                            cfg.save();
                        }
                        sync_hud_and_tray(true);
                    }
                    HUD_CMD_TOGGLE_LOCK => {
                        let mut cfg = shared.settings.lock().unwrap();
                        cfg.hud_lock_position = !cfg.hud_lock_position;
                        cfg.save();
                    }
                    HUD_CMD_HIDE => {
                        {
                            let mut cfg = shared.settings.lock().unwrap();
                            cfg.hud_enabled = false;
                            cfg.save();
                        }
                        sync_hud_and_tray(true);
                    }
                    HUD_CMD_RESET => {
                        shared.reset_session();
                        sync_hud_and_tray(true);
                    }
                    _ => {}
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
    }
}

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

fn create_message_window() -> HWND {
    let class_name = to_wide("MrTypistMsgWindow");
    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        let wc = WndClassExW {
            cb_size: std::mem::size_of::<WndClassExW>() as UINT,
            style: 0,
            lpfn_wnd_proc: msg_wnd_proc,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinst,
            h_icon: 0,
            h_cursor: 0,
            hbr_background: 0,
            lpsz_menu_name: std::ptr::null(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: 0,
        };
        RegisterClassExW(&wc);
        CreateWindowExW(0, class_name.as_ptr(), class_name.as_ptr(), 0, 0, 0, 0, 0, -3, 0, hinst, std::ptr::null())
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
    fn RegisterHotKey(hwnd: HWND, id: i32, fs_modifiers: UINT, vk: UINT) -> i32;
    fn UnregisterHotKey(hwnd: HWND, id: i32) -> i32;
}
