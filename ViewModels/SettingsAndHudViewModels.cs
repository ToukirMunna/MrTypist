using MrTypist.Domain;
using MrTypist.Services;

namespace MrTypist.ViewModels;

public sealed class HudViewModel : ObservableObject
{
    private readonly AppSettings _settings;

    private string _liveWpm = "0";
    private string _peakWpm = "0";
    private string _statsLine = "AVG 0 · 0 CPM · 0 KEYS · 00:00";
    private bool _isTyping;

    public HudViewModel(AppSettings settings)
    {
        _settings = settings;
    }

    public bool HudEnabled
    {
        get => _settings.HudEnabled;
        set
        {
            if (_settings.HudEnabled == value) return;
            _settings.HudEnabled = value;
            _settings.Save();
            OnPropertyChanged();
            HudVisibilityRequested?.Invoke(value);
        }
    }

    public bool ShowStats
    {
        get => _settings.HudShowStats;
        set
        {
            if (_settings.HudShowStats == value) return;
            _settings.HudShowStats = value;
            _settings.Save();
            OnPropertyChanged();
        }
    }

    public bool Topmost
    {
        get => _settings.HudTopmost;
        set
        {
            if (_settings.HudTopmost == value) return;
            _settings.HudTopmost = value;
            _settings.Save();
            OnPropertyChanged();
        }
    }

    public double Opacity
    {
        get => _settings.HudOpacity;
        set
        {
            double clamped = Math.Clamp(value, 0.35, 1.0);
            if (Math.Abs(_settings.HudOpacity - clamped) < 0.01) return;
            _settings.HudOpacity = clamped;
            _settings.Save();
            OnPropertyChanged();
        }
    }

    public string LiveWpm { get => _liveWpm; private set => SetProperty(ref _liveWpm, value); }
    public string PeakWpm { get => _peakWpm; private set => SetProperty(ref _peakWpm, value); }
    public string StatsLine { get => _statsLine; private set => SetProperty(ref _statsLine, value); }
    public bool IsTyping { get => _isTyping; private set => SetProperty(ref _isTyping, value); }

    public event Action<bool>? HudVisibilityRequested;

    public void Refresh(TypingStats s)
    {
        LiveWpm = ((int)Math.Round(s.LiveWpm)).ToString();
        PeakWpm = ((int)Math.Round(s.PeakWpm)).ToString();
        IsTyping = s.IsTyping;

        if (ShowStats)
        {
            int avg = (int)Math.Round(s.AvgWpm);
            string elapsed = s.ActiveTime.TotalHours >= 1
                ? s.ActiveTime.ToString(@"hh\:mm\:ss")
                : s.ActiveTime.ToString(@"mm\:ss");
            StatsLine = $"AVG {avg} · {s.LiveCpm} CPM · {s.TotalKeys} KEYS · {elapsed}";
        }
    }
}

public sealed class SettingsViewModel : ObservableObject
{
    private readonly AppSettings _settings;

    public SettingsViewModel(AppSettings settings)
    {
        _settings = settings;
        SetThemeCommand = new RelayCommand<string>(t =>
        {
            if (Enum.TryParse<AppThemeMode>(t, out var mode))
            {
                ThemeMode = mode;
            }
        });
    }

    public AppThemeMode ThemeMode
    {
        get => _settings.ThemeMode;
        set
        {
            if (_settings.ThemeMode == value) return;
            _settings.ThemeMode = value;
            _settings.Save();
            ThemeService.ApplyTheme(value);
            OnPropertyChanged();
        }
    }

    public bool MinimizeToTray
    {
        get => _settings.MinimizeToTray;
        set
        {
            if (_settings.MinimizeToTray == value) return;
            _settings.MinimizeToTray = value;
            _settings.Save();
            OnPropertyChanged();
        }
    }

    public bool StartWithWindows
    {
        get => StartupService.IsEnabled();
        set
        {
            StartupService.SetEnabled(value);
            OnPropertyChanged();
        }
    }

    public RelayCommand<string> SetThemeCommand { get; }
}
