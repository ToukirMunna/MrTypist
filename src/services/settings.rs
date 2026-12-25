use crate::domain::AppThemeMode;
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
    pub minimize_to_tray: bool,
    pub daily_key_goal: i32,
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
            minimize_to_tray: true,
            daily_key_goal: 5000,
        }
    }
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
}
