use crate::services::storage::StorageService;
use crate::services::win32::{to_wide, HWND};
use chrono::{Local, Utc};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize)]
struct ExportBundle {
    exported_at_utc: String,
    daily_stats: Vec<ExportDaily>,
    hourly_stats: Vec<ExportHourly>,
    app_stats: Vec<ExportApp>,
    weak_keys: Vec<ExportWeakKey>,
    test_results: Vec<ExportTest>,
}

#[derive(Serialize)]
struct ExportDaily {
    date: String,
    total_keys: i32,
    backspace_keys: i32,
    active_seconds: f64,
    peak_wpm: f64,
    avg_wpm: f64,
    letters_keys: i32,
    digits_keys: i32,
    punct_keys: i32,
    whitespace_keys: i32,
    avg_cadence_ms: f64,
}

#[derive(Serialize)]
struct ExportHourly {
    hour: i32,
    total_keys: i32,
    active_seconds: f64,
    peak_wpm: f64,
}

#[derive(Serialize)]
struct ExportApp {
    app_name: String,
    total_keys: i32,
    active_seconds: f64,
    peak_wpm: f64,
    avg_wpm: f64,
}

#[derive(Serialize)]
struct ExportWeakKey {
    key: String,
    attempts: i32,
    errors: i32,
    error_rate_percent: f64,
}

#[derive(Serialize)]
struct ExportTest {
    timestamp_utc: String,
    mode: String,
    content_type: String,
    net_wpm: f64,
    raw_wpm: f64,
    accuracy_percent: f64,
    consistency_percent: f64,
    total_chars: i32,
    error_count: i32,
    duration_seconds: f64,
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

impl StorageService {
    pub fn data_dir(&self) -> PathBuf {
        PathBuf::from(&self.db_path)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."))
    }

    pub fn clear_test_history(&self) {
        if let Some(conn) = self.open() {
            conn.exec("DELETE FROM test_results;");
        }
    }

    pub fn clear_weak_keys(&self) {
        if let Some(conn) = self.open() {
            conn.exec("DELETE FROM weak_keys;");
        }
    }

    pub fn clear_app_stats(&self) {
        if let Some(conn) = self.open() {
            conn.exec("DELETE FROM app_stats;");
        }
    }

    pub fn clear_today_stats(&self) {
        let Some(conn) = self.open() else {
            return;
        };
        let today = Local::now().format("%Y-%m-%d").to_string();
        if let Some(stmt) = conn.prepare("DELETE FROM daily_stats WHERE date = ?1;") {
            stmt.bind_text(1, &today);
            stmt.step();
        };
    }

    pub fn export_csv(&self) -> Result<PathBuf, String> {
        let export_dir = self.data_dir().join("exports");
        fs::create_dir_all(&export_dir).map_err(|e| format!("Failed to create export folder: {e}"))?;
        let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();

        let daily = self.get_recent_daily_stats(3650);
        let mut daily_csv = String::from(
            "date,total_keys,backspace_keys,active_seconds,peak_wpm,avg_wpm,letters_keys,digits_keys,punct_keys,whitespace_keys,avg_cadence_ms\n",
        );
        for d in daily {
            daily_csv.push_str(&format!(
                "{},{},{},{:.2},{:.2},{:.2},{},{},{},{},{:.2}\n",
                csv_escape(&d.date),
                d.total_keys,
                d.backspace_keys,
                d.active_seconds,
                d.peak_wpm,
                d.avg_wpm,
                d.letters_keys,
                d.digits_keys,
                d.punct_keys,
                d.whitespace_keys,
                d.avg_cadence_ms
            ));
        }
        fs::write(export_dir.join(format!("mrtypist-daily-{stamp}.csv")), daily_csv)
            .map_err(|e| format!("Failed to write daily CSV: {e}"))?;

        let apps = self.get_app_stats(1000);
        let mut apps_csv = String::from("app_name,total_keys,active_seconds,peak_wpm,avg_wpm\n");
        for a in apps {
            apps_csv.push_str(&format!(
                "{},{},{:.2},{:.2},{:.2}\n",
                csv_escape(&a.app_name),
                a.total_keys,
                a.active_seconds,
                a.peak_wpm,
                a.avg_wpm
            ));
        }
        fs::write(export_dir.join(format!("mrtypist-apps-{stamp}.csv")), apps_csv)
            .map_err(|e| format!("Failed to write apps CSV: {e}"))?;

        let tests = self.get_recent_tests(10_000);
        let mut tests_csv = String::from(
            "timestamp_utc,mode,content_type,net_wpm,raw_wpm,accuracy_percent,consistency_percent,total_chars,error_count,duration_seconds\n",
        );
        for t in tests {
            tests_csv.push_str(&format!(
                "{},{},{},{:.2},{:.2},{:.2},{:.2},{},{},{:.2}\n",
                csv_escape(&t.timestamp_utc.to_rfc3339()),
                csv_escape(t.mode.as_str()),
                csv_escape(t.content_type.as_str()),
                t.net_wpm,
                t.raw_wpm,
                t.accuracy_percent,
                t.consistency_percent,
                t.total_chars,
                t.error_count,
                t.duration_seconds
            ));
        }
        fs::write(export_dir.join(format!("mrtypist-tests-{stamp}.csv")), tests_csv)
            .map_err(|e| format!("Failed to write tests CSV: {e}"))?;

        Ok(export_dir)
    }

