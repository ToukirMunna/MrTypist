using System.Collections.ObjectModel;
using MrTypist.Domain;
using MrTypist.Services;

namespace MrTypist.ViewModels;

public sealed class TestViewModel : ObservableObject
{
    private readonly TypingTestEngine _engine = new();
    private readonly StorageService _storage;

    private TestMode _selectedMode = TestMode.Time30;
    private TestContentType _selectedContent = TestContentType.Words;
    private string _targetText = string.Empty;
    private string _typedText = string.Empty;
    private string _liveNetWpm = "0";
    private string _liveRawWpm = "0";
    private string _liveAccuracy = "100%";
    private string _timerDisplay = "30s";
    private bool _isFinished;
    private TestResult? _lastResult;
    private string _weakKeysSummary = string.Empty;

    public TestViewModel(StorageService storage)
    {
        _storage = storage;
        RestartCommand = new RelayCommand(StartNewTest);
        SetModeCommand = new RelayCommand<string>(m =>
        {
            if (Enum.TryParse<TestMode>(m, out var parsed))
            {
                SelectedMode = parsed;
                StartNewTest();
            }
        });
        SetContentCommand = new RelayCommand<string>(c =>
        {
            if (Enum.TryParse<TestContentType>(c, out var parsed))
            {
                SelectedContent = parsed;
                StartNewTest();
            }
        });

        LoadRecentTests();
        StartNewTest();
    }

    public ObservableCollection<TestResult> RecentTests { get; } = new();

    public TestMode SelectedMode { get => _selectedMode; set => SetProperty(ref _selectedMode, value); }
    public TestContentType SelectedContent { get => _selectedContent; set => SetProperty(ref _selectedContent, value); }
    public string TargetText { get => _targetText; private set => SetProperty(ref _targetText, value); }
    public string TypedText { get => _typedText; private set => SetProperty(ref _typedText, value); }
    public string LiveNetWpm { get => _liveNetWpm; private set => SetProperty(ref _liveNetWpm, value); }
    public string LiveRawWpm { get => _liveRawWpm; private set => SetProperty(ref _liveRawWpm, value); }
    public string LiveAccuracy { get => _liveAccuracy; private set => SetProperty(ref _liveAccuracy, value); }
    public string TimerDisplay { get => _timerDisplay; private set => SetProperty(ref _timerDisplay, value); }
    public bool IsFinished { get => _isFinished; private set => SetProperty(ref _isFinished, value); }
    public bool IsActive => _engine.IsStarted && !_engine.IsFinished;
    public TestResult? LastResult { get => _lastResult; private set => SetProperty(ref _lastResult, value); }
    public string WeakKeysSummary { get => _weakKeysSummary; private set => SetProperty(ref _weakKeysSummary, value); }

    public RelayCommand RestartCommand { get; }
    public RelayCommand<string> SetModeCommand { get; }
    public RelayCommand<string> SetContentCommand { get; }

    public event Action? PromptReset;
    public event Action? CaretMoved;

    public void StartNewTest()
    {
        _engine.Start(_selectedMode, _selectedContent);
        IsFinished = false;
        LastResult = null;
        WeakKeysSummary = string.Empty;
        SyncMetrics();
        TargetText = _engine.TargetText;
        TypedText = _engine.TypedText;
        PromptReset?.Invoke();
    }

    public void HandleChar(char ch)
    {
        if (_engine.IsFinished) return;
        _engine.TypeChar(ch);
        CheckCompletionAndSync(caretChanged: true);
    }

    public void HandleBackspace()
    {
        if (_engine.IsFinished) return;
        _engine.Backspace();
        TypedText = _engine.TypedText;
        SyncMetrics();
        CaretMoved?.Invoke();
    }

    public void Tick()
    {
        if (!_engine.IsStarted || _engine.IsFinished) return;
        _engine.Tick();
        CheckCompletionAndSync(caretChanged: false);
    }

    private void CheckCompletionAndSync(bool caretChanged)
    {
        if (_engine.IsFinished && !IsFinished && _engine.LastResult != null)
        {
            IsFinished = true;
            LastResult = _engine.LastResult;
            WeakKeysSummary = LastResult.WeakKeys.Count == 0
                ? "Zero missed keys!"
                : string.Join("   ", LastResult.WeakKeys.Select(w => $"'{(w.Key == ' ' ? "Space" : w.Key)}' {w.ErrorRatePercent:F0}% err"));
            _storage.SaveTestResult(LastResult);
            LoadRecentTests();
            caretChanged = true;
        }

        if (caretChanged)
        {
            TypedText = _engine.TypedText;
            CaretMoved?.Invoke();
        }
        SyncMetrics();
    }

    private void SyncMetrics()
    {
        var (net, raw, acc) = _engine.GetLiveMetrics();
        LiveNetWpm = ((int)Math.Round(net)).ToString();
        LiveRawWpm = ((int)Math.Round(raw)).ToString();
        LiveAccuracy = $"{acc:F0}%";

        TimerDisplay = _engine.TimeLimitSeconds.HasValue
            ? $"{Math.Ceiling(_engine.IsStarted ? _engine.RemainingSeconds : _engine.TimeLimitSeconds.Value):F0}s"
            : $"{_engine.TypedText.Length}/{_engine.TargetText.Length}";
    }

    private void LoadRecentTests()
    {
        RecentTests.Clear();
        foreach (var item in _storage.GetRecentTests(10))
        {
            RecentTests.Add(item);
        }
    }
}
