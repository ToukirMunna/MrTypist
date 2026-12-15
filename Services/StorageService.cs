using System.IO;
using Microsoft.Data.Sqlite;
using MrTypist.Domain;

namespace MrTypist.Services;

/// <summary>
/// Local-first SQLite persistence in %LocalAppData%\MrTypist\mrtypist.db.
/// All schema updates are additive and non-destructive.
/// </summary>
public sealed partial class StorageService
{
    private readonly string _connectionString;

    public StorageService(string? dbPath = null)
    {
        string path = dbPath ?? Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "MrTypist",
            "mrtypist.db");

        string? dir = Path.GetDirectoryName(path);
        if (!string.IsNullOrEmpty(dir)) Directory.CreateDirectory(dir);

        _connectionString = $"Data Source={path}";
        EnsureSchema();
    }

    private void EnsureSchema()
    {
        using var conn = new SqliteConnection(_connectionString);
        conn.Open();

        using var cmd = conn.CreateCommand();
        cmd.CommandText = """
            PRAGMA journal_mode=WAL;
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
            """;
        cmd.ExecuteNonQuery();

        EnsureColumn(conn, "daily_stats", "letters_keys", "INTEGER NOT NULL DEFAULT 0");
        EnsureColumn(conn, "daily_stats", "digits_keys", "INTEGER NOT NULL DEFAULT 0");
        EnsureColumn(conn, "daily_stats", "punct_keys", "INTEGER NOT NULL DEFAULT 0");
        EnsureColumn(conn, "daily_stats", "whitespace_keys", "INTEGER NOT NULL DEFAULT 0");
        EnsureColumn(conn, "daily_stats", "cadence_sum_ms", "REAL NOT NULL DEFAULT 0");
        EnsureColumn(conn, "daily_stats", "cadence_samples", "INTEGER NOT NULL DEFAULT 0");
    }

    private static void EnsureColumn(SqliteConnection conn, string table, string column, string definition)
    {
        using var check = conn.CreateCommand();
        check.CommandText = $"PRAGMA table_info({table});";
        using var reader = check.ExecuteReader();
        while (reader.Read())
        {
            if (string.Equals(reader.GetString(1), column, StringComparison.OrdinalIgnoreCase))
                return;
        }

        using var alter = conn.CreateCommand();
        alter.CommandText = $"ALTER TABLE {table} ADD COLUMN {column} {definition};";
        alter.ExecuteNonQuery();
    }

    public void RecordActivityDelta(
        int totalKeysDelta, int backspaceDelta, double activeSecondsDelta,
        double peakWpm, double currentAvgWpm,
        int lettersDelta = 0, int digitsDelta = 0, int punctDelta = 0, int whitespaceDelta = 0, double avgCadenceMs = 0)
    {
        if (totalKeysDelta <= 0 && activeSecondsDelta <= 0) return;

        string today = DateTime.Now.ToString("yyyy-MM-dd");
        int hour = DateTime.Now.Hour;

        using var conn = new SqliteConnection(_connectionString);
        conn.Open();

        using var cmd = conn.CreateCommand();
        cmd.CommandText = """
            INSERT INTO daily_stats (date, total_keys, backspace_keys, active_seconds, peak_wpm, avg_wpm_sum, avg_wpm_samples,
                                     letters_keys, digits_keys, punct_keys, whitespace_keys, cadence_sum_ms, cadence_samples)
            VALUES ($date, $keys, $bk, $sec, $peak, $avg, $samples, $let, $dig, $pun, $ws, $cad, $cadN)
            ON CONFLICT(date) DO UPDATE SET
                total_keys = total_keys + $keys,
                backspace_keys = backspace_keys + $bk,
                active_seconds = active_seconds + $sec,
                peak_wpm = MAX(peak_wpm, $peak),
                avg_wpm_sum = avg_wpm_sum + $avg,
                avg_wpm_samples = avg_wpm_samples + $samples,
                letters_keys = letters_keys + $let,
                digits_keys = digits_keys + $dig,
                punct_keys = punct_keys + $pun,
                whitespace_keys = whitespace_keys + $ws,
                cadence_sum_ms = cadence_sum_ms + $cad,
                cadence_samples = cadence_samples + $cadN;

            INSERT INTO hourly_stats (hour, total_keys, active_seconds, peak_wpm)
            VALUES ($hour, $keys, $sec, $peak)
            ON CONFLICT(hour) DO UPDATE SET
                total_keys = total_keys + $keys,
                active_seconds = active_seconds + $sec,
                peak_wpm = MAX(peak_wpm, $peak);
            """;
        cmd.Parameters.AddWithValue("$date", today);
        cmd.Parameters.AddWithValue("$hour", hour);
        cmd.Parameters.AddWithValue("$keys", totalKeysDelta);
        cmd.Parameters.AddWithValue("$bk", backspaceDelta);
        cmd.Parameters.AddWithValue("$sec", activeSecondsDelta);
        cmd.Parameters.AddWithValue("$peak", peakWpm);
        cmd.Parameters.AddWithValue("$avg", currentAvgWpm > 0 ? currentAvgWpm : 0);
        cmd.Parameters.AddWithValue("$samples", currentAvgWpm > 0 ? 1 : 0);
        cmd.Parameters.AddWithValue("$let", lettersDelta);
        cmd.Parameters.AddWithValue("$dig", digitsDelta);
        cmd.Parameters.AddWithValue("$pun", punctDelta);
        cmd.Parameters.AddWithValue("$ws", whitespaceDelta);
        cmd.Parameters.AddWithValue("$cad", avgCadenceMs > 0 ? avgCadenceMs : 0);
        cmd.Parameters.AddWithValue("$cadN", avgCadenceMs > 0 ? 1 : 0);
        cmd.ExecuteNonQuery();
    }

    public void RecordAppActivityDelta(string appName, int keysDelta, double activeSecondsDelta, double peakWpm, double avgWpm)
    {
        if (string.IsNullOrWhiteSpace(appName) || keysDelta <= 0) return;

        using var conn = new SqliteConnection(_connectionString);
        conn.Open();

        using var cmd = conn.CreateCommand();
        cmd.CommandText = """
            INSERT INTO app_stats (app_name, total_keys, active_seconds, peak_wpm, avg_wpm_sum, avg_wpm_samples)
            VALUES ($app, $keys, $sec, $peak, $avg, $samples)
            ON CONFLICT(app_name) DO UPDATE SET
                total_keys = total_keys + $keys,
                active_seconds = active_seconds + $sec,
                peak_wpm = MAX(peak_wpm, $peak),
                avg_wpm_sum = avg_wpm_sum + $avg,
                avg_wpm_samples = avg_wpm_samples + $samples;
            """;
        cmd.Parameters.AddWithValue("$app", appName);
        cmd.Parameters.AddWithValue("$keys", keysDelta);
        cmd.Parameters.AddWithValue("$sec", activeSecondsDelta);
        cmd.Parameters.AddWithValue("$peak", peakWpm);
        cmd.Parameters.AddWithValue("$avg", avgWpm > 0 ? avgWpm : 0);
        cmd.Parameters.AddWithValue("$samples", avgWpm > 0 ? 1 : 0);
        cmd.ExecuteNonQuery();
    }

    public void SaveTestResult(TestResult result)
    {
        using var conn = new SqliteConnection(_connectionString);
        conn.Open();

        using var cmd = conn.CreateCommand();
        cmd.CommandText = """
            INSERT INTO test_results (timestamp_utc, mode, content_type, net_wpm, raw_wpm, accuracy, consistency, total_chars, error_count, duration_seconds)
            VALUES ($ts, $mode, $ct, $net, $raw, $acc, $con, $chars, $err, $dur);
            """;
        cmd.Parameters.AddWithValue("$ts", result.TimestampUtc.ToString("O"));
        cmd.Parameters.AddWithValue("$mode", result.Mode.ToString());
        cmd.Parameters.AddWithValue("$ct", result.ContentType.ToString());
        cmd.Parameters.AddWithValue("$net", result.NetWpm);
        cmd.Parameters.AddWithValue("$raw", result.RawWpm);
        cmd.Parameters.AddWithValue("$acc", result.AccuracyPercent);
        cmd.Parameters.AddWithValue("$con", result.ConsistencyPercent);
        cmd.Parameters.AddWithValue("$chars", result.TotalChars);
        cmd.Parameters.AddWithValue("$err", result.ErrorCount);
        cmd.Parameters.AddWithValue("$dur", result.DurationSeconds);
        cmd.ExecuteNonQuery();

        foreach (var wk in result.WeakKeys)
        {
            using var wkCmd = conn.CreateCommand();
            wkCmd.CommandText = """
                INSERT INTO weak_keys (key_char, attempts, errors)
                VALUES ($k, $att, $err)
                ON CONFLICT(key_char) DO UPDATE SET
                    attempts = attempts + $att,
                    errors = errors + $err;
                """;
            wkCmd.Parameters.AddWithValue("$k", wk.Key.ToString());
            wkCmd.Parameters.AddWithValue("$att", wk.Attempts);
            wkCmd.Parameters.AddWithValue("$err", wk.Errors);
            wkCmd.ExecuteNonQuery();
        }
    }
}
