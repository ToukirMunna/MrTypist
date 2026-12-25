# AGENT MANDATES & CODING INVARIANTS

### 1. Discussion Gate
- Q&A/Discussion: NEVER edit project source files or run modifying commands. Chat first. Planning artifacts (`implementation_plan.md`, `walkthrough.md`) are permitted.
- Edit project code ONLY on explicit imperative instructions (e.g. "implement", "apply") or approved `implementation_plan.md`.
- Pre-existing Work Inviolability: Inspect `git status` before editing (if Git is initialized). NEVER reset, overwrite, stash, or discard pre-existing user changes.

### 2. Context Updates
- `ARCHITECTURE.md`: Update ONLY on structural changes (new modules, SQLite schema changes, tech stack, or service changes).

### 3. Architecture & Offline Discipline
- Keep production `.rs` modules focused and cleanly split by responsibility.
- Layer Purity:
  - `src/domain/`: Pure Rust typing engines, models, word bank, and metrics calculators. Zero `eframe`/`egui`/Win32/SQLite dependencies.
  - `src/services/`: Win32 FFI (`WH_KEYBOARD_LL`, foreground process lookup, system tray, native layered HUD, registry theme/startup), JSON settings, and dynamic `winsqlite3.dll` persistence.
  - `src/ui/`: `eframe`/`egui` desktop window, vector icons, semantic theme mapping, and views.
- Offline Dependencies: Build and test with `--offline` using only already-cached crates on this machine; never download new dependencies without explicit user approval.

### 4. Design System & Semantic Colors
- Use semantic color tokens defined in `Palette` (`src/services/theme_service.rs`) mapped into `ThemeColors` (`src/ui/theme.rs`).
- Themes: System, Light, Dark only.
- No pure `#000000` / `#FFFFFF`:
  - Light: BG `#F8F9FA`, Surface `#FEFEFE`, Container `#F1F3F5`.
  - Dark: BG `#121316`, Surface `#1A1C1E`, Container `#222428`.
- Subtle 1px outline strokes (`outline`) on cards and containers.
- WCAG AA contrast minimum for secondary text/controls; WCAG AAA (>= 7.0:1) for primary counters and headings.

### 5. Zero Emojis
- Vector icons (`src/ui/icons.rs` and SDF/line-drawn glyphs in `src/services/hud.rs`) only. Emojis strictly banned in UI, code, and layouts.

### 6. Data Safety & Local Persistence
- SQLite local-first in `%LocalAppData%\MrTypist\mrtypist.db` via Windows built-in `winsqlite3.dll` (`WAL` mode).
- Settings stored in `%LocalAppData%\MrTypist\settings.json` with PascalCase keys and integer `ThemeMode` (`0=System`, `1=Light`, `2=Dark`).
- Schema changes must be additive and non-destructive (`CREATE TABLE IF NOT EXISTS`, additive `ALTER TABLE` guards).
- Privacy Invariant: Global background keyboard hook NEVER logs or stores typed characters—only timestamps and coarse key categories.

### 7. Verification Discipline
- `cargo test --offline`: Mandatory for `src/domain/` engines and calculators.
- `cargo build --release --offline`: Mandatory after UI or project changes.
- Test Inviolability: Existing tests are immutable. NEVER delete, weaken, or comment out existing tests/assertions to make builds pass.

### 8. Git & GitHub Protocol
- Always `git add`, `git commit`, and `git push` to `main` automatically whenever an implemented change or fix is completed (never on pure Q&A/discussion).
