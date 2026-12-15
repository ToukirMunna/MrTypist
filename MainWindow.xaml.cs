using System.Windows;
using MrTypist.ViewModels;

namespace MrTypist;

public partial class MainWindow : Window
{
    public MainWindow(MainViewModel vm)
    {
        InitializeComponent();
        DataContext = vm;
    }
}
