using System.Diagnostics;
using System.Text;

namespace MrTypist.Domain;

/// <summary>
/// Pure C# state machine for timed and word-count typing speed tests.
/// </summary>
public sealed class TypingTestEngine
{
    private readonly Func<double> _clockSeconds;
    private readonly StringBuilder _typed = new();
    private readonly Dictionary<char, (int Attempts, int Errors)> _keyStats = new();
    private readonly List<double> _perSecondRawWpm = new();

    private double _startTime;
    private int _lastRecordedSecond;
    private int _charsAtLastSecond;
    private int _totalKeystrokes;
    private int _totalErrors;

    public string TargetText { get; private set; } = string.Empty;
    public string TypedText => _typed.ToString();
    public TestMode Mode { get; private set; }
    public TestContentType ContentType { get; private set; }
    public bool IsStarted { get; private set; }
    public bool IsFinished { get; private set; }

    public TypingTestEngine(Func<double>? clockSeconds = null)
    {
        _clockSeconds = clockSeconds ?? (() => (double)Stopwatch.GetTimestamp() / Stopwatch.Frequency);
    }

    public int? TimeLimitSeconds => Mode switch
    {
        TestMode.Time15 => 15,
        TestMode.Time30 => 30,
        TestMode.Time60 => 60,
        TestMode.Time120 => 120,
        _ => null
    };

    public void Start(TestMode mode, TestContentType contentType, string? customText = null)
    {
        Mode = mode;
        ContentType = contentType;

        int targetWords = mode switch
        {
            TestMode.Words10 => 10,
            TestMode.Words25 => 25,
            TestMode.Words50 => 50,
            TestMode.Words100 => 100,
            TestMode.Time15 => 60,
            TestMode.Time30 => 110,
            TestMode.Time60 => 180,
            TestMode.Time120 => 300,
            _ => 50
        };

        TargetText = string.IsNullOrWhiteSpace(customText)
            ? WordBank.Generate(contentType, targetWords)
            : customText.Trim();

        _typed.Clear();
        _keyStats.Clear();
        _perSecondRawWpm.Clear();
        _startTime = 0;
        _lastRecordedSecond = 0;
        _charsAtLastSecond = 0;
        _totalKeystrokes = 0;
        _totalErrors = 0;
        IsStarted = false;
        IsFinished = false;
    }

    public void TypeChar(char ch)
    {
        if (IsFinished || _typed.Length >= TargetText.Length) return;

        double now = _clockSeconds();
        if (!IsStarted)
        {
            IsStarted = true;
            _startTime = now;
        }

        CapturePerSecondBuckets(now);

        char expected = TargetText[_typed.Length];
        bool correct = ch == expected;

        _typed.Append(ch);
        _totalKeystrokes++;
        if (!correct) _totalErrors++;

        _keyStats.TryGetValue(expected, out var existing);
        _keyStats[expected] = (existing.Attempts + 1, existing.Errors + (correct ? 0 : 1));

        if (_typed.Length >= TargetText.Length)
        {
            Finish(now);
        }
    }

    public void Backspace()
    {
        if (IsFinished || !IsStarted || _typed.Length == 0) return;
        _typed.Remove(_typed.Length - 1, 1);
    }

    public void Tick()
    {
        if (!IsStarted || IsFinished) return;

        double now = _clockSeconds();
        CapturePerSecondBuckets(now);

        if (TimeLimitSeconds is int limit && (now - _startTime) >= limit)
        {
            Finish(_startTime + limit);
        }
    }

    public double ElapsedSeconds => IsStarted ? Math.Max(0, _clockSeconds() - _startTime) : 0;

    public double RemainingSeconds => TimeLimitSeconds is int limit
        ? Math.Max(0, limit - ElapsedSeconds)
        : 0;

    public (double NetWpm, double RawWpm, double Accuracy) GetLiveMetrics()
    {
        if (!IsStarted) return (0, 0, 100);

        double elapsed = Math.Max(0.5, ElapsedSeconds);
        int correctChars = CountCorrectChars();
        double rawWpm = (_totalKeystrokes / 5.0) / (elapsed / 60.0);
        double netWpm = (correctChars / 5.0) / (elapsed / 60.0);
        double accuracy = _totalKeystrokes > 0
            ? Math.Clamp(((_totalKeystrokes - _totalErrors) * 100.0) / _totalKeystrokes, 0, 100)
            : 100;

        return (netWpm, rawWpm, accuracy);
    }

    public TestResult? LastResult { get; private set; }

    private void Finish(double endTime)
    {
        IsFinished = true;
        double duration = Math.Max(0.5, endTime - _startTime);
        CaptureFinalBucket(duration);

        int correctChars = CountCorrectChars();
        double rawWpm = (_totalKeystrokes / 5.0) / (duration / 60.0);
        double netWpm = (correctChars / 5.0) / (duration / 60.0);
        double accuracy = _totalKeystrokes > 0
            ? Math.Clamp(((_totalKeystrokes - _totalErrors) * 100.0) / _totalKeystrokes, 0, 100)
            : 100;

        double consistency = CalculateConsistency(_perSecondRawWpm);
        var weakKeys = _keyStats
            .Where(kv => kv.Value.Errors > 0)
            .Select(kv => new WeakKeyStat(
                kv.Key,
                kv.Value.Attempts,
                kv.Value.Errors,
                (kv.Value.Errors * 100.0) / kv.Value.Attempts))
            .OrderByDescending(w => w.ErrorRatePercent)
            .ThenByDescending(w => w.Errors)
            .Take(8)
            .ToList();

        LastResult = new TestResult(
            DateTime.UtcNow,
            Mode,
            ContentType,
            netWpm,
            rawWpm,
            accuracy,
            consistency,
            _typed.Length,
            _totalErrors,
            duration,
            _perSecondRawWpm.ToList(),
            weakKeys);
    }

    private int CountCorrectChars()
    {
        int count = 0;
        int len = Math.Min(_typed.Length, TargetText.Length);
        for (int i = 0; i < len; i++)
        {
            if (_typed[i] == TargetText[i]) count++;
        }
        return count;
    }

    private void CapturePerSecondBuckets(double now)
    {
        int currentSec = (int)Math.Floor(now - _startTime);
        while (_lastRecordedSecond < currentSec)
        {
            int charsInSec = _totalKeystrokes - _charsAtLastSecond;
            _perSecondRawWpm.Add((charsInSec / 5.0) * 60.0);
            _charsAtLastSecond = _totalKeystrokes;
            _lastRecordedSecond++;
        }
    }

    private void CaptureFinalBucket(double duration)
    {
        int remainingChars = _totalKeystrokes - _charsAtLastSecond;
        if (remainingChars > 0 || _perSecondRawWpm.Count == 0)
        {
            double frac = Math.Max(0.25, duration - _lastRecordedSecond);
            _perSecondRawWpm.Add((remainingChars / 5.0) / (frac / 60.0));
        }
    }

    private static double CalculateConsistency(IReadOnlyList<double> series)
    {
        if (series.Count < 2) return 100;
        double mean = series.Average();
        if (mean <= 0.1) return 100;
        double variance = series.Average(v => Math.Pow(v - mean, 2));
        double cv = (Math.Sqrt(variance) / mean) * 100.0;
        return Math.Clamp(100.0 - cv, 0, 100);
    }
}
