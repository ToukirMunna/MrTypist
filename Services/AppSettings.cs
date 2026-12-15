using System.IO;
using System.Text.Json;
using MrTypist.Domain;

namespace MrTypist.Services;

public sealed class AppSettings
{
    public AppThemeMode ThemeMode { get; set; } = AppThemeMode.Dark;
    public bool HudEnabled { get; set; } = true;
    public bool HudShowStats { get; set; } = true;
    public bool HudTopmost { get; set; } = true;
    public double HudOpacity { get; set; } = 0.92;
    public double? HudLeft { get; set; }
    public double? HudTop { get; set; }
    public bool MinimizeToTray { get; set; } = true;

    private static string SettingsPath => Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "MrTypist",
        "settings.json");

    public static AppSettings Load()
    {
        try
        {
            if (File.Exists(SettingsPath))
            {
                string json = File.ReadAllText(SettingsPath);
                return JsonSerializer.Deserialize<AppSettings>(json) ?? new AppSettings();
            }
        }
        catch
        {
            // Fall back to defaults if settings file is unreadable.
        }
        return new AppSettings();
    }

    public void Save()
    {
        try
        {
            string? dir = Path.GetDirectoryName(SettingsPath);
            if (!string.IsNullOrEmpty(dir))
            {
                Directory.CreateDirectory(dir);
            }
            string json = JsonSerializer.Serialize(this, new JsonSerializerOptions { WriteIndented = true });
            File.WriteAllText(SettingsPath, json);
        }
        catch
        {
            // Ignore persistence errors so app never crashes on exit.
        }
    }
}