    pub fn export_json(&self) -> Result<PathBuf, String> {
        let export_dir = self.data_dir().join("exports");
        fs::create_dir_all(&export_dir).map_err(|e| format!("Failed to create export folder: {e}"))?;
        let stamp = Local::now().format("%Y%m%d-%H%M%S").to_string();
        let file = export_dir.join(format!("mrtypist-export-{stamp}.json"));

        let bundle = ExportBundle {
            exported_at_utc: Utc::now().to_rfc3339(),
            daily_stats: self
                .get_recent_daily_stats(3650)
                .into_iter()
                .map(|d| ExportDaily {
                    date: d.date,
                    total_keys: d.total_keys,
                    backspace_keys: d.backspace_keys,
                    active_seconds: d.active_seconds,
                    peak_wpm: d.peak_wpm,
                    avg_wpm: d.avg_wpm,
                    letters_keys: d.letters_keys,
                    digits_keys: d.digits_keys,
                    punct_keys: d.punct_keys,
                    whitespace_keys: d.whitespace_keys,
                    avg_cadence_ms: d.avg_cadence_ms,
                })
                .collect(),
            hourly_stats: self
                .get_hourly_stats()
                .into_iter()
                .map(|h| ExportHourly {
                    hour: h.hour,
                    total_keys: h.total_keys,
                    active_seconds: h.active_seconds,
                    peak_wpm: h.peak_wpm,
                })
                .collect(),
            app_stats: self
                .get_app_stats(1000)
                .into_iter()
                .map(|a| ExportApp {
                    app_name: a.app_name,
                    total_keys: a.total_keys,
                    active_seconds: a.active_seconds,
                    peak_wpm: a.peak_wpm,
                    avg_wpm: a.avg_wpm,
                })
                .collect(),
            weak_keys: self
                .get_top_weak_keys(256)
                .into_iter()
                .map(|w| ExportWeakKey {
                    key: w.key.to_string(),
                    attempts: w.attempts,
                    errors: w.errors,
                    error_rate_percent: w.error_rate_percent,
                })
                .collect(),
            test_results: self
                .get_recent_tests(10_000)
                .into_iter()
                .map(|t| ExportTest {
                    timestamp_utc: t.timestamp_utc.to_rfc3339(),
                    mode: t.mode.as_str().to_string(),
                    content_type: t.content_type.as_str().to_string(),
                    net_wpm: t.net_wpm,
                    raw_wpm: t.raw_wpm,
                    accuracy_percent: t.accuracy_percent,
                    consistency_percent: t.consistency_percent,
                    total_chars: t.total_chars,
                    error_count: t.error_count,
                    duration_seconds: t.duration_seconds,
                })
                .collect(),
        };

        let json = serde_json::to_string_pretty(&bundle)
            .map_err(|e| format!("Failed to serialize JSON: {e}"))?;
        fs::write(&file, json).map_err(|e| format!("Failed to write JSON file: {e}"))?;
        Ok(file)
    }
}

pub fn open_folder(path: &Path) {
    let verb = to_wide("open");
    let target = to_wide(&path.to_string_lossy());
    unsafe {
        ShellExecuteW(0, verb.as_ptr(), target.as_ptr(), std::ptr::null(), std::ptr::null(), 1);
    }
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: HWND,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> isize;
}
