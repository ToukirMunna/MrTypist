using System.ComponentModel;
using System.Windows;
using MrTypist.ViewModels;

namespace MrTypist;

public partial class MainWindow : Window
{
    private readonly Func<bool> _shouldHideOnClose;

    public MainWindow(MainViewModel vm, Func<bool> shouldHideOnClose)
    {
        InitializeComponent();
        DataContext = vm;
        _shouldHideOnClose = shouldHideOnClose;
    }

    protected override void OnClosing(CancelEventArgs e)
    {
        if (_shouldHideOnClose())
        {
            e.Cancel = true;
            Hide();
            return;
        }
        base.OnClosing(e);
    }
}
