namespace MrTypist.Domain;

public enum KeyCategory
{
    Letter,
    Digit,
    Punctuation,
    Whitespace,
    Backspace
}

public enum TestMode
{
    Time15,
    Time30,
    Time60,
    Time120,
    Words10,
    Words25,
    Words50,
    Words100
}

public enum TestContentType
{
    Words,
    Quotes,
    Code
}

public enum AppThemeMode
{
    System,
    Light,
    Dark
}

public readonly record struct TypingStats(
    double LiveWpm,
    double PeakWpm,
    double AvgWpm,
    int LiveCpm,
    int TotalKeys,
    int BackspaceCount,
    double BackspaceRatio,
    double AvgInterKeyMs,
    TimeSpan ActiveTime,
    bool IsTyping,
    int LettersCount,
    int DigitsCount,
    int PunctuationCount,
    int WhitespaceCount,
    double AvgBurstKeys,
    int LongestBurstKeys,
    int PauseCount
);

public sealed record WeakKeyStat(char Key, int Attempts, int Errors, double ErrorRatePercent);

public sealed record TestResult(
    DateTime TimestampUtc,
    TestMode Mode,
    TestContentType ContentType,
    double NetWpm,
    double RawWpm,
    double AccuracyPercent,
    double ConsistencyPercent,
    int TotalChars,
    int ErrorCount,
    double DurationSeconds,
    IReadOnlyList<double> PerSecondWpm,
    IReadOnlyList<WeakKeyStat> WeakKeys
);

public sealed record DailyStat(
    string Date,
    int TotalKeys,
    int BackspaceKeys,
    double ActiveSeconds,
    double PeakWpm,
    double AvgWpm,
    int LettersKeys = 0,
    int DigitsKeys = 0,
    int PunctKeys = 0,
    int WhitespaceKeys = 0,
    double AvgCadenceMs = 0
);

public sealed record HourlyStat(
    int Hour,
    int TotalKeys,
    double ActiveSeconds,
    double PeakWpm
);

public sealed record AppUsageStat(
    string AppName,
    int TotalKeys,
    double ActiveSeconds,
    double PeakWpm,
    double AvgWpm
);

public sealed record StreakSummary(
    int CurrentStreakDays,
    int BestStreakDays,
    double ThisWeekAvgWpm,
    double LastWeekAvgWpm,
    double WeekDeltaPercent
);
