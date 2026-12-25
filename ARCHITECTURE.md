# MrTypist Architecture

## Tech Stack
- **Language / Toolchain:** Rust 2021 (`stable-x86_64-pc-windows-gnullvm`, LLVM-MinGW clang linker)
- **Desktop UI:** `eframe` / `egui` `0.31` (`glow` backend, `default_fonts`)
- **Platform Integration:** Direct Win32 `extern "system"` FFI (`user32`, `gdi32`, `kernel32`, `shell32`, `advapi32`)
- **Persistence:** Windows built-in `winsqlite3.dll` loaded dynamically at runtime (`%LocalAppData%\MrTypist\mrtypist.db`) + JSON settings (`%LocalAppData%\MrTypist\settings.json`)
- **Other Crates:** `serde`, `serde_json`, `chrono`, `raw-window-handle` (100% offline build via `--offline`)
- **Testing:** Built-in Rust unit tests (`cargo test --offline`)

## Project Structure
- `src/main.rs` — Entry point (`#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`), `--minimized` flag handling, runtime startup, and `eframe` window bootstrap.
- `src/domain/` — Pure Rust typing engines and analytics (zero UI / Win32 / SQLite dependencies):
  - `models.rs` — Enums (`KeyCategory`, `TestMode`, `TestContentType`, `AppThemeMode`) and metric/persistence structs.
  - `word_bank.rs` — Curated word lists, quotes, code snippets, and weak-key targeted generator using a zero-dependency xorshift64 PRNG.
  - `tracker.rs` — Real-time rolling 4s WPM/CPM window, peak/avg WPM, idle decay, inter-key cadence, burst/pause tracking, and coarse key category counts.
  - `test_engine.rs` — In-app typing test state machine (Timed & Word-count modes), live net/raw WPM, accuracy, consistency %, per-second WPM series, and weak-key stats.
  - `metrics.rs` — Streak calculation (current & best days) and week-over-week average WPM trend.
- `src/services/` — Platform, persistence, and background thread:
  - `win32.rs` — Shared Win32 types, UTF-16 helpers, `%LocalAppData%\MrTypist` path helper, and core FFI bindings.
  - `sqlite_ffi.rs` — Runtime `LoadLibraryW("winsqlite3.dll")` + `GetProcAddress` wrapper with safe `Connection` / `Statement` types.
  - `storage.rs`, `storage_queries.rs` & `storage_export.rs` — Additive SQLite schema (`daily_stats`, `hourly_stats`, `test_results`, `app_stats`, `daily_app_stats`, `weak_keys`) in `WAL` mode, plus CSV/JSON export, non-destructive JSON backup import, Explorer folder launch, and granular reset operations.
  - `settings.rs` — PascalCase `settings.json` persistence (compatible with legacy integer `ThemeMode` values).
  - `keyboard_hook.rs` — Global `WH_KEYBOARD_LL` hook (supports `VK_PACKET`/`VK_PROCESSKEY` Unicode IMEs) emitting coarse key categories and modifier-shortcut flags only.
  - `foreground_app.rs` — 500ms-cached active foreground process name lookup (never reads window titles or text).
  - `theme_service.rs` — System/Light/Dark detection via `HKCU\...\Themes\Personalize` and semantic `Palette` colors.
  - `startup_service.rs` — Windows autostart toggle via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (`--minimized`).
  - `tray.rs` — `Shell_NotifyIconW` system tray icon with GDI alpha-blended 32×32 borderless badge (Live WPM, Today's Keys, or Daily Goal %), break-reminder notifications, dynamic tooltip, and context menu.
  - `hud.rs` — Native Win32 layered topmost floating HUD pill (`UpdateLayeredWindow`, per-pixel SDF anti-aliased rounded background, drag-to-move with lock toggle, click-through mode, idle auto-hide, opacity, expanded stats toggle, context menu).
  - `runtime.rs` — Dedicated Win32 message-pump thread hosting the keyboard hook (with app-exclusion auto-pause), global `Ctrl+Alt+P` pause hotkey, break reminder, tray icon, HUD window, 100ms UI/tray/HUD timer, and 5s SQLite flush timer.
- `src/ui/` — `egui` views and theming:
  - `app.rs` — Main `eframe::App` shell, sidebar navigation, close-to-tray interception, and periodic refresh scheduling.
  - `theme.rs` — `Palette` → `egui::Visuals` mapping, card frames, and formatting helpers.
  - `icons.rs` — Procedural vector navigation icons and 64×64 RGBA window icon matching `Assets/app.svg`.
  - `dashboard.rs`, `typing_test.rs`, `analytics.rs`, `hud_settings.rs`, `settings_view.rs` — Feature views.
- `Assets/` — App icon assets (`app.ico`, `app.svg`).
