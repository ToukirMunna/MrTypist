using System.Collections.ObjectModel;
using MrTypist.Domain;
using MrTypist.Services;

namespace MrTypist.ViewModels;

public sealed record BarItem(string Label, double Value, double BarHeight, string Tooltip);

public sealed class AnalyticsViewModel : ObservableObject
{
    private readonly StorageService _storage;

    private string _allTimeKeys = "0";
    private string _allTimeHours = "0.0 hrs";
    private string _allTimePeak = "0 WPM";
    private string _avgBackspaceRate = "0.0%";
    private string _peakHourLabel = "--";
    private string _streakText = "0 days (Best: 0)";
    private string _weekDeltaText = "--";
    private string _longTermCadence = "--";
    private string _categoryMixText = "Letters 0%  |  Digits 0%  |  Punct 0%  |  Space 0%";

    public AnalyticsViewModel(StorageService storage)
    {
        _storage = storage;
        RefreshCommand = new RelayCommand(Load);
        Load();
    }

    public ObservableCollection<BarItem> DailyBars { get; } = new();
    public ObservableCollection<BarItem> HourlyBars { get; } = new();
    public ObservableCollection<AppUsageStat> AppStats { get; } = new();
    public ObservableCollection<WeakKeyStat> WeakKeys { get; } = new();
    public ObservableCollection<TestResult> TestHistory { get; } = new();

    public string AllTimeKeys { get => _allTimeKeys; private set => SetProperty(ref _allTimeKeys, value); }
    public string AllTimeHours { get => _allTimeHours; private set => SetProperty(ref _allTimeHours, value); }
    public string AllTimePeak { get => _allTimePeak; private set => SetProperty(ref _allTimePeak, value); }
    public string AvgBackspaceRate { get => _avgBackspaceRate; private set => SetProperty(ref _avgBackspaceRate, value); }
    public string PeakHourLabel { get => _peakHourLabel; private set => SetProperty(ref _peakHourLabel, value); }
    public string StreakText { get => _streakText; private set => SetProperty(ref _streakText, value); }
    public string WeekDeltaText { get => _weekDeltaText; private set => SetProperty(ref _weekDeltaText, value); }
    public string LongTermCadence { get => _longTermCadence; private set => SetProperty(ref _longTermCadence, value); }
    public string CategoryMixText { get => _categoryMixText; private set => SetProperty(ref _categoryMixText, value); }

    public RelayCommand RefreshCommand { get; }

    public void Load()
    {
        var allDaily = _storage.GetRecentDailyStats(60);
        var recent14 = allDaily.TakeLast(14).ToList();

        long totalKeys = recent14.Sum(d => (long)d.TotalKeys);
        long totalBk = recent14.Sum(d => (long)d.BackspaceKeys);
        double totalSec = recent14.Sum(d => d.ActiveSeconds);
        double peak = recent14.Count > 0 ? recent14.Max(d => d.PeakWpm) : 0;

        AllTimeKeys = totalKeys.ToString("N0");
        AllTimeHours = $"{totalSec / 3600.0:F1} hrs";
        AllTimePeak = $"{peak:F0} WPM";
        AvgBackspaceRate = totalKeys > 0 ? $"{(totalBk * 100.0) / totalKeys:F1}%" : "0.0%";

        var streaks = MetricsCalculator.CalculateStreaks(allDaily, DateTime.Now);
        StreakText = $"{streaks.CurrentStreakDays}d (Best {streaks.BestStreakDays}d)";
        WeekDeltaText = streaks.LastWeekAvgWpm > 0
            ? $"{streaks.ThisWeekAvgWpm:F0} WPM ({(streaks.WeekDeltaPercent >= 0 ? "+" : "")}{streaks.WeekDeltaPercent:F0}%)"
            : $"{streaks.ThisWeekAvgWpm:F0} WPM";

        var cadDays = recent14.Where(d => d.AvgCadenceMs > 0).ToList();
        LongTermCadence = cadDays.Count > 0 ? $"{cadDays.Average(d => d.AvgCadenceMs):F0} ms" : "--";

        long let = recent14.Sum(d => (long)d.LettersKeys);
        long dig = recent14.Sum(d => (long)d.DigitsKeys);
        long pun = recent14.Sum(d => (long)d.PunctKeys);
        long ws = recent14.Sum(d => (long)d.WhitespaceKeys);
        long catTotal = Math.Max(1, let + dig + pun + ws);
        CategoryMixText = $"Letters {let * 100.0 / catTotal:F0}%  |  Digits {dig * 100.0 / catTotal:F0}%  |  Punct {pun * 100.0 / catTotal:F0}%  |  Space {ws * 100.0 / catTotal:F0}%";

        DailyBars.Clear();
        int maxDailyKeys = Math.Max(1, recent14.Count > 0 ? recent14.Max(d => d.TotalKeys) : 1);
        foreach (var d in recent14)
        {
            string shortDate = d.Date.Length >= 10 ? d.Date[5..] : d.Date;
            double h = Math.Max(4, (d.TotalKeys / (double)maxDailyKeys) * 110.0);
            DailyBars.Add(new BarItem(shortDate, d.TotalKeys, h, $"{d.Date}: {d.TotalKeys:N0} keys | Peak {d.PeakWpm:F0} WPM"));
        }

        var hourly = _storage.GetHourlyStats();
        HourlyBars.Clear();
        int maxHourKeys = Math.Max(1, hourly.Max(h => h.TotalKeys));
        var bestHour = hourly.OrderByDescending(h => h.PeakWpm).FirstOrDefault();
        PeakHourLabel = bestHour != null && bestHour.TotalKeys > 0
            ? $"{bestHour.Hour:00}:00 ({bestHour.PeakWpm:F0} WPM)"
            : "--";

        foreach (var hr in hourly)
        {
            double h = Math.Max(4, (hr.TotalKeys / (double)maxHourKeys) * 90.0);
            HourlyBars.Add(new BarItem($"{hr.Hour:00}", hr.TotalKeys, h, $"{hr.Hour:00}:00 - {hr.TotalKeys:N0} keys | Peak {hr.PeakWpm:F0} WPM"));
        }

        AppStats.Clear();
        foreach (var app in _storage.GetAppStats(8))
        {
            AppStats.Add(app);
        }

        WeakKeys.Clear();
        foreach (var wk in _storage.GetTopWeakKeys(8))
        {
            WeakKeys.Add(wk);
        }

        TestHistory.Clear();
        foreach (var t in _storage.GetRecentTests(15))
        {
            TestHistory.Add(t);
        }
    }
}
