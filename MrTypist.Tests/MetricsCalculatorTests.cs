using MrTypist.Domain;

namespace MrTypist.Tests;

public sealed class MetricsCalculatorTests
{
    [Fact]
    public void CalculateStreaks_ComputesCurrentBestAndWeekOverWeek()
    {
        var today = new DateTime(2026, 12, 15);
        var stats = new List<DailyStat>
        {
            new("2026-12-06", 500, 10, 60, 70, 50),
            new("2026-12-07", 500, 10, 60, 70, 50),
            new("2026-12-13", 400, 5, 45, 75, 60),
            new("2026-12-14", 600, 8, 70, 80, 60),
            new("2026-12-15", 700, 9, 80, 85, 60),
        };

        StreakSummary summary = MetricsCalculator.CalculateStreaks(stats, today);

        Assert.Equal(3, summary.CurrentStreakDays);
        Assert.Equal(3, summary.BestStreakDays);
        Assert.Equal(60.0, summary.ThisWeekAvgWpm, precision: 1);
        Assert.Equal(50.0, summary.LastWeekAvgWpm, precision: 1);
        Assert.Equal(20.0, summary.WeekDeltaPercent, precision: 1);
    }
}
