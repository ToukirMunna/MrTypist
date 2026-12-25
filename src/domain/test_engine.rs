use super::models::{TestContentType, TestMode, TestResult, WeakKeyStat};
use super::word_bank::WordBank;
use chrono::Utc;
use std::collections::HashMap;
use std::time::Instant;

pub struct TypingTestEngine {
    clock: Box<dyn Fn() -> f64 + Send>,
    target_chars: Vec<char>,
    typed_chars: Vec<char>,
    key_stats: HashMap<char, (i32, i32)>,
    per_second_raw_wpm: Vec<f64>,
    start_time: f64,
    last_recorded_second: i32,
    chars_at_last_second: i32,
    total_keystrokes: i32,
    total_errors: i32,
    pub mode: TestMode,
    pub content_type: TestContentType,
    pub is_started: bool,
    pub is_finished: bool,
    pub last_result: Option<TestResult>,
}

impl Default for TypingTestEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl TypingTestEngine {
    pub fn new() -> Self {
        let start = Instant::now();
        Self::with_clock(move || start.elapsed().as_secs_f64())
    }

    pub fn with_clock<F: Fn() -> f64 + Send + 'static>(clock: F) -> Self {
        Self {
            clock: Box::new(clock),
            target_chars: Vec::new(),
            typed_chars: Vec::new(),
            key_stats: HashMap::new(),
            per_second_raw_wpm: Vec::new(),
            start_time: 0.0,
            last_recorded_second: 0,
            chars_at_last_second: 0,
            total_keystrokes: 0,
            total_errors: 0,
            mode: TestMode::Time30,
            content_type: TestContentType::Words,
            is_started: false,
            is_finished: false,
            last_result: None,
        }
    }

    pub fn target_chars(&self) -> &[char] {
        &self.target_chars
    }

    pub fn typed_chars(&self) -> &[char] {
        &self.typed_chars
    }

    pub fn time_limit_seconds(&self) -> Option<u32> {
        self.mode.time_limit_seconds()
    }

    pub fn start(&mut self, mode: TestMode, content_type: TestContentType, custom_text: Option<&str>) {
        self.mode = mode;
        self.content_type = content_type;

        let text = match custom_text.map(str::trim).filter(|s| !s.is_empty()) {
            Some(s) => s.to_string(),
            None => WordBank::generate(content_type, mode.target_word_count()),
        };

        self.target_chars = text.chars().collect();
        self.typed_chars.clear();
        self.key_stats.clear();
        self.per_second_raw_wpm.clear();
        self.start_time = 0.0;
        self.last_recorded_second = 0;
        self.chars_at_last_second = 0;
        self.total_keystrokes = 0;
        self.total_errors = 0;
        self.is_started = false;
        self.is_finished = false;
        self.last_result = None;
    }

    pub fn start_weak_keys(&mut self, mode: TestMode, weak_chars: &[char]) {
        let text = WordBank::generate_weak_keys(weak_chars, mode.target_word_count());
        self.start(mode, TestContentType::WeakKeys, Some(&text));
    }

    pub fn start_words_with_options(
        &mut self,
        mode: TestMode,
        include_punctuation: bool,
        include_numbers: bool,
    ) {
        let text = WordBank::generate_words_with_options(
            mode.target_word_count(),
            include_punctuation,
            include_numbers,
        );
        self.start(mode, TestContentType::Words, Some(&text));
    }

    pub fn type_char(&mut self, ch: char) {
        if self.is_finished || self.typed_chars.len() >= self.target_chars.len() {
            return;
        }
        let now = (self.clock)();
        if !self.is_started {
            self.is_started = true;
            self.start_time = now;
        }
        self.capture_per_second_buckets(now);

        let expected = self.target_chars[self.typed_chars.len()];
        let correct = ch == expected;

        self.typed_chars.push(ch);
        self.total_keystrokes += 1;
        if !correct {
            self.total_errors += 1;
        }

        let entry = self.key_stats.entry(expected).or_insert((0, 0));
        entry.0 += 1;
        if !correct {
            entry.1 += 1;
        }

        if self.typed_chars.len() >= self.target_chars.len() {
            self.finish(now);
        }
    }

    pub fn backspace(&mut self) {
        if self.is_finished || !self.is_started || self.typed_chars.is_empty() {
            return;
        }
        self.typed_chars.pop();
    }

    pub fn tick(&mut self) {
        if !self.is_started || self.is_finished {
            return;
        }
        let now = (self.clock)();
        self.capture_per_second_buckets(now);

        if let Some(limit) = self.time_limit_seconds() {
            if now - self.start_time >= limit as f64 {
                self.finish(self.start_time + limit as f64);
            }
        }
    }

    pub fn elapsed_seconds(&self) -> f64 {
        if self.is_started {
            ((self.clock)() - self.start_time).max(0.0)
        } else {
            0.0
        }
    }

    pub fn remaining_seconds(&self) -> f64 {
        self.time_limit_seconds()
            .map_or(0.0, |limit| (limit as f64 - self.elapsed_seconds()).max(0.0))
    }

    pub fn get_live_metrics(&self) -> (f64, f64, f64) {
        if !self.is_started {
            return (0.0, 0.0, 100.0);
        }
        let elapsed = self.elapsed_seconds().max(0.5);
        let correct = self.count_correct_chars();
        let raw_wpm = (self.total_keystrokes as f64 / 5.0) / (elapsed / 60.0);
        let net_wpm = (correct as f64 / 5.0) / (elapsed / 60.0);
        let accuracy = if self.total_keystrokes > 0 {
            (((self.total_keystrokes - self.total_errors) as f64 * 100.0) / self.total_keystrokes as f64)
                .clamp(0.0, 100.0)
        } else {
            100.0
        };
        (net_wpm, raw_wpm, accuracy)
    }

    fn finish(&mut self, end_time: f64) {
        self.is_finished = true;
        let duration = (end_time - self.start_time).max(0.5);
        self.capture_final_bucket(duration);

        let correct = self.count_correct_chars();
        let raw_wpm = (self.total_keystrokes as f64 / 5.0) / (duration / 60.0);
        let net_wpm = (correct as f64 / 5.0) / (duration / 60.0);
        let accuracy = if self.total_keystrokes > 0 {
            (((self.total_keystrokes - self.total_errors) as f64 * 100.0) / self.total_keystrokes as f64)
                .clamp(0.0, 100.0)
        } else {
            100.0
        };
        let consistency = calculate_consistency(&self.per_second_raw_wpm);

        let mut weak_keys: Vec<WeakKeyStat> = self
            .key_stats
            .iter()
            .filter(|(_, (_, errs))| *errs > 0)
            .map(|(&key, &(attempts, errors))| WeakKeyStat {
                key,
                attempts,
                errors,
                error_rate_percent: (errors as f64 * 100.0) / attempts.max(1) as f64,
            })
            .collect();
        weak_keys.sort_by(|a, b| {
            b.error_rate_percent
                .partial_cmp(&a.error_rate_percent)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.errors.cmp(&a.errors))
        });
        weak_keys.truncate(8);

        self.last_result = Some(TestResult {
            timestamp_utc: Utc::now(),
            mode: self.mode,
            content_type: self.content_type,
            net_wpm,
            raw_wpm,
            accuracy_percent: accuracy,
            consistency_percent: consistency,
            total_chars: self.typed_chars.len() as i32,
            error_count: self.total_errors,
            duration_seconds: duration,
            per_second_wpm: self.per_second_raw_wpm.clone(),
            weak_keys,
        });
    }

    fn count_correct_chars(&self) -> usize {
        self.typed_chars
            .iter()
            .zip(self.target_chars.iter())
            .filter(|(a, b)| a == b)
            .count()
    }

    fn capture_per_second_buckets(&mut self, now: f64) {
        let current_sec = (now - self.start_time).floor() as i32;
        while self.last_recorded_second < current_sec {
            let chars_in_sec = self.total_keystrokes - self.chars_at_last_second;
            self.per_second_raw_wpm.push((chars_in_sec as f64 / 5.0) * 60.0);
            self.chars_at_last_second = self.total_keystrokes;
            self.last_recorded_second += 1;
        }
    }

    fn capture_final_bucket(&mut self, duration: f64) {
        let remaining = self.total_keystrokes - self.chars_at_last_second;
        if remaining > 0 || self.per_second_raw_wpm.is_empty() {
            let frac = (duration - self.last_recorded_second as f64).max(0.25);
            self.per_second_raw_wpm.push((remaining as f64 / 5.0) / (frac / 60.0));
        }
    }
}

