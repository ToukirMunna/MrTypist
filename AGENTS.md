# AGENT MANDATES & CODING INVARIANTS

### 1. Discussion Gate
- Q&A/Discussion: NEVER edit project source files or run modifying commands. Chat first. Planning artifacts (`implementation_plan.md`, `walkthrough.md`) are permitted.
- Edit project code ONLY on explicit imperative instructions (e.g. "implement", "apply") or approved `implementation_plan.md`.
- Pre-existing Work Inviolability: Inspect `git status` before editing (if Git is initialized). NEVER reset, overwrite, stash, or discard pre-existing user changes.

### 2. Context Updates
- `ARCHITECTURE.md`: Update ONLY on structural changes (new projects, SQLite schema changes, tech stack, or DI/service changes).

### 3. Architecture & Line Ceilings
- Max 250 lines per production `.cs` file. Split large files into focused helpers or separate classes.
- Layer Purity:
  - `Domain/`: Pure C#. Zero `System.Windows` / WPF / Win32 dependencies.
  - `ViewModels/`: Exposes bindable properties/commands via `INotifyPropertyChanged`. Zero `Window` / `Dispatcher` / UI element references.
  - `Services/`: Platform hooks, SQLite persistence, theme management.
  - `Views/`: XAML + minimal code-behind (drag, focus, window lifecycle only).

### 4. Design System & Semantic Colors
- Use semantic theme `DynamicResource` tokens defined in `Themes/Dark.xaml` and `Themes/Light.xaml`.
- Themes: System, Light, Dark only.
- No pure `#000000` / `#FFFFFF`:
  - Light: BG `#F8F9FA`, Surface `#FEFEFE`, Container `#F1F3F5`.
  - Dark: BG `#121316`, Surface `#1A1C1E`, Container `#222428`.
- Subtle 1px `BorderBrush` (`OutlineBrush`) on cards and containers.
- WCAG AA contrast minimum for secondary text/controls; WCAG AAA (>= 7.0:1) for primary counters and headings.

### 5. Zero Emojis
- Vector icons (`Segoe Fluent Icons` / `Path` geometries) only. Emojis strictly banned in UI, code, and layouts.

### 6. Data Safety & Local Persistence
- SQLite local-first in `%LocalAppData%\MrTypist\mrtypist.db`.
- Schema changes must be additive and non-destructive (`CREATE TABLE IF NOT EXISTS`, versioned migrations).
- Privacy Invariant: Global background keyboard hook NEVER logs or stores typed characters—only timestamps and coarse key categories.

### 7. Verification Discipline
- `dotnet test`: Mandatory for `Domain/` engines and calculators.
- `dotnet build -c Release`: Mandatory after UI/XAML or project changes.
- Test Inviolability: Existing tests are immutable. NEVER delete, weaken, or comment out existing tests/assertions to make builds pass.

### 8. Git & GitHub Protocol
- Always `git add`, `git commit`, and `git push` to `main` automatically whenever an implemented change or fix is completed (never on pure Q&A/discussion).

