use crate::domain::{
    AppUsageStat, DailyStat, HourlyStat, TestContentType, TestMode, TestResult, WeakKeyStat,
};
use crate::services::sqlite_ffi::SQLITE_ROW;
use crate::services::storage::StorageService;
use chrono::{DateTime, Local, Utc};
use std::collections::HashMap;
use std::str::FromStr;

impl StorageService {
    pub fn get_today_total_keys(&self) -> i32 {
        let Some(conn) = self.open() else {
            return 0;
        };
        let today = Local::now().format("%Y-%m-%d").to_string();
        if let Some(stmt) = conn.prepare("SELECT total_keys FROM daily_stats WHERE date = ?1;") {
            stmt.bind_text(1, &today);
            if stmt.step() == SQLITE_ROW {
                return stmt.column_int(0);
            }
        }
        0
    }
    pub fn get_recent_daily_stats(&self, days: i32) -> Vec<DailyStat> {
        let mut list = Vec::new();
        let Some(conn) = self.open() else {
            return list;
        };
        if let Some(stmt) = conn.prepare(
            "SELECT date, total_keys, backspace_keys, active_seconds, peak_wpm,
                    CASE WHEN avg_wpm_samples > 0 THEN avg_wpm_sum / avg_wpm_samples ELSE 0 END,
                    letters_keys, digits_keys, punct_keys, whitespace_keys,
                    CASE WHEN cadence_samples > 0 THEN cadence_sum_ms / cadence_samples ELSE 0 END
             FROM daily_stats
             ORDER BY date DESC
             LIMIT ?1;",
        ) {
            stmt.bind_int(1, days);
            while stmt.step() == SQLITE_ROW {
                list.push(DailyStat {
                    date: stmt.column_text(0),
                    total_keys: stmt.column_int(1),
                    backspace_keys: stmt.column_int(2),
                    active_seconds: stmt.column_double(3),
                    peak_wpm: stmt.column_double(4),
                    avg_wpm: stmt.column_double(5),
                    letters_keys: stmt.column_int(6),
                    digits_keys: stmt.column_int(7),
                    punct_keys: stmt.column_int(8),
                    whitespace_keys: stmt.column_int(9),
                    avg_cadence_ms: stmt.column_double(10),
                });
            }
        }
        list.reverse();
        list
    }

    pub fn get_hourly_stats(&self) -> Vec<HourlyStat> {
        let mut map = HashMap::new();
        if let Some(conn) = self.open() {
            if let Some(stmt) =
                conn.prepare("SELECT hour, total_keys, active_seconds, peak_wpm FROM hourly_stats;")
            {
                while stmt.step() == SQLITE_ROW {
                    let h = stmt.column_int(0);
                    map.insert(
                        h,
                        HourlyStat {
                            hour: h,
                            total_keys: stmt.column_int(1),
                            active_seconds: stmt.column_double(2),
                            peak_wpm: stmt.column_double(3),
                        },
                    );
                }
            }
        }
        (0..24)
            .map(|h| {
                map.remove(&h).unwrap_or(HourlyStat {
                    hour: h,
                    total_keys: 0,
                    active_seconds: 0.0,
                    peak_wpm: 0.0,
                })
            })
            .collect()
    }

    pub fn get_app_stats(&self, limit: i32) -> Vec<AppUsageStat> {
        let mut list = Vec::new();
        let Some(conn) = self.open() else {
            return list;
        };
        if let Some(stmt) = conn.prepare(
            "SELECT app_name, total_keys, active_seconds, peak_wpm,
                    CASE WHEN avg_wpm_samples > 0 THEN avg_wpm_sum / avg_wpm_samples ELSE 0 END
             FROM app_stats
             ORDER BY total_keys DESC
             LIMIT ?1;",
        ) {
            stmt.bind_int(1, limit);
            while stmt.step() == SQLITE_ROW {
                list.push(AppUsageStat {
                    app_name: stmt.column_text(0),
                    total_keys: stmt.column_int(1),
                    active_seconds: stmt.column_double(2),
                    peak_wpm: stmt.column_double(3),
                    avg_wpm: stmt.column_double(4),
                });
            }
        }
        list
    }

    pub fn get_top_weak_keys(&self, limit: i32) -> Vec<WeakKeyStat> {
        let mut list = Vec::new();
        let Some(conn) = self.open() else {
            return list;
        };
        if let Some(stmt) = conn.prepare(
            "SELECT key_char, attempts, errors
             FROM weak_keys
             WHERE errors > 0
             ORDER BY (CAST(errors AS REAL) / MAX(1, attempts)) DESC, errors DESC
             LIMIT ?1;",
        ) {
            stmt.bind_int(1, limit);
            while stmt.step() == SQLITE_ROW {
                let s = stmt.column_text(0);
                let Some(ch) = s.chars().next() else {
                    continue;
                };
                let att = stmt.column_int(1);
                let err = stmt.column_int(2);
                list.push(WeakKeyStat {
                    key: ch,
                    attempts: att,
                    errors: err,
                    error_rate_percent: (err as f64 * 100.0) / att.max(1) as f64,
                });
            }
        }
        list
    }

    pub fn get_recent_tests(&self, limit: i32) -> Vec<TestResult> {
        let mut list = Vec::new();
        let Some(conn) = self.open() else {
            return list;
        };
        if let Some(stmt) = conn.prepare(
            "SELECT timestamp_utc, mode, content_type, net_wpm, raw_wpm, accuracy, consistency, total_chars, error_count, duration_seconds
             FROM test_results
             ORDER BY id DESC
             LIMIT ?1;",
        ) {
            stmt.bind_int(1, limit);
            while stmt.step() == SQLITE_ROW {
                let ts_str = stmt.column_text(0);
                let ts = DateTime::parse_from_rfc3339(&ts_str)
                    .map(|d| d.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now());
                let mode = TestMode::from_str(&stmt.column_text(1)).unwrap_or_default();
                let ct = TestContentType::from_str(&stmt.column_text(2)).unwrap_or_default();
                list.push(TestResult {
                    timestamp_utc: ts,
                    mode,
                    content_type: ct,
                    net_wpm: stmt.column_double(3),
                    raw_wpm: stmt.column_double(4),
                    accuracy_percent: stmt.column_double(5),
                    consistency_percent: stmt.column_double(6),
                    total_chars: stmt.column_int(7),
                    error_count: stmt.column_int(8),
                    duration_seconds: stmt.column_double(9),
                    per_second_wpm: Vec::new(),
                    weak_keys: Vec::new(),
                });
            }
        }
        list
    }
}
