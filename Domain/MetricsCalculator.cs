namespace MrTypist.Domain;

/// <summary>
/// Pure C# behavioral analytics calculations for streaks and week-over-week trends.
/// </summary>
public static class MetricsCalculator
{
    public static StreakSummary CalculateStreaks(IReadOnlyList<DailyStat> dailyStats, DateTime todayLocal)
    {
        var activeDates = new HashSet<DateOnly>();
        foreach (var d in dailyStats)
        {
            if (d.TotalKeys > 0 && DateOnly.TryParse(d.Date, out var parsed))
            {
                activeDates.Add(parsed);
            }
        }

        DateOnly today = DateOnly.FromDateTime(todayLocal);
        int currentStreak = 0;
        DateOnly cursor = activeDates.Contains(today) ? today : today.AddDays(-1);
        while (activeDates.Contains(cursor))
        {
            currentStreak++;
            cursor = cursor.AddDays(-1);
        }

        int bestStreak = 0;
        int run = 0;
        DateOnly? prev = null;
        foreach (var dt in activeDates.OrderBy(d => d))
        {
            run = (prev.HasValue && dt == prev.Value.AddDays(1)) ? run + 1 : 1;
            if (run > bestStreak) bestStreak = run;
            prev = dt;
        }

        DateOnly weekStart = today.AddDays(-6);
        DateOnly prevWeekStart = today.AddDays(-13);
        DateOnly prevWeekEnd = today.AddDays(-7);

        var thisWeek = dailyStats.Where(d => DateOnly.TryParse(d.Date, out var dt) && dt >= weekStart && dt <= today && d.AvgWpm > 0).ToList();
        var lastWeek = dailyStats.Where(d => DateOnly.TryParse(d.Date, out var dt) && dt >= prevWeekStart && dt <= prevWeekEnd && d.AvgWpm > 0).ToList();

        double thisAvg = thisWeek.Count > 0 ? thisWeek.Average(d => d.AvgWpm) : 0;
        double lastAvg = lastWeek.Count > 0 ? lastWeek.Average(d => d.AvgWpm) : 0;
        double deltaPct = lastAvg > 0.5 ? ((thisAvg - lastAvg) / lastAvg) * 100.0 : 0;

        return new StreakSummary(currentStreak, bestStreak, thisAvg, lastAvg, deltaPct);
    }
}
