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
    private readonly ForegroundAppService _foregroundApp = new();
    private readonly object _appLock = new();
    private readonly Dictionary<string, int> _pendingAppKeys = new(StringComparer.OrdinalIgnoreCase);
    private MainViewModel _mainVm = null!;
    private MainWindow _mainWindow = null!;
    private HudWindow _hudWindow = null!;
    private DispatcherTimer _uiTimer = null!;
    private DispatcherTimer _persistTimer = null!;
    private readonly TrayIconRenderer _trayRenderer = new();
    private Forms.NotifyIcon? _trayIcon;
    private string _lastTrayTooltip = string.Empty;

    private int _lastPersistedKeys;
    private int _lastPersistedBk;
    private int _lastPersistedLetters;
    private int _lastPersistedDigits;
    private int _lastPersistedPunct;
    private int _lastPersistedWs;
    private double _lastPersistedActiveSec;
    private bool _isExiting;

    protected override void OnStartup(StartupEventArgs e)
    {
        base.OnStartup(e);

        _settings = AppSettings.Load();
        ThemeService.ApplyTheme(_settings.ThemeMode);

        _storage = new StorageService();
        _tracker = new TypingTracker();
        _hook = new KeyboardHook();
        _hook.KeyPressed += category =>
        {
            _tracker.RecordKeystroke(category);
            string appName = _foregroundApp.GetActiveAppName();
            lock (_appLock)
            {
                _pendingAppKeys.TryGetValue(appName, out int c);
                _pendingAppKeys[appName] = c + 1;
            }
        };
        _hook.Start();

        var dashboardVm = new DashboardViewModel(_tracker, _storage);
        var testVm = new TestViewModel(_storage);
        var analyticsVm = new AnalyticsViewModel(_storage);
        var hudVm = new HudViewModel(_settings);
        var settingsVm = new SettingsViewModel(_settings);

        _mainVm = new MainViewModel(dashboardVm, testVm, analyticsVm, hudVm, settingsVm);
        _mainWindow = new MainWindow(_mainVm, () => !_isExiting && _settings.MinimizeToTray);
        _hudWindow = new HudWindow(hudVm, _settings, ShowMainWindow, () => dashboardVm.ResetSessionCommand.Execute(null));

        hudVm.HudVisibilityRequested += visible =>
        {
            if (visible) _hudWindow.Show();
            else _hudWindow.Hide();
        };

        SetupTrayIcon();

        _uiTimer = new DispatcherTimer(DispatcherPriority.Render) { Interval = TimeSpan.FromMilliseconds(100) };
        _uiTimer.Tick += (_, _) =>
        {
            TypingStats stats = _tracker.GetStats();
            dashboardVm.Refresh(stats);
            hudVm.Refresh(stats);
            UpdateTrayIcon(stats);
            testVm.Tick();
        };
        _uiTimer.Start();

        _persistTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(5) };
        _persistTimer.Tick += (_, _) => FlushActivityToDatabase();
        _persistTimer.Start();

        bool startMinimized = e.Args.Contains("--minimized", StringComparer.OrdinalIgnoreCase);
        if (!startMinimized)
        {
            _mainWindow.Show();
        }
        if (_settings.HudEnabled)
        {
            _hudWindow.Show();
        }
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
        menu.Items.Add("Toggle Floating HUD", null, (_, _) => _mainVm.Hud.HudEnabled = !_mainVm.Hud.HudEnabled);
        menu.Items.Add(new Forms.ToolStripSeparator());
        menu.Items.Add("Exit", null, (_, _) => ExitApplication());

        _trayIcon.ContextMenuStrip = menu;
        _trayIcon.DoubleClick += (_, _) => ShowMainWindow();
    }

    private void ShowMainWindow()
    {
        if (!_mainWindow.IsVisible) _mainWindow.Show();
        if (_mainWindow.WindowState == WindowState.Minimized) _mainWindow.WindowState = WindowState.Normal;
        _mainWindow.Activate();
    }

    private void FlushActivityToDatabase()
    {
        TypingStats stats = _tracker.GetStats();
        if (stats.TotalKeys < _lastPersistedKeys)
        {
            _lastPersistedKeys = 0;
            _lastPersistedBk = 0;
            _lastPersistedLetters = 0;
            _lastPersistedDigits = 0;
            _lastPersistedPunct = 0;
            _lastPersistedWs = 0;
            _lastPersistedActiveSec = 0;
        }
        int keysDelta = Math.Max(0, stats.TotalKeys - _lastPersistedKeys);
        int bkDelta = Math.Max(0, stats.BackspaceCount - _lastPersistedBk);
        int letDelta = Math.Max(0, stats.LettersCount - _lastPersistedLetters);
        int digDelta = Math.Max(0, stats.DigitsCount - _lastPersistedDigits);
        int punDelta = Math.Max(0, stats.PunctuationCount - _lastPersistedPunct);
        int wsDelta = Math.Max(0, stats.WhitespaceCount - _lastPersistedWs);
        double secDelta = Math.Max(0, stats.ActiveTime.TotalSeconds - _lastPersistedActiveSec);

        if (keysDelta > 0 || secDelta > 0)
        {
            _storage.RecordActivityDelta(
                keysDelta, bkDelta, secDelta, stats.PeakWpm, stats.AvgWpm,
                letDelta, digDelta, punDelta, wsDelta, stats.AvgInterKeyMs);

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

        if (appSnapshot != null)
        {
            int totalAppKeys = Math.Max(1, appSnapshot.Values.Sum());
            foreach (var kv in appSnapshot)
            {
                double appSec = secDelta * (kv.Value / (double)totalAppKeys);
                _storage.RecordAppActivityDelta(kv.Key, kv.Value, appSec, stats.PeakWpm, stats.AvgWpm);
            }
        }
    }

    private void UpdateTrayIcon(TypingStats stats)
    {
        if (_trayIcon == null) return;

        int live = (int)Math.Round(stats.LiveWpm);
        var icon = _trayRenderer.RenderIfChanged(live, stats.IsTyping);
        if (icon != null)
        {
            _trayIcon.Icon = icon;
        }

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
