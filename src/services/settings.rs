use crate::domain::{AppThemeMode, CaretStyle, TrayMetricMode};
use crate::services::win32::app_data_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct AppSettings {
    pub theme_mode: AppThemeMode,
    pub hud_enabled: bool,
    pub hud_show_stats: bool,
    pub hud_topmost: bool,
    pub hud_opacity: f64,
    pub hud_left: Option<f64>,
    pub hud_top: Option<f64>,
    pub hud_auto_hide_enabled: bool,
    pub hud_auto_hide_seconds: i32,
    pub hud_lock_position: bool,
    pub hud_click_through: bool,
    pub tray_metric_mode: TrayMetricMode,
    pub minimize_to_tray: bool,
    pub daily_key_goal: i32,
    pub excluded_apps: Vec<String>,
    pub global_pause_hotkey_enabled: bool,
    pub break_reminder_enabled: bool,
    pub break_reminder_minutes: i32,
    pub idle_timeout_seconds: i32,
    pub test_caret_style: CaretStyle,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_mode: AppThemeMode::Dark,
            hud_enabled: true,
            hud_show_stats: true,
            hud_topmost: true,
            hud_opacity: 0.92,
            hud_left: None,
            hud_top: None,
            hud_auto_hide_enabled: false,
            hud_auto_hide_seconds: 5,
            hud_lock_position: false,
            hud_click_through: false,
            tray_metric_mode: TrayMetricMode::LiveWpm,
            minimize_to_tray: true,
            daily_key_goal: 5000,
            excluded_apps: Vec::new(),
            global_pause_hotkey_enabled: true,
            break_reminder_enabled: false,
            break_reminder_minutes: 45,
            idle_timeout_seconds: 3,
            test_caret_style: CaretStyle::Underline,
        }
    }
}

pub fn normalize_app_name(name: &str) -> String {
    let trimmed = name.trim().to_ascii_lowercase();
    trimmed
        .strip_suffix(".exe")
        .unwrap_or(&trimmed)
        .trim()
        .to_string()
}

impl AppSettings {
    fn settings_path() -> PathBuf {
        app_data_dir().join("settings.json")
    }

    pub fn load() -> Self {
        let path = Self::settings_path();
        fs::read_to_string(&path)
            .ok()
            .and_then(|json| serde_json::from_str::<AppSettings>(&json).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::settings_path();
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&path, json);
        }
    }

    pub fn excluded_apps_normalized(&self) -> Vec<String> {
        self.excluded_apps
            .iter()
            .map(|s| normalize_app_name(s))
            .filter(|s| !s.is_empty())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_app_name_strips_exe_and_case() {
        assert_eq!(normalize_app_name("  KeePass.EXE "), "keepass");
        assert_eq!(normalize_app_name("Bitwarden"), "bitwarden");
        assert_eq!(normalize_app_name(""), "");
    }
}
