using System.Diagnostics;

namespace MrTypist.Domain;

/// <summary>
/// Computes rolling live WPM/CPM, peak WPM, session average WPM, cadence,
/// burst/flow metrics, and coarse key-category counts from keystroke timestamps.
/// </summary>
public sealed class TypingTracker
{
    private const double WindowSeconds = 4.0;
    private const double IdleThresholdSeconds = 3.0;
    private const double StopDecayDelaySeconds = 1.5;
    private const int MinKeysForLive = 3;
    private const int MinKeysForPeak = 5;

    private readonly object _lock = new();
    private readonly Queue<double> _recentTimestamps = new();
    private readonly Func<double> _clockSeconds;

    private double _smoothedWpm;
    private double _peakWpm;
    private int _forwardKeys;
    private int _backspaceKeys;
    private int _letters;
    private int _digits;
    private int _punctuation;
    private int _whitespace;
    private double _activeSeconds;
    private double _interKeySumSeconds;
    private int _interKeySamples;
    private double? _lastKeyTimestamp;

    private int _currentBurstKeys;
    private int _completedBursts;
    private int _completedBurstKeySum;
    private int _longestBurstKeys;
    private int _pauseCount;

    public TypingTracker(Func<double>? clockSeconds = null)
    {
        _clockSeconds = clockSeconds ?? (() => (double)Stopwatch.GetTimestamp() / Stopwatch.Frequency);
    }

    public void RecordKeystroke(KeyCategory category = KeyCategory.Letter)
    {
        double now = _clockSeconds();
        lock (_lock)
        {
            if (category == KeyCategory.Backspace)
            {
                _backspaceKeys++;
            }
            else
            {
                _recentTimestamps.Enqueue(now);
                _forwardKeys++;
                switch (category)
                {
                    case KeyCategory.Letter: _letters++; break;
                    case KeyCategory.Digit: _digits++; break;
                    case KeyCategory.Punctuation: _punctuation++; break;
                    case KeyCategory.Whitespace: _whitespace++; break;
                }
            }

            if (_lastKeyTimestamp.HasValue)
            {
                double delta = now - _lastKeyTimestamp.Value;
                if (delta > 0 && delta <= IdleThresholdSeconds)
                {
                    _activeSeconds += delta;
                    _interKeySumSeconds += delta;
                    _interKeySamples++;
                }

                if (delta > StopDecayDelaySeconds)
                {
                    if (_currentBurstKeys > 0)
                    {
                        _completedBursts++;
                        _completedBurstKeySum += _currentBurstKeys;
                    }
                    _currentBurstKeys = 1;
                    if (delta <= 30.0) _pauseCount++;
                }
                else
                {
                    _currentBurstKeys++;
                }
            }
            else
            {
                _currentBurstKeys = 1;
            }

            if (_currentBurstKeys > _longestBurstKeys)
            {
                _longestBurstKeys = _currentBurstKeys;
            }

            _lastKeyTimestamp = now;
        }
    }

    public TypingStats GetStats()
    {
        double now = _clockSeconds();
        lock (_lock)
        {
            while (_recentTimestamps.Count > 0 && (now - _recentTimestamps.Peek()) > WindowSeconds)
            {
                _recentTimestamps.Dequeue();
            }

            double rawWpm = 0;
            int liveCpm = 0;
            double timeSinceLastKey = _lastKeyTimestamp.HasValue
                ? now - _lastKeyTimestamp.Value
                : double.MaxValue;
            bool isTyping = _recentTimestamps.Count > 0 && timeSinceLastKey <= StopDecayDelaySeconds;

            if (_recentTimestamps.Count >= MinKeysForLive && timeSinceLastKey <= StopDecayDelaySeconds)
            {
                double oldest = _recentTimestamps.Peek();
                double span = Math.Clamp(now - oldest + 0.35, 1.2, WindowSeconds);
                liveCpm = (int)Math.Round(_recentTimestamps.Count / (span / 60.0));
                rawWpm = (_recentTimestamps.Count / 5.0) / (span / 60.0);

                if (_recentTimestamps.Count >= MinKeysForPeak && rawWpm > _peakWpm)
                {
                    _peakWpm = rawWpm;
                }
            }

            double alpha = rawWpm == 0 ? 0.45 : 0.35;
            _smoothedWpm += (rawWpm - _smoothedWpm) * alpha;
            if (_smoothedWpm < 0.5 && rawWpm == 0)
            {
                _smoothedWpm = 0;
            }

            double avgWpm = _activeSeconds >= 1.0 && _forwardKeys >= 5
                ? (_forwardKeys / 5.0) / (_activeSeconds / 60.0)
                : 0;

            int totalKeys = _forwardKeys + _backspaceKeys;
            double backspaceRatio = totalKeys > 0 ? (_backspaceKeys * 100.0) / totalKeys : 0;
            double avgInterKeyMs = _interKeySamples > 0 ? (_interKeySumSeconds / _interKeySamples) * 1000.0 : 0;

            int totalBursts = _completedBursts + (_currentBurstKeys > 0 ? 1 : 0);
            double avgBurst = totalBursts > 0
                ? (_completedBurstKeySum + _currentBurstKeys) / (double)totalBursts
                : 0;

            return new TypingStats(
                LiveWpm: _smoothedWpm,
                PeakWpm: _peakWpm,
                AvgWpm: avgWpm,
                LiveCpm: liveCpm,
                TotalKeys: totalKeys,
                BackspaceCount: _backspaceKeys,
                BackspaceRatio: backspaceRatio,
                AvgInterKeyMs: avgInterKeyMs,
                ActiveTime: TimeSpan.FromSeconds(_activeSeconds),
                IsTyping: isTyping,
                LettersCount: _letters,
                DigitsCount: _digits,
                PunctuationCount: _punctuation,
                WhitespaceCount: _whitespace,
                AvgBurstKeys: avgBurst,
                LongestBurstKeys: _longestBurstKeys,
                PauseCount: _pauseCount
            );
        }
    }

    public void Reset()
    {
        lock (_lock)
        {
            _recentTimestamps.Clear();
            _smoothedWpm = 0;
            _peakWpm = 0;
            _forwardKeys = 0;
            _backspaceKeys = 0;
            _letters = 0;
            _digits = 0;
            _punctuation = 0;
            _whitespace = 0;
            _activeSeconds = 0;
            _interKeySumSeconds = 0;
            _interKeySamples = 0;
            _lastKeyTimestamp = null;
            _currentBurstKeys = 0;
            _completedBursts = 0;
            _completedBurstKeySum = 0;
            _longestBurstKeys = 0;
            _pauseCount = 0;
        }
    }
}
