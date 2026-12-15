using System.Windows;
using System.Windows.Threading;
using MrTypist.Domain;
using MrTypist.Services;
using MrTypist.ViewModels;
using MrTypist.Views;
using Forms = System.Windows.Forms;

namespace MrTypist;

public partial class App : Application
{
    private AppSettings _settings = null!;
    private StorageService _storage = null!;
    private TypingTracker _tracker = null!;
    private KeyboardHook _hook = null!;
    private HudViewModel _hudVm = null!;
    private readonly ForegroundAppService _foregroundApp = new();
    private readonly object _appLock = new();
    private readonly Dictionary<string, int> _pendingAppKeys = new(StringComparer.OrdinalIgnoreCase);

    private MainViewModel? _mainVm;
    private MainWindow? _mainWindow;
    private HudWindow? _hudWindow;
    private DispatcherTimer _uiTimer = null!;
    private DispatcherTimer _persistTimer = null!;
    private readonly TrayIconRenderer _trayRenderer = new();
    private Forms.NotifyIcon? _trayIcon;
    private string _lastTrayTooltip = string.Empty;

    private volatile bool _uiTimerRunning;
    private int _lastPersistedKeys, _lastPersistedBk, _lastPersistedLetters, _lastPersistedDigits, _lastPersistedPunct, _lastPersistedWs;
    private double _lastPersistedActiveSec;
    private bool _isExiting;

    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);

        _settings = AppSettings.Load();
        ThemeService.ApplyTheme(_settings.ThemeMode);

        _storage = new StorageService();
        _tracker = new TypingTracker();
        _hudVm = new HudViewModel(_settings);
        _hudVm.HudVisibilityRequested += OnHudVisibilityRequested;

        _hook = new KeyboardHook();
        _hook.KeyPressed += OnGlobalKeyPressed;
        _hook.Start();

        SetupTrayIcon();

        _uiTimer = new DispatcherTimer(DispatcherPriority.Background) { Interval = TimeSpan.FromMilliseconds(100) };
        _uiTimer.Tick += OnUiTimerTick;

        _persistTimer = new DispatcherTimer(DispatcherPriority.Background) { Interval = TimeSpan.FromSeconds(5) };
        _persistTimer.Tick += (_, _) => FlushActivityToDatabase();
        _persistTimer.Start();

        if (_settings.HudEnabled) EnsureHudWindow(show: true);
        if (!e.Args.Contains("--minimized", StringComparer.OrdinalIgnoreCase)) ShowMainWindow();
    }

    private void OnGlobalKeyPressed(KeyCategory category)
    {
        _tracker.RecordKeystroke(category);
        string appName = _foregroundApp.GetActiveAppName();
        lock (_appLock)
        {
            _pendingAppKeys.TryGetValue(appName, out int c);
            _pendingAppKeys[appName] = c + 1;
        }

        if (!_uiTimerRunning)
        {
            _uiTimerRunning = true;
            Dispatcher.BeginInvoke(EnsureUiTimerStarted);
        }
    }

    private void EnsureUiTimerStarted()
    {
        if (!_uiTimer.IsEnabled) _uiTimer.Start();
    }

    private void OnUiTimerTick(object? sender, EventArgs e)
    {
        TypingStats stats = _tracker.GetStats();

        if (_mainWindow is { IsVisible: true } && _mainVm != null)
        {
            if (_mainVm.IsDashboard) _mainVm.Dashboard.Refresh(stats);
            _mainVm.Test.Tick();
        }

        if (_hudWindow is { IsVisible: true }) _hudVm.Refresh(stats);
        UpdateTrayIcon(stats);

        bool testActive = _mainWindow is { IsVisible: true } && _mainVm?.Test.IsActive == true;
        if (stats.LiveWpm <= 0 && !stats.IsTyping && !testActive)
        {
            _uiTimer.Stop();
            _uiTimerRunning = false;
        }
    }

    private void OnHudVisibilityRequested(bool visible)
    {
        if (visible) EnsureHudWindow(show: true);
        else _hudWindow?.Hide();
    }

    private void EnsureHudWindow(bool show)
    {
        _hudWindow ??= new HudWindow(_hudVm, _settings, ShowMainWindow, ResetSession);
        if (show && !_hudWindow.IsVisible) _hudWindow.Show();
    }

    private void ShowMainWindow()
    {
        if (_mainWindow == null)
        {
            var dash = new DashboardViewModel(_tracker, _storage);
            var test = new TestViewModel(_storage);
            var analytics = new AnalyticsViewModel(_storage);
            var settings = new SettingsViewModel(_settings);
            _mainVm = new MainViewModel(dash, test, analytics, _hudVm, settings);

            _mainWindow = new MainWindow(_mainVm);
            _mainWindow.Closed += (_, _) =>
            {
                _mainWindow = null;
                _mainVm = null;
                if (!_isExiting && !_settings.MinimizeToTray) ExitApplication();
                else GC.Collect(2, GCCollectionMode.Optimized);
            };
        }

        if (!_mainWindow.IsVisible) _mainWindow.Show();
        if (_mainWindow.WindowState == WindowState.Minimized) _mainWindow.WindowState = WindowState.Normal;
        _mainWindow.Activate();
        EnsureUiTimerStarted();
    }

    private void ResetSession()
    {
        _tracker.Reset();
        TypingStats stats = _tracker.GetStats();
        _mainVm?.Dashboard.Refresh(stats);
        _hudVm.Refresh(stats);
        UpdateTrayIcon(stats);
    }

    private void SetupTrayIcon()
    {
        _trayIcon = new Forms.NotifyIcon
        {
            Icon = _trayRenderer.RenderIfChanged(0, false) ?? System.Drawing.SystemIcons.Application,
            Text = "MrTypist: 0 WPM",
            Visible = true
        };

        var menu = new Forms.ContextMenuStrip();
        menu.Items.Add("Open MrTypist", null, (_, _) => ShowMainWindow());
        menu.Items.Add("Toggle Floating HUD", null, (_, _) => _hudVm.HudEnabled = !_hudVm.HudEnabled);
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add("Exit", null, (_, _) => ExitApplication());

        _trayIcon.ContextMenuStrip = menu;
        _trayIcon.DoubleClick += (_, _) => ShowMainWindow();
    }

    private void UpdateTrayIcon(TypingStats stats)
    {
        if (_trayIcon == null) return;

        int live = (int)Math.Round(stats.LiveWpm);
        var icon = _trayRenderer.RenderIfChanged(live, stats.IsTyping);
        if (icon != null) _trayIcon.Icon = icon;

        int peak = (int)Math.Round(stats.PeakWpm);
        int avg = (int)Math.Round(stats.AvgWpm);
        string tip = $"MrTypist: {live} WPM | Peak {peak} | Avg {avg} | {stats.TotalKeys} keys";
        if (tip.Length > 63) tip = tip[..63];
        if (tip != _lastTrayTooltip)
        {
            _lastTrayTooltip = tip;
            _trayIcon.Text = tip;
        }
    }

    private void FlushActivityToDatabase()
    {
        TypingStats stats = _tracker.GetStats();
        if (stats.TotalKeys < _lastPersistedKeys)
        {
            _lastPersistedKeys = _lastPersistedBk = _lastPersistedLetters = _lastPersistedDigits = _lastPersistedPunct = _lastPersistedWs = 0;
            _lastPersistedActiveSec = 0;
        }

        int keysDelta = Math.Max(0, stats.TotalKeys - _lastPersistedKeys);
        double secDelta = Math.Max(0, stats.ActiveTime.TotalSeconds - _lastPersistedActiveSec);
        if (keysDelta > 0 || secDelta > 0)
        {
            _storage.RecordActivityDelta(
                keysDelta,
                Math.Max(0, stats.BackspaceCount - _lastPersistedBk),
                secDelta, stats.PeakWpm, stats.AvgWpm,
                Math.Max(0, stats.LettersCount - _lastPersistedLetters),
                Math.Max(0, stats.DigitsCount - _lastPersistedDigits),
                Math.Max(0, stats.PunctuationCount - _lastPersistedPunct),
                Math.Max(0, stats.WhitespaceCount - _lastPersistedWs),
                stats.AvgInterKeyMs);

            _lastPersistedKeys = stats.TotalKeys;
            _lastPersistedBk = stats.BackspaceCount;
            _lastPersistedLetters = stats.LettersCount;
            _lastPersistedDigits = stats.DigitsCount;
            _lastPersistedPunct = stats.PunctuationCount;
            _lastPersistedWs = stats.WhitespaceCount;
            _lastPersistedActiveSec = stats.ActiveTime.TotalSeconds;
        }

        Dictionary<string, int>? appSnapshot = null;
        lock (_appLock)
        {
            if (_pendingAppKeys.Count > 0)
            {
                appSnapshot = new Dictionary<string, int>(_pendingAppKeys);
                _pendingAppKeys.Clear();
            }
        }
        if (appSnapshot == null) return;

        int totalAppKeys = Math.Max(1, appSnapshot.Values.Sum());
        foreach (var kv in appSnapshot)
        {
            _storage.RecordAppActivityDelta(kv.Key, kv.Value, secDelta * (kv.Value / (double)totalAppKeys), stats.PeakWpm, stats.AvgWpm);
        }
    }

    private void ExitApplication()
    {
        _isExiting = true;
        _uiTimer.Stop();
        _persistTimer.Stop();
        FlushActivityToDatabase();
        _hook.Dispose();
        _trayIcon?.Dispose();
        _trayRenderer.Dispose();
        _settings.Save();
        Shutdown();
    }
}
