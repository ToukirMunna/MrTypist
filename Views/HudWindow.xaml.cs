using System.Windows;
using System.Windows.Input;
using MrTypist.Services;
using MrTypist.ViewModels;

namespace MrTypist.Views;

public partial class HudWindow : Window
{
    private readonly HudViewModel _vm;
    private readonly AppSettings _settings;
    private readonly Action _openMainWindow;
    private readonly Action _resetSession;

    public HudWindow(
        HudViewModel vm,
        AppSettings settings,
        Action openMainWindow,
        Action resetSession)
    {
        InitializeComponent();
        _vm = vm;
        _settings = settings;
        _openMainWindow = openMainWindow;
        _resetSession = resetSession;
        DataContext = _vm;

        RestorePosition();
    }

    private void RestorePosition()
    {
        if (_settings.HudLeft.HasValue && _settings.HudTop.HasValue)
        {
            double minLeft = SystemParameters.VirtualScreenLeft;
            double minTop = SystemParameters.VirtualScreenTop;
            double maxLeft = minLeft + SystemParameters.VirtualScreenWidth - 120;
            double maxTop = minTop + SystemParameters.VirtualScreenHeight - 60;

            Left = Math.Clamp(_settings.HudLeft.Value, minLeft, Math.Max(minLeft, maxLeft));
            Top = Math.Clamp(_settings.HudTop.Value, minTop, Math.Max(minTop, maxTop));
        }
        else
        {
            Rect workArea = SystemParameters.WorkArea;
            Left = workArea.Right - 240;
            Top = workArea.Bottom - 95;
        }
    }

    private void Window_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
    {
        if (e.ButtonState == MouseButtonState.Pressed)
        {
            DragMove();
            _settings.HudLeft = Left;
            _settings.HudTop = Top;
            _settings.Save();
        }
    }

    private void ToggleStatsButton_Click(object sender, RoutedEventArgs e) =>
        _vm.ShowStats = !_vm.ShowStats;

    private void OpenMain_Click(object sender, RoutedEventArgs e) => _openMainWindow();

    private void HideHud_Click(object sender, RoutedEventArgs e) => _vm.HudEnabled = false;

    private void ResetSession_Click(object sender, RoutedEventArgs e) => _resetSession();
}
