use super::models::{DailyStat, StreakSummary};
use chrono::{Duration, NaiveDate};
use std::collections::BTreeSet;

pub fn calculate_streaks(daily_stats: &[DailyStat], today: NaiveDate) -> StreakSummary {
    let active_dates: BTreeSet<NaiveDate> = daily_stats
        .iter()
        .filter(|d| d.total_keys > 0)
        .filter_map(|d| NaiveDate::parse_from_str(&d.date, "%Y-%m-%d").ok())
        .collect();

    let mut current_streak = 0;
    let mut cursor = if active_dates.contains(&today) {
        today
    } else {
        today - Duration::days(1)
    };
    while active_dates.contains(&cursor) {
        current_streak += 1;
        cursor -= Duration::days(1);
    }

    let mut best_streak = 0;
    let mut run = 0;
    let mut prev: Option<NaiveDate> = None;
    for &dt in &active_dates {
        run = match prev {
            Some(p) if dt == p + Duration::days(1) => run + 1,
            _ => 1,
        };
        if run > best_streak {
            best_streak = run;
        }
        prev = Some(dt);
    }

    let week_start = today - Duration::days(6);
    let prev_week_start = today - Duration::days(13);
    let prev_week_end = today - Duration::days(7);

    let this_week: Vec<f64> = daily_stats
        .iter()
        .filter_map(|d| {
            let dt = NaiveDate::parse_from_str(&d.date, "%Y-%m-%d").ok()?;
            (dt >= week_start && dt <= today && d.avg_wpm > 0.0).then_some(d.avg_wpm)
        })
        .collect();

    let last_week: Vec<f64> = daily_stats
        .iter()
        .filter_map(|d| {
            let dt = NaiveDate::parse_from_str(&d.date, "%Y-%m-%d").ok()?;
            (dt >= prev_week_start && dt <= prev_week_end && d.avg_wpm > 0.0).then_some(d.avg_wpm)
        })
        .collect();

    let this_avg = if this_week.is_empty() {
        0.0
    } else {
        this_week.iter().sum::<f64>() / this_week.len() as f64
    };
    let last_avg = if last_week.is_empty() {
        0.0
    } else {
        last_week.iter().sum::<f64>() / last_week.len() as f64
    };
    let delta_pct = if last_avg > 0.5 {
        ((this_avg - last_avg) / last_avg) * 100.0
    } else {
        0.0
    };

    StreakSummary {
        current_streak_days: current_streak,
        best_streak_days: best_streak,
        this_week_avg_wpm: this_avg,
        last_week_avg_wpm: last_avg,
        week_delta_percent: delta_pct,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculate_streaks_computes_current_best_and_week_over_week() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 15).unwrap();
        let make = |date: &str, keys: i32, avg: f64| DailyStat {
            date: date.to_string(),
            total_keys: keys,
            avg_wpm: avg,
            ..Default::default()
        };
        let stats = vec![
            make("2026-12-06", 500, 50.0),
            make("2026-12-07", 500, 50.0),
            make("2026-12-13", 400, 60.0),
            make("2026-12-14", 600, 60.0),
            make("2026-12-15", 700, 60.0),
        ];

        let summary = calculate_streaks(&stats, today);
        assert_eq!(summary.current_streak_days, 3);
        assert_eq!(summary.best_streak_days, 3);
        assert!((summary.this_week_avg_wpm - 60.0).abs() < 0.05);
        assert!((summary.last_week_avg_wpm - 50.0).abs() < 0.05);
        assert!((summary.week_delta_percent - 20.0).abs() < 0.05);
    }
}
