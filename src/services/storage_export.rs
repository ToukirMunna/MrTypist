use crate::services::sqlite_ffi::SQLITE_ROW;
use crate::services::storage::StorageService;
use crate::services::win32::{to_wide, HWND};
use chrono::{Local, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Default)]
struct ExportBundle {
    exported_at_utc: String,
    #[serde(default)]
    daily_stats: Vec<ExportDaily>,
    #[serde(default)]
    hourly_stats: Vec<ExportHourly>,
    #[serde(default)]
    app_stats: Vec<ExportApp>,
    #[serde(default)]
    weak_keys: Vec<ExportWeakKey>,
    #[serde(default)]
    test_results: Vec<ExportTest>,
}

#[derive(Serialize, Deserialize)]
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
    #[serde(default)]
    shortcut_keys: i32,
}

#[derive(Serialize, Deserialize)]
struct ExportHourly {
    hour: i32,
    total_keys: i32,
    active_seconds: f64,
    peak_wpm: f64,
}

#[derive(Serialize, Deserialize)]
struct ExportApp {
    app_name: String,
    total_keys: i32,
    active_seconds: f64,
    peak_wpm: f64,
    avg_wpm: f64,
}

#[derive(Serialize, Deserialize)]
struct ExportWeakKey {
    key: String,
    attempts: i32,
    errors: i32,
    error_rate_percent: f64,
}

