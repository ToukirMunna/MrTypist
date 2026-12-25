use crate::domain::TestResult;
use crate::services::sqlite_ffi::{Connection, SQLITE_ROW};
use crate::services::win32::app_data_dir;
use chrono::{Local, Timelike};
use std::fs;
use std::path::PathBuf;

#[derive(Clone)]
pub struct StorageService {
    pub(crate) db_path: String,
}

impl StorageService {
    pub fn new(custom_path: Option<PathBuf>) -> Self {
        let path = custom_path.unwrap_or_else(|| app_data_dir().join("mrtypist.db"));
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let service = Self {
            db_path: path.to_string_lossy().into_owned(),
        };
        service.ensure_schema();
        service
    }

    pub(crate) fn open(&self) -> Option<Connection> {
        Connection::open(&self.db_path)
    }

    fn ensure_schema(&self) {
        let Some(conn) = self.open() else {
            return;
        };
        conn.exec(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS daily_stats (
                 date TEXT PRIMARY KEY,
                 total_keys INTEGER NOT NULL DEFAULT 0,
                 backspace_keys INTEGER NOT NULL DEFAULT 0,
                 active_seconds REAL NOT NULL DEFAULT 0,
                 peak_wpm REAL NOT NULL DEFAULT 0,
                 avg_wpm_sum REAL NOT NULL DEFAULT 0,
                 avg_wpm_samples INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS hourly_stats (
                 hour INTEGER PRIMARY KEY,
                 total_keys INTEGER NOT NULL DEFAULT 0,
                 active_seconds REAL NOT NULL DEFAULT 0,
                 peak_wpm REAL NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS test_results (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 timestamp_utc TEXT NOT NULL,
                 mode TEXT NOT NULL,
                 content_type TEXT NOT NULL,
                 net_wpm REAL NOT NULL,
                 raw_wpm REAL NOT NULL,
                 accuracy REAL NOT NULL,
                 consistency REAL NOT NULL,
                 total_chars INTEGER NOT NULL,
                 error_count INTEGER NOT NULL,
                 duration_seconds REAL NOT NULL
             );
             CREATE TABLE IF NOT EXISTS app_stats (
                 app_name TEXT PRIMARY KEY,
                 total_keys INTEGER NOT NULL DEFAULT 0,
                 active_seconds REAL NOT NULL DEFAULT 0,
                 peak_wpm REAL NOT NULL DEFAULT 0,
                 avg_wpm_sum REAL NOT NULL DEFAULT 0,
                 avg_wpm_samples INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS weak_keys (
                 key_char TEXT PRIMARY KEY,
                 attempts INTEGER NOT NULL DEFAULT 0,
                 errors INTEGER NOT NULL DEFAULT 0
             );
             CREATE TABLE IF NOT EXISTS daily_app_stats (
                 date TEXT NOT NULL,
                 app_name TEXT NOT NULL,
                 total_keys INTEGER NOT NULL DEFAULT 0,
                 active_seconds REAL NOT NULL DEFAULT 0,
                 PRIMARY KEY (date, app_name)
             );",
        );

        Self::ensure_column(&conn, "daily_stats", "letters_keys", "INTEGER NOT NULL DEFAULT 0");
        Self::ensure_column(&conn, "daily_stats", "digits_keys", "INTEGER NOT NULL DEFAULT 0");
        Self::ensure_column(&conn, "daily_stats", "punct_keys", "INTEGER NOT NULL DEFAULT 0");
        Self::ensure_column(&conn, "daily_stats", "whitespace_keys", "INTEGER NOT NULL DEFAULT 0");
        Self::ensure_column(&conn, "daily_stats", "cadence_sum_ms", "REAL NOT NULL DEFAULT 0");
        Self::ensure_column(&conn, "daily_stats", "cadence_samples", "INTEGER NOT NULL DEFAULT 0");
        Self::ensure_column(&conn, "daily_stats", "shortcut_keys", "INTEGER NOT NULL DEFAULT 0");
    }

    fn ensure_column(conn: &Connection, table: &str, column: &str, definition: &str) {
        let mut exists = false;
        if let Some(stmt) = conn.prepare(&format!("PRAGMA table_info({table});")) {
            while stmt.step() == SQLITE_ROW {
                if stmt.column_text(1).eq_ignore_ascii_case(column) {
                    exists = true;
                    break;
                }
            }
        }
        if !exists {
            conn.exec(&format!("ALTER TABLE {table} ADD COLUMN {column} {definition};"));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn record_activity_delta(
        &self,
        total_keys_delta: i32,
        backspace_delta: i32,
        active_seconds_delta: f64,
        peak_wpm: f64,
        current_avg_wpm: f64,
        letters_delta: i32,
        digits_delta: i32,
        punct_delta: i32,
        whitespace_delta: i32,
        avg_cadence_ms: f64,
        shortcut_delta: i32,
    ) {
        if total_keys_delta <= 0 && active_seconds_delta <= 0.0 && shortcut_delta <= 0 {
            return;
        }
        let Some(conn) = self.open() else {
            return;
        };
        let now = Local::now();
        let today = now.format("%Y-%m-%d").to_string();
        let hour = now.hour() as i32;

        if let Some(stmt) = conn.prepare(
            "INSERT INTO daily_stats (date, total_keys, backspace_keys, active_seconds, peak_wpm, avg_wpm_sum, avg_wpm_samples,
                                      letters_keys, digits_keys, punct_keys, whitespace_keys, cadence_sum_ms, cadence_samples, shortcut_keys)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
             ON CONFLICT(date) DO UPDATE SET
                 total_keys = total_keys + ?2,
                 backspace_keys = backspace_keys + ?3,
                 active_seconds = active_seconds + ?4,
                 peak_wpm = MAX(peak_wpm, ?5),
                 avg_wpm_sum = avg_wpm_sum + ?6,
                 avg_wpm_samples = avg_wpm_samples + ?7,
                 letters_keys = letters_keys + ?8,
                 digits_keys = digits_keys + ?9,
                 punct_keys = punct_keys + ?10,
                 whitespace_keys = whitespace_keys + ?11,
                 cadence_sum_ms = cadence_sum_ms + ?12,
                 cadence_samples = cadence_samples + ?13,
                 shortcut_keys = shortcut_keys + ?14;",
        ) {
            stmt.bind_text(1, &today);
            stmt.bind_int(2, total_keys_delta);
            stmt.bind_int(3, backspace_delta);
            stmt.bind_double(4, active_seconds_delta);
            stmt.bind_double(5, peak_wpm);
            stmt.bind_double(6, if current_avg_wpm > 0.0 { current_avg_wpm } else { 0.0 });
            stmt.bind_int(7, i32::from(current_avg_wpm > 0.0));
            stmt.bind_int(8, letters_delta);
            stmt.bind_int(9, digits_delta);
            stmt.bind_int(10, punct_delta);
            stmt.bind_int(11, whitespace_delta);
            stmt.bind_double(12, if avg_cadence_ms > 0.0 { avg_cadence_ms } else { 0.0 });
            stmt.bind_int(13, i32::from(avg_cadence_ms > 0.0));
            stmt.bind_int(14, shortcut_delta);
            stmt.step();
        }

        if let Some(stmt) = conn.prepare(
            "INSERT INTO hourly_stats (hour, total_keys, active_seconds, peak_wpm)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(hour) DO UPDATE SET
                 total_keys = total_keys + ?2,
                 active_seconds = active_seconds + ?3,
                 peak_wpm = MAX(peak_wpm, ?4);",
        ) {
            stmt.bind_int(1, hour);
            stmt.bind_int(2, total_keys_delta);
            stmt.bind_double(3, active_seconds_delta);
            stmt.bind_double(4, peak_wpm);
            stmt.step();
        };
    }

    pub fn record_app_activity_delta(
        &self,
        app_name: &str,
        keys_delta: i32,
        active_seconds_delta: f64,
        peak_wpm: f64,
        avg_wpm: f64,
    ) {
        if app_name.trim().is_empty() || keys_delta <= 0 {
            return;
        }
        let Some(conn) = self.open() else {
            return;
        };
        if let Some(stmt) = conn.prepare(
            "INSERT INTO app_stats (app_name, total_keys, active_seconds, peak_wpm, avg_wpm_sum, avg_wpm_samples)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(app_name) DO UPDATE SET
                 total_keys = total_keys + ?2,
                 active_seconds = active_seconds + ?3,
                 peak_wpm = MAX(peak_wpm, ?4),
                 avg_wpm_sum = avg_wpm_sum + ?5,
                 avg_wpm_samples = avg_wpm_samples + ?6;",
        ) {
            stmt.bind_text(1, app_name);
            stmt.bind_int(2, keys_delta);
            stmt.bind_double(3, active_seconds_delta);
            stmt.bind_double(4, peak_wpm);
            stmt.bind_double(5, if avg_wpm > 0.0 { avg_wpm } else { 0.0 });
            stmt.bind_int(6, i32::from(avg_wpm > 0.0));
            stmt.step();
        };

        let today = Local::now().format("%Y-%m-%d").to_string();
        if let Some(stmt) = conn.prepare(
            "INSERT INTO daily_app_stats (date, app_name, total_keys, active_seconds)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(date, app_name) DO UPDATE SET
                 total_keys = total_keys + ?3,
                 active_seconds = active_seconds + ?4;",
        ) {
            stmt.bind_text(1, &today);
            stmt.bind_text(2, app_name);
            stmt.bind_int(3, keys_delta);
            stmt.bind_double(4, active_seconds_delta);
            stmt.step();
        };
    }

    pub fn save_test_result(&self, result: &TestResult) {
        let Some(conn) = self.open() else {
            return;
        };
        if let Some(stmt) = conn.prepare(
            "INSERT INTO test_results (timestamp_utc, mode, content_type, net_wpm, raw_wpm, accuracy, consistency, total_chars, error_count, duration_seconds)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10);",
        ) {
            stmt.bind_text(1, &result.timestamp_utc.to_rfc3339());
            stmt.bind_text(2, result.mode.as_str());
            stmt.bind_text(3, result.content_type.as_str());
            stmt.bind_double(4, result.net_wpm);
            stmt.bind_double(5, result.raw_wpm);
            stmt.bind_double(6, result.accuracy_percent);
            stmt.bind_double(7, result.consistency_percent);
            stmt.bind_int(8, result.total_chars);
            stmt.bind_int(9, result.error_count);
            stmt.bind_double(10, result.duration_seconds);
            stmt.step();
        }

        for wk in &result.weak_keys {
            if let Some(stmt) = conn.prepare(
                "INSERT INTO weak_keys (key_char, attempts, errors)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(key_char) DO UPDATE SET
                     attempts = attempts + ?2,
                     errors = errors + ?3;",
            ) {
                let mut buf = [0u8; 4];
                let ch_str = wk.key.encode_utf8(&mut buf);
                stmt.bind_text(1, ch_str);
                stmt.bind_int(2, wk.attempts);
                stmt.bind_int(3, wk.errors);
                stmt.step();
            }
        }
    }
}
