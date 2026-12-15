using System.Windows;
using System.Windows.Controls;
using System.Windows.Documents;
using System.Windows.Input;
using System.Windows.Media;
using MrTypist.ViewModels;

namespace MrTypist.Views;

public partial class TestView : UserControl
{
    private Run[] _charRuns = Array.Empty<Run>();
    private int _prevTypedLen;

    public TestView()
    {
        InitializeComponent();
        DataContextChanged += OnDataContextChanged;
        Loaded += (_, _) => BuildPromptRuns();
        IsVisibleChanged += (_, e) =>
        {
            if (e.NewValue is true)
            {
                Dispatcher.BeginInvoke(() => TypingArea.Focus());
            }
        };
    }

    private TestViewModel? Vm => DataContext as TestViewModel;

    private void OnDataContextChanged(object sender, DependencyPropertyChangedEventArgs e)
    {
        if (e.OldValue is TestViewModel oldVm)
        {
            oldVm.PromptReset -= BuildPromptRuns;
            oldVm.CaretMoved -= UpdateCaretIncremental;
        }
        if (e.NewValue is TestViewModel newVm)
        {
            newVm.PromptReset += BuildPromptRuns;
            newVm.CaretMoved += UpdateCaretIncremental;
        }
        BuildPromptRuns();
    }

    private void BuildPromptRuns()
    {
        if (Vm == null) return;

        string target = Vm.TargetText;
        Brush muted = (Brush)FindResource("TextMutedBrush");

        PromptTextBlock.Inlines.Clear();
        _charRuns = new Run[target.Length];
        _prevTypedLen = 0;

        for (int i = 0; i < target.Length; i++)
        {
            var run = new Run(target[i].ToString()) { Foreground = muted };
            _charRuns[i] = run;
            PromptTextBlock.Inlines.Add(run);
        }

        UpdateRange(0, Math.Min(target.Length - 1, 0));
        if (IsVisible) TypingArea.Focus();
    }

    private void UpdateCaretIncremental()
    {
        if (Vm == null || _charRuns.Length == 0) return;

        int currLen = Vm.TypedText.Length;
        int from = Math.Max(0, Math.Min(_prevTypedLen, currLen) - 1);
        int to = Math.Min(_charRuns.Length - 1, Math.Max(_prevTypedLen, currLen));

        UpdateRange(from, to);
        _prevTypedLen = currLen;
    }

    private void UpdateRange(int from, int to)
    {
        if (Vm == null || _charRuns.Length == 0 || from > to) return;

        string target = Vm.TargetText;
        string typed = Vm.TypedText;

        Brush primary = (Brush)FindResource("TextPrimaryBrush");
        Brush muted = (Brush)FindResource("TextMutedBrush");
        Brush error = (Brush)FindResource("ErrorBrush");
        Brush accent = (Brush)FindResource("AccentBrush");
        Brush accentSoft = (Brush)FindResource("AccentSoftBrush");

        for (int i = from; i <= to; i++)
        {
            Run run = _charRuns[i];
            if (i < typed.Length)
            {
                run.Background = Brushes.Transparent;
                if (typed[i] == target[i])
                {
                    run.Foreground = primary;
                    run.TextDecorations = null;
                }
                else
                {
                    run.Foreground = error;
                    run.TextDecorations = TextDecorations.Underline;
                }
            }
            else if (i == typed.Length && !Vm.IsFinished)
            {
                run.Foreground = accent;
                run.Background = accentSoft;
                run.TextDecorations = TextDecorations.Underline;
            }
            else
            {
                run.Foreground = muted;
                run.Background = Brushes.Transparent;
                run.TextDecorations = null;
            }
        }
    }

    private void TypingArea_MouseDown(object sender, MouseButtonEventArgs e) =>
        TypingArea.Focus();

    private void RestartButton_Click(object sender, RoutedEventArgs e)
    {
        Vm?.StartNewTest();
        TypingArea.Focus();
    }

    private void TypingArea_PreviewTextInput(object sender, TextCompositionEventArgs e)
    {
        if (Vm == null || string.IsNullOrEmpty(e.Text)) return;
        foreach (char c in e.Text)
        {
            if (!char.IsControl(c))
            {
                Vm.HandleChar(c);
            }
        }
        e.Handled = true;
    }

    private void TypingArea_PreviewKeyDown(object sender, KeyEventArgs e)
    {
        if (Vm == null) return;

        if (e.Key == Key.Back)
        {
            Vm.HandleBackspace();
            e.Handled = true;
        }
        else if (e.Key == Key.Space)
        {
            Vm.HandleChar(' ');
            e.Handled = true;
        }
        else if (e.Key == Key.Escape)
        {
            Vm.StartNewTest();
            e.Handled = true;
        }
    }
}
