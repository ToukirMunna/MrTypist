# MrTypist Architecture

## Tech Stack
- **Runtime / UI:** .NET 8 (`net8.0-windows`), WPF
- **Persistence:** SQLite (`Microsoft.Data.Sqlite`) + JSON settings (`%LocalAppData%\MrTypist\`)
- **Testing:** xUnit (`MrTypist.Tests`)

## Project Structure
- `Domain/` — Pure C# typing engines and metric models (zero WPF dependencies):
  - `TypingModels.cs` — Immutable records/enums for live stats, test results, behavioral analytics.
  - `TypingTracker.cs` — Real-time rolling WPM/CPM, burst start, idle decay, active time, and backspace/cadence tracking.
  - `TypingTestEngine.cs` — In-app typing test state machine (Timed, Words, Quotes, Code Snippets), accuracy, consistency %, per-second WPM series, and weak-key stats.
  - `WordBank.cs` — Curated word lists, quotes, and code snippets.
- `Services/` — Platform & IO:
  - `KeyboardHook.cs` — Global `WH_KEYBOARD_LL` hook emitting coarse key categories without logging characters.
  - `StorageService.cs` — SQLite persistence for daily stats, hourly buckets, and completed typing tests.
  - `ThemeService.cs` — System / Light / Dark resource dictionary switching.
  - `AppSettings.cs` — JSON settings persistence.
- `ViewModels/` — MVVM layer (`ObservableObject`, `RelayCommand`, `MainViewModel`, `DashboardViewModel`, `TestViewModel`, `AnalyticsViewModel`, `HudViewModel`, `SettingsViewModel`).
- `Views/` — WPF windows and pages (`MainWindow`, `HudWindow`, `DashboardView`, `TestView`, `AnalyticsView`, `HudSettingsView`, `SettingsView`).
- `Themes/` — `Light.xaml` and `Dark.xaml` semantic color tokens.
