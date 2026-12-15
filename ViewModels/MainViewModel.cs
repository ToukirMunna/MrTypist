namespace MrTypist.ViewModels;

public enum NavSection
{
    Dashboard,
    Test,
    Analytics,
    Hud,
    Settings
}

public sealed class MainViewModel : ObservableObject
{
    private NavSection _currentSection = NavSection.Dashboard;

    public MainViewModel(
        DashboardViewModel dashboard,
        TestViewModel test,
        AnalyticsViewModel analytics,
        HudViewModel hud,
        SettingsViewModel settings)
    {
        Dashboard = dashboard;
        Test = test;
        Analytics = analytics;
        Hud = hud;
        Settings = settings;

        NavigateCommand = new RelayCommand<string>(section =>
        {
            if (Enum.TryParse<NavSection>(section, out var parsed))
            {
                CurrentSection = parsed;
                if (parsed == NavSection.Analytics)
                {
                    Analytics.Load();
                }
                else if (parsed == NavSection.Dashboard)
                {
                    Dashboard.RefreshTodaySummary();
                }
            }
        });
    }

    public DashboardViewModel Dashboard { get; }
    public TestViewModel Test { get; }
    public AnalyticsViewModel Analytics { get; }
    public HudViewModel Hud { get; }
    public SettingsViewModel Settings { get; }

    public NavSection CurrentSection
    {
        get => _currentSection;
        private set
        {
            if (SetProperty(ref _currentSection, value))
            {
                OnPropertyChanged(nameof(IsDashboard));
                OnPropertyChanged(nameof(IsTest));
                OnPropertyChanged(nameof(IsAnalytics));
                OnPropertyChanged(nameof(IsHud));
                OnPropertyChanged(nameof(IsSettings));
            }
        }
    }

    public bool IsDashboard => CurrentSection == NavSection.Dashboard;
    public bool IsTest => CurrentSection == NavSection.Test;
    public bool IsAnalytics => CurrentSection == NavSection.Analytics;
    public bool IsHud => CurrentSection == NavSection.Hud;
    public bool IsSettings => CurrentSection == NavSection.Settings;

    public RelayCommand<string> NavigateCommand { get; }
}
