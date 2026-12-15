using Microsoft.Data.Sqlite;
using MrTypist.Domain;

namespace MrTypist.Services;

public sealed partial class StorageService
{
    public List<DailyStat> GetRecentDailyStats(int days = 30)
    {
        var list = new List<DailyStat>();
        using var conn = new SqliteConnection(_connectionString);
        conn.Open();

        using var cmd = conn.CreateCommand();
        cmd.CommandText = """
            SELECT date, total_keys, backspace_keys, active_seconds, peak_wpm,
                   CASE WHEN avg_wpm_samples > 0 THEN avg_wpm_sum / avg_wpm_samples ELSE 0 END,
                   letters_keys, digits_keys, punct_keys, whitespace_keys,
                   CASE WHEN cadence_samples > 0 THEN cadence_sum_ms / cadence_samples ELSE 0 END
            FROM daily_stats
            ORDER BY date DESC
            LIMIT $limit;
            """;
        cmd.Parameters.AddWithValue("$limit", days);

        using var reader = cmd.ExecuteReader();
        while (reader.Read())
        {
            list.Add(new DailyStat(
                reader.GetString(0), reader.GetInt32(1), reader.GetInt32(2),
                reader.GetDouble(3), reader.GetDouble(4), reader.GetDouble(5),
                reader.GetInt32(6), reader.GetInt32(7), reader.GetInt32(8),
                reader.GetInt32(9), reader.GetDouble(10)));
        }
        list.Reverse();
        return list;
    }

    public List<HourlyStat> GetHourlyStats()
    {
        var map = new Dictionary<int, HourlyStat>();
        using var conn = new SqliteConnection(_connectionString);
        conn.Open();

        using var cmd = conn.CreateCommand();
        cmd.CommandText = "SELECT hour, total_keys, active_seconds, peak_wpm FROM hourly_stats;";

        using var reader = cmd.ExecuteReader();
        while (reader.Read())
        {
            int h = reader.GetInt32(0);
            map[h] = new HourlyStat(h, reader.GetInt32(1), reader.GetDouble(2), reader.GetDouble(3));
        }

        var result = new List<HourlyStat>(24);
        for (int h = 0; h < 24; h++)
        {
            result.Add(map.TryGetValue(h, out var stat) ? stat : new HourlyStat(h, 0, 0, 0));
        }
        return result;
    }

    public List<AppUsageStat> GetAppStats(int limit = 10)
    {
        var list = new List<AppUsageStat>();
        using var conn = new SqliteConnection(_connectionString);
        conn.Open();

        using var cmd = conn.CreateCommand();
        cmd.CommandText = """
            SELECT app_name, total_keys, active_seconds, peak_wpm,
                   CASE WHEN avg_wpm_samples > 0 THEN avg_wpm_sum / avg_wpm_samples ELSE 0 END
            FROM app_stats
            ORDER BY total_keys DESC
            LIMIT $limit;
            """;
        cmd.Parameters.AddWithValue("$limit", limit);

        using var reader = cmd.ExecuteReader();
        while (reader.Read())
        {
            list.Add(new AppUsageStat(reader.GetString(0), reader.GetInt32(1), reader.GetDouble(2), reader.GetDouble(3), reader.GetDouble(4)));
        }
        return list;
    }

    public List<WeakKeyStat> GetTopWeakKeys(int limit = 8)
    {
        var list = new List<WeakKeyStat>();
        using var conn = new SqliteConnection(_connectionString);
        conn.Open();

        using var cmd = conn.CreateCommand();
        cmd.CommandText = """
            SELECT key_char, attempts, errors
            FROM weak_keys
            WHERE errors > 0
            ORDER BY (CAST(errors AS REAL) / MAX(1, attempts)) DESC, errors DESC
            LIMIT $limit;
            """;
        cmd.Parameters.AddWithValue("$limit", limit);

        using var reader = cmd.ExecuteReader();
        while (reader.Read())
        {
            string s = reader.GetString(0);
            if (s.Length == 0) continue;
            int att = reader.GetInt32(1);
            int err = reader.GetInt32(2);
            list.Add(new WeakKeyStat(s[0], att, err, (err * 100.0) / Math.Max(1, att)));
        }
        return list;
    }

    public List<TestResult> GetRecentTests(int limit = 20)
    {
        var list = new List<TestResult>();
        using var conn = new SqliteConnection(_connectionString);
        conn.Open();

        using var cmd = conn.CreateCommand();
        cmd.CommandText = """
            SELECT timestamp_utc, mode, content_type, net_wpm, raw_wpm, accuracy, consistency, total_chars, error_count, duration_seconds
            FROM test_results
            ORDER BY id DESC
            LIMIT $limit;
            """;
        cmd.Parameters.AddWithValue("$limit", limit);

        using var reader = cmd.ExecuteReader();
        while (reader.Read())
        {
            Enum.TryParse<TestMode>(reader.GetString(1), out var mode);
            Enum.TryParse<TestContentType>(reader.GetString(2), out var ct);
            list.Add(new TestResult(
                DateTime.Parse(reader.GetString(0)).ToUniversalTime(),
                mode, ct, reader.GetDouble(3), reader.GetDouble(4), reader.GetDouble(5),
                reader.GetDouble(6), reader.GetInt32(7), reader.GetInt32(8), reader.GetDouble(9),
                Array.Empty<double>(), Array.Empty<WeakKeyStat>()));
        }
        return list;
    }
}
