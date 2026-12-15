using MrTypist.Domain;
using MrTypist.Services;

namespace MrTypist.ViewModels;

public sealed class DashboardViewModel : ObservableObject
{
    private readonly TypingTracker _tracker;
    private readonly StorageService _storage;

    private string _liveWpm = "0";
    private string _peakWpm = "0";
    private string _avgWpm = "0";
    private string _liveCpm = "0";
    private string _totalKeys = "0";
    private string _activeTime = "00:00";
    private string _backspaceRatio = "0%";
    private string _avgCadence = "0 ms";
    private string _burstSummary = "Avg burst: 0 keys  |  Longest: 0  |  Pauses: 0";
    private string _categorySummary = "Letters 0  |  Digits 0  |  Punct 0  |  Space 0  |  Bksp 0";
    private string _todaySummary = "Today: 0 keys  |  0 min active  |  Peak 0 WPM";
    private bool _isTyping;

    public DashboardViewModel(TypingTracker tracker, StorageService storage)
    {
        _tracker = tracker;
        _storage = storage;
        ResetSessionCommand = new RelayCommand(() =>
        {
            _tracker.Reset();
            Refresh(_tracker.GetStats());
        });
        RefreshTodaySummary();
    }

    public string LiveWpm { get => _liveWpm; private set => SetProperty(ref _liveWpm, value); }
    public string PeakWpm { get => _peakWpm; private set => SetProperty(ref _peakWpm, value); }
    public string AvgWpm { get => _avgWpm; private set => SetProperty(ref _avgWpm, value); }
    public string LiveCpm { get => _liveCpm; private set => SetProperty(ref _liveCpm, value); }
    public string TotalKeys { get => _totalKeys; private set => SetProperty(ref _totalKeys, value); }
    public string ActiveTime { get => _activeTime; private set => SetProperty(ref _activeTime, value); }
    public string BackspaceRatio { get => _backspaceRatio; private set => SetProperty(ref _backspaceRatio, value); }
    public string AvgCadence { get => _avgCadence; private set => SetProperty(ref _avgCadence, value); }
    public string BurstSummary { get => _burstSummary; private set => SetProperty(ref _burstSummary, value); }
    public string CategorySummary { get => _categorySummary; private set => SetProperty(ref _categorySummary, value); }
    public string TodaySummary { get => _todaySummary; private set => SetProperty(ref _todaySummary, value); }
    public bool IsTyping { get => _isTyping; private set => SetProperty(ref _isTyping, value); }

    public RelayCommand ResetSessionCommand { get; }

    public void Refresh(TypingStats s)
    {
        LiveWpm = ((int)Math.Round(s.LiveWpm)).ToString();
        PeakWpm = ((int)Math.Round(s.PeakWpm)).ToString();
        AvgWpm = ((int)Math.Round(s.AvgWpm)).ToString();
        LiveCpm = s.LiveCpm.ToString();
        TotalKeys = s.TotalKeys.ToString("N0");
        ActiveTime = s.ActiveTime.TotalHours >= 1
            ? s.ActiveTime.ToString(@"hh\:mm\:ss")
            : s.ActiveTime.ToString(@"mm\:ss");
        BackspaceRatio = $"{s.BackspaceRatio:F1}%";
        AvgCadence = s.AvgInterKeyMs > 0 ? $"{s.AvgInterKeyMs:F0} ms" : "--";
        IsTyping = s.IsTyping;
        BurstSummary = $"Avg burst: {s.AvgBurstKeys:F0} keys  |  Longest: {s.LongestBurstKeys} keys  |  Pauses: {s.PauseCount}";
        CategorySummary = $"Letters {s.LettersCount}  |  Digits {s.DigitsCount}  |  Punct {s.PunctuationCount}  |  Space {s.WhitespaceCount}  |  Bksp {s.BackspaceCount}";
    }

    public void RefreshTodaySummary()
    {
        string today = DateTime.Now.ToString("yyyy-MM-dd");
        DailyStat? stat = _storage.GetRecentDailyStats(7).FirstOrDefault(d => d.Date == today);
        if (stat == null)
        {
            TodaySummary = "Today: 0 keys  |  0.0 min active  |  Peak 0 WPM";
        }
        else
        {
            double mins = stat.ActiveSeconds / 60.0;
            TodaySummary = $"Today: {stat.TotalKeys:N0} keys  |  {mins:F1} min active  |  Peak {stat.PeakWpm:F0} WPM";
        }
    }
}