#[derive(Serialize, Deserialize)]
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
            conn.exec("DELETE FROM app_stats; DELETE FROM daily_app_stats;");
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
        if let Some(stmt) = conn.prepare("DELETE FROM daily_app_stats WHERE date = ?1;") {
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
                    shortcut_keys: d.shortcut_keys,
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

    pub fn import_json(&self, path: &Path) -> Result<String, String> {
        let raw = fs::read_to_string(path).map_err(|e| format!("Failed to read file: {e}"))?;
        let bundle: ExportBundle =
            serde_json::from_str(&raw).map_err(|e| format!("Invalid JSON backup: {e}"))?;
        let conn = self.open().ok_or_else(|| "Failed to open SQLite database.".to_string())?;

        let mut days_imported = 0usize;
        for d in &bundle.daily_stats {
            if let Some(stmt) = conn.prepare(
                "INSERT INTO daily_stats (date, total_keys, backspace_keys, active_seconds, peak_wpm, avg_wpm_sum, avg_wpm_samples,
                                          letters_keys, digits_keys, punct_keys, whitespace_keys, cadence_sum_ms, cadence_samples, shortcut_keys)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
                 ON CONFLICT(date) DO UPDATE SET
                     total_keys = MAX(total_keys, ?2),
                     backspace_keys = MAX(backspace_keys, ?3),
                     active_seconds = MAX(active_seconds, ?4),
                     peak_wpm = MAX(peak_wpm, ?5),
                     letters_keys = MAX(letters_keys, ?8),
                     digits_keys = MAX(digits_keys, ?9),
                     punct_keys = MAX(punct_keys, ?10),
                     whitespace_keys = MAX(whitespace_keys, ?11),
                     shortcut_keys = MAX(shortcut_keys, ?14);",
            ) {
                stmt.bind_text(1, &d.date);
                stmt.bind_int(2, d.total_keys);
                stmt.bind_int(3, d.backspace_keys);
                stmt.bind_double(4, d.active_seconds);
                stmt.bind_double(5, d.peak_wpm);
                stmt.bind_double(6, d.avg_wpm);
                stmt.bind_int(7, i32::from(d.avg_wpm > 0.0));
                stmt.bind_int(8, d.letters_keys);
                stmt.bind_int(9, d.digits_keys);
                stmt.bind_int(10, d.punct_keys);
                stmt.bind_int(11, d.whitespace_keys);
                stmt.bind_double(12, d.avg_cadence_ms);
                stmt.bind_int(13, i32::from(d.avg_cadence_ms > 0.0));
                stmt.bind_int(14, d.shortcut_keys);
                stmt.step();
                days_imported += 1;
            };
        }

        for h in &bundle.hourly_stats {
            if let Some(stmt) = conn.prepare(
                "INSERT INTO hourly_stats (hour, total_keys, active_seconds, peak_wpm)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(hour) DO UPDATE SET
                     total_keys = MAX(total_keys, ?2),
                     active_seconds = MAX(active_seconds, ?3),
                     peak_wpm = MAX(peak_wpm, ?4);",
            ) {
                stmt.bind_int(1, h.hour);
                stmt.bind_int(2, h.total_keys);
                stmt.bind_double(3, h.active_seconds);
                stmt.bind_double(4, h.peak_wpm);
                stmt.step();
            };
        }

        for a in &bundle.app_stats {
            if let Some(stmt) = conn.prepare(
                "INSERT INTO app_stats (app_name, total_keys, active_seconds, peak_wpm, avg_wpm_sum, avg_wpm_samples)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(app_name) DO UPDATE SET
                     total_keys = MAX(total_keys, ?2),
                     active_seconds = MAX(active_seconds, ?3),
                     peak_wpm = MAX(peak_wpm, ?4);",
            ) {
                stmt.bind_text(1, &a.app_name);
                stmt.bind_int(2, a.total_keys);
                stmt.bind_double(3, a.active_seconds);
                stmt.bind_double(4, a.peak_wpm);
                stmt.bind_double(5, a.avg_wpm);
                stmt.bind_int(6, i32::from(a.avg_wpm > 0.0));
                stmt.step();
            };
        }

        for w in &bundle.weak_keys {
            if let Some(stmt) = conn.prepare(
                "INSERT INTO weak_keys (key_char, attempts, errors)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(key_char) DO UPDATE SET
                     attempts = MAX(attempts, ?2),
                     errors = MAX(errors, ?3);",
            ) {
                stmt.bind_text(1, &w.key);
                stmt.bind_int(2, w.attempts);
                stmt.bind_int(3, w.errors);
                stmt.step();
            };
        }

        let mut tests_imported = 0usize;
        for t in &bundle.test_results {
            let mut exists = false;
            if let Some(check) = conn.prepare(
                "SELECT 1 FROM test_results WHERE timestamp_utc = ?1 AND mode = ?2 LIMIT 1;",
            ) {
                check.bind_text(1, &t.timestamp_utc);
                check.bind_text(2, &t.mode);
                if check.step() == SQLITE_ROW {
                    exists = true;
                }
            };
            if exists {
                continue;
            }
            if let Some(stmt) = conn.prepare(
                "INSERT INTO test_results (timestamp_utc, mode, content_type, net_wpm, raw_wpm, accuracy, consistency, total_chars, error_count, duration_seconds)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10);",
            ) {
                stmt.bind_text(1, &t.timestamp_utc);
                stmt.bind_text(2, &t.mode);
                stmt.bind_text(3, &t.content_type);
                stmt.bind_double(4, t.net_wpm);
                stmt.bind_double(5, t.raw_wpm);
                stmt.bind_double(6, t.accuracy_percent);
                stmt.bind_double(7, t.consistency_percent);
                stmt.bind_int(8, t.total_chars);
                stmt.bind_int(9, t.error_count);
                stmt.bind_double(10, t.duration_seconds);
                stmt.step();
                tests_imported += 1;
            };
        }

        Ok(format!(
            "Merged backup: {days_imported} days, {} apps, {tests_imported} new tests.",
            bundle.app_stats.len()
        ))
    }
}

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: HWND,
    h_instance: isize,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: isize,
    lp_template_name: *const u16,
    pv_reserved: isize,
    dw_reserved: u32,
    flags_ex: u32,
}

pub fn pick_json_file() -> Option<PathBuf> {
    let filter: Vec<u16> = "JSON Backups (*.json)\0*.json\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title = to_wide("Import MrTypist JSON Backup");
    let mut file_buf = vec![0u16; 1024];
    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: 0,
        h_instance: 0,
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title.as_ptr(),
        flags: 0x0000_0800 | 0x0000_1000 | 0x0000_0008, // PATHMUSTEXIST | FILEMUSTEXIST | NOCHANGEDIR
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: std::ptr::null(),
        l_cust_data: 0,
        lpfn_hook: 0,
        lp_template_name: std::ptr::null(),
        pv_reserved: 0,
        dw_reserved: 0,
        flags_ex: 0,
    };
    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok != 0 {
        let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        let s = String::from_utf16_lossy(&file_buf[..end]);
        if !s.is_empty() {
            return Some(PathBuf::from(s));
        }
    }
    None
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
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
