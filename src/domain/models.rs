use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCategory {
    Letter,
    Digit,
    Punctuation,
    Whitespace,
    Backspace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TestMode {
    Time15,
    #[default]
    Time30,
    Time60,
    Time120,
    Words10,
    Words25,
    Words50,
    Words100,
}

impl TestMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Time15 => "Time15",
            Self::Time30 => "Time30",
            Self::Time60 => "Time60",
            Self::Time120 => "Time120",
            Self::Words10 => "Words10",
            Self::Words25 => "Words25",
            Self::Words50 => "Words50",
            Self::Words100 => "Words100",
        }
    }

    pub fn time_limit_seconds(self) -> Option<u32> {
        match self {
            Self::Time15 => Some(15),
            Self::Time30 => Some(30),
            Self::Time60 => Some(60),
            Self::Time120 => Some(120),
            _ => None,
        }
    }

    pub fn target_word_count(self) -> usize {
        match self {
            Self::Words10 => 10,
            Self::Words25 => 25,
            Self::Words50 => 50,
            Self::Words100 => 100,
            Self::Time15 => 60,
            Self::Time30 => 110,
            Self::Time60 => 180,
            Self::Time120 => 300,
        }
    }
}

impl fmt::Display for TestMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TestMode {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Time15" => Ok(Self::Time15),
            "Time30" => Ok(Self::Time30),
            "Time60" => Ok(Self::Time60),
            "Time120" => Ok(Self::Time120),
            "Words10" => Ok(Self::Words10),
            "Words25" => Ok(Self::Words25),
            "Words50" => Ok(Self::Words50),
            "Words100" => Ok(Self::Words100),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TestContentType {
    #[default]
    Words,
    Quotes,
    Code,
    WeakKeys,
    Custom,
}

impl TestContentType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Words => "Words",
            Self::Quotes => "Quotes",
            Self::Code => "Code",
            Self::WeakKeys => "WeakKeys",
            Self::Custom => "Custom",
        }
    }
}

impl fmt::Display for TestContentType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TestContentType {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Words" => Ok(Self::Words),
            "Quotes" => Ok(Self::Quotes),
            "Code" => Ok(Self::Code),
            "WeakKeys" => Ok(Self::WeakKeys),
            "Custom" => Ok(Self::Custom),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CaretStyle {
    #[default]
    Underline = 0,
    Block = 1,
    Bar = 2,
}

impl Serialize for CaretStyle {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(*self as i32)
    }
}

impl<'de> Deserialize<'de> for CaretStyle {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl serde::de::Visitor<'_> for Visitor {
            type Value = CaretStyle;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("caret style int (0/1/2) or string")
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(match v {
                    1 => CaretStyle::Block,
                    2 => CaretStyle::Bar,
                    _ => CaretStyle::Underline,
                })
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                self.visit_i64(v as i64)
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(match v {
                    "Block" | "block" => CaretStyle::Block,
                    "Bar" | "bar" => CaretStyle::Bar,
                    _ => CaretStyle::Underline,
                })
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrayMetricMode {
    #[default]
    LiveWpm = 0,
    TodayKeys = 1,
    DailyGoalPercent = 2,
}

impl Serialize for TrayMetricMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(*self as i32)
    }
}

impl<'de> Deserialize<'de> for TrayMetricMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl serde::de::Visitor<'_> for Visitor {
            type Value = TrayMetricMode;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("tray metric mode int (0/1/2) or string")
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(match v {
                    1 => TrayMetricMode::TodayKeys,
                    2 => TrayMetricMode::DailyGoalPercent,
                    _ => TrayMetricMode::LiveWpm,
                })
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                self.visit_i64(v as i64)
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(match v {
                    "TodayKeys" | "today_keys" => TrayMetricMode::TodayKeys,
                    "DailyGoalPercent" | "daily_goal_percent" => TrayMetricMode::DailyGoalPercent,
                    _ => TrayMetricMode::LiveWpm,
                })
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppThemeMode {
    System = 0,
    Light = 1,
    #[default]
    Dark = 2,
}

impl Serialize for AppThemeMode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i32(*self as i32)
    }
}

impl<'de> Deserialize<'de> for AppThemeMode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl serde::de::Visitor<'_> for Visitor {
            type Value = AppThemeMode;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("theme mode int (0/1/2) or string (System/Light/Dark)")
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(match v {
                    0 => AppThemeMode::System,
                    1 => AppThemeMode::Light,
                    _ => AppThemeMode::Dark,
                })
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                self.visit_i64(v as i64)
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(match v {
                    "System" | "system" => AppThemeMode::System,
                    "Light" | "light" => AppThemeMode::Light,
                    _ => AppThemeMode::Dark,
                })
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct TypingStats {
    pub live_wpm: f64,
    pub peak_wpm: f64,
    pub avg_wpm: f64,
    pub live_cpm: i32,
    pub total_keys: i32,
    pub backspace_count: i32,
    pub backspace_ratio: f64,
    pub avg_inter_key_ms: f64,
    pub active_seconds: f64,
    pub is_typing: bool,
    pub letters_count: i32,
    pub digits_count: i32,
    pub punctuation_count: i32,
    pub whitespace_count: i32,
    pub avg_burst_keys: f64,
    pub longest_burst_keys: i32,
    pub pause_count: i32,
    pub shortcut_count: i32,
}

#[derive(Debug, Clone)]
pub struct WeakKeyStat {
    pub key: char,
    pub attempts: i32,
    pub errors: i32,
    pub error_rate_percent: f64,
}

#[derive(Debug, Clone)]
pub struct TestResult {
    pub timestamp_utc: DateTime<Utc>,
    pub mode: TestMode,
    pub content_type: TestContentType,
    pub net_wpm: f64,
    pub raw_wpm: f64,
    pub accuracy_percent: f64,
    pub consistency_percent: f64,
    pub total_chars: i32,
    pub error_count: i32,
    pub duration_seconds: f64,
    pub per_second_wpm: Vec<f64>,
    pub weak_keys: Vec<WeakKeyStat>,
}

#[derive(Debug, Clone, Default)]
pub struct DailyStat {
    pub date: String,
    pub total_keys: i32,
    pub backspace_keys: i32,
    pub active_seconds: f64,
    pub peak_wpm: f64,
    pub avg_wpm: f64,
    pub letters_keys: i32,
    pub digits_keys: i32,
    pub punct_keys: i32,
    pub whitespace_keys: i32,
    pub avg_cadence_ms: f64,
    pub shortcut_keys: i32,
}

#[derive(Debug, Clone, Default)]
pub struct HourlyStat {
    pub hour: i32,
    pub total_keys: i32,
    pub active_seconds: f64,
    pub peak_wpm: f64,
}

#[derive(Debug, Clone, Default)]
pub struct AppUsageStat {
    pub app_name: String,
    pub total_keys: i32,
    pub active_seconds: f64,
    pub peak_wpm: f64,
    pub avg_wpm: f64,
}

#[derive(Debug, Clone, Default)]
pub struct PersonalRecords {
    pub best_test_wpm: f64,
    pub best_test_label: String,
    pub best_day_keys: i32,
    pub best_day_date: String,
    pub overall_peak_wpm: f64,
    pub longest_streak_days: i32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct StreakSummary {
    pub current_streak_days: i32,
    pub best_streak_days: i32,
    pub this_week_avg_wpm: f64,
    pub last_week_avg_wpm: f64,
    pub week_delta_percent: f64,
}