fn calculate_consistency(series: &[f64]) -> f64 {
    if series.len() < 2 {
        return 100.0;
    }
    let mean = series.iter().sum::<f64>() / series.len() as f64;
    if mean <= 0.1 {
        return 100.0;
    }
    let variance = series.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / series.len() as f64;
    let cv = (variance.sqrt() / mean) * 100.0;
    (100.0 - cv).clamp(0.0, 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn make_engine() -> (TypingTestEngine, Arc<Mutex<f64>>) {
        let clock = Arc::new(Mutex::new(0.0));
        let c = Arc::clone(&clock);
        (TypingTestEngine::with_clock(move || *c.lock().unwrap()), clock)
    }

    #[test]
    fn word_test_completes_with_perfect_accuracy_when_typed_exactly() {
        let (mut engine, clock) = make_engine();
        *clock.lock().unwrap() = 100.0;
        engine.start(TestMode::Words10, TestContentType::Words, Some("hello world"));

        for c in "hello world".chars() {
            engine.type_char(c);
            *clock.lock().unwrap() += 0.15;
        }
        assert!(engine.is_finished);
        let res = engine.last_result.as_ref().unwrap();
        assert!((res.accuracy_percent - 100.0).abs() < 0.05);
        assert_eq!(res.error_count, 0);
        assert!(res.net_wpm > 40.0);
    }

    #[test]
    fn typing_errors_reduce_net_wpm_and_record_weak_keys() {
        let (mut engine, clock) = make_engine();
        engine.start(TestMode::Words10, TestContentType::Words, Some("abc"));

        engine.type_char('x');
        *clock.lock().unwrap() += 0.2;
        engine.type_char('b');
        *clock.lock().unwrap() += 0.2;
        engine.type_char('c');

        assert!(engine.is_finished);
        let res = engine.last_result.as_ref().unwrap();
        assert_eq!(res.error_count, 1);
        assert!(res.net_wpm < res.raw_wpm);
        assert!(res.weak_keys.iter().any(|w| w.key == 'a' && w.errors == 1));
    }

    #[test]
    fn timed_test_finishes_when_time_limit_reached() {
        let (mut engine, clock) = make_engine();
        engine.start(
            TestMode::Time15,
            TestContentType::Words,
            Some("some long enough text for fifteen seconds test"),
        );
        engine.type_char('s');
        *clock.lock().unwrap() = 15.1;
        engine.tick();

        assert!(engine.is_finished);
        let res = engine.last_result.as_ref().unwrap();
        assert!((res.duration_seconds - 15.0).abs() < 0.05);
    }
}
