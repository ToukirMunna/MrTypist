use super::models::{KeyCategory, TypingStats};
use std::collections::VecDeque;
use std::time::Instant;

const WINDOW_SECONDS: f64 = 4.0;
const IDLE_THRESHOLD_SECONDS: f64 = 3.0;
const STOP_DECAY_DELAY_SECONDS: f64 = 1.5;
const MIN_KEYS_FOR_LIVE: usize = 3;
const MIN_KEYS_FOR_PEAK: usize = 5;

pub struct TypingTracker {
    recent_timestamps: VecDeque<f64>,
    clock: Box<dyn Fn() -> f64 + Send>,
    smoothed_wpm: f64,
    peak_wpm: f64,
    forward_keys: i32,
    backspace_keys: i32,
    letters: i32,
    digits: i32,
    punctuation: i32,
    whitespace: i32,
    active_seconds: f64,
    inter_key_sum_seconds: f64,
    inter_key_samples: i32,
    last_key_timestamp: Option<f64>,
    current_burst_keys: i32,
    completed_bursts: i32,
    completed_burst_key_sum: i32,
    longest_burst_keys: i32,
    pause_count: i32,
    shortcut_count: i32,
    idle_threshold_seconds: f64,
}

impl Default for TypingTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl TypingTracker {
    pub fn new() -> Self {
        let start = Instant::now();
        Self::with_clock(move || start.elapsed().as_secs_f64())
    }

    pub fn with_clock<F: Fn() -> f64 + Send + 'static>(clock: F) -> Self {
        Self {
            recent_timestamps: VecDeque::new(),
            clock: Box::new(clock),
            smoothed_wpm: 0.0,
            peak_wpm: 0.0,
            forward_keys: 0,
            backspace_keys: 0,
            letters: 0,
            digits: 0,
            punctuation: 0,
            whitespace: 0,
            active_seconds: 0.0,
            inter_key_sum_seconds: 0.0,
            inter_key_samples: 0,
            last_key_timestamp: None,
            current_burst_keys: 0,
            completed_bursts: 0,
            completed_burst_key_sum: 0,
            longest_burst_keys: 0,
            pause_count: 0,
            shortcut_count: 0,
            idle_threshold_seconds: IDLE_THRESHOLD_SECONDS,
        }
    }

    pub fn set_idle_threshold_seconds(&mut self, seconds: f64) {
        self.idle_threshold_seconds = seconds.clamp(1.0, 60.0);
    }

    pub fn record_shortcut(&mut self) {
        self.shortcut_count += 1;
    }

    pub fn record_keystroke(&mut self, category: KeyCategory) {
        let now = (self.clock)();
        match category {
            KeyCategory::Backspace => {
                self.backspace_keys += 1;
            }
            _ => {
                self.recent_timestamps.push_back(now);
                self.forward_keys += 1;
                match category {
                    KeyCategory::Letter => self.letters += 1,
                    KeyCategory::Digit => self.digits += 1,
                    KeyCategory::Punctuation => self.punctuation += 1,
                    KeyCategory::Whitespace => self.whitespace += 1,
                    KeyCategory::Backspace => {}
                }
            }
        }

        if let Some(last) = self.last_key_timestamp {
            let delta = now - last;
            if delta > 0.0 && delta <= self.idle_threshold_seconds {
                self.active_seconds += delta;
                self.inter_key_sum_seconds += delta;
                self.inter_key_samples += 1;
            }

            if delta > STOP_DECAY_DELAY_SECONDS {
                if self.current_burst_keys > 0 {
                    self.completed_bursts += 1;
                    self.completed_burst_key_sum += self.current_burst_keys;
                }
                self.current_burst_keys = 1;
                if delta <= 30.0 {
                    self.pause_count += 1;
                }
            } else {
                self.current_burst_keys += 1;
            }
        } else {
            self.current_burst_keys = 1;
        }

        if self.current_burst_keys > self.longest_burst_keys {
            self.longest_burst_keys = self.current_burst_keys;
        }
        self.last_key_timestamp = Some(now);
    }

    pub fn get_stats(&mut self) -> TypingStats {
        let now = (self.clock)();
        while let Some(&front) = self.recent_timestamps.front() {
            if now - front > WINDOW_SECONDS {
                self.recent_timestamps.pop_front();
            } else {
                break;
            }
        }

        let mut raw_wpm = 0.0;
        let mut live_cpm = 0;
        let time_since_last = self.last_key_timestamp.map_or(f64::MAX, |t| now - t);
        let is_typing = !self.recent_timestamps.is_empty() && time_since_last <= STOP_DECAY_DELAY_SECONDS;

        if self.recent_timestamps.len() >= MIN_KEYS_FOR_LIVE && time_since_last <= STOP_DECAY_DELAY_SECONDS {
            let oldest = *self.recent_timestamps.front().unwrap();
            let span = (now - oldest + 0.35).clamp(1.2, WINDOW_SECONDS);
            let count = self.recent_timestamps.len() as f64;
            live_cpm = (count / (span / 60.0)).round() as i32;
            raw_wpm = (count / 5.0) / (span / 60.0);

            if self.recent_timestamps.len() >= MIN_KEYS_FOR_PEAK && raw_wpm > self.peak_wpm {
                self.peak_wpm = raw_wpm;
            }
        }

        let alpha = if raw_wpm == 0.0 { 0.45 } else { 0.35 };
        self.smoothed_wpm += (raw_wpm - self.smoothed_wpm) * alpha;
        if self.smoothed_wpm < 0.5 && raw_wpm == 0.0 {
            self.smoothed_wpm = 0.0;
        }

        let avg_wpm = if self.active_seconds >= 1.0 && self.forward_keys >= 5 {
            (self.forward_keys as f64 / 5.0) / (self.active_seconds / 60.0)
        } else {
            0.0
        };

        let total_keys = self.forward_keys + self.backspace_keys;
        let backspace_ratio = if total_keys > 0 {
            (self.backspace_keys as f64 * 100.0) / total_keys as f64
        } else {
            0.0
        };
        let avg_inter_key_ms = if self.inter_key_samples > 0 {
            (self.inter_key_sum_seconds / self.inter_key_samples as f64) * 1000.0
        } else {
            0.0
        };

        let total_bursts = self.completed_bursts + i32::from(self.current_burst_keys > 0);
        let avg_burst_keys = if total_bursts > 0 {
            (self.completed_burst_key_sum + self.current_burst_keys) as f64 / total_bursts as f64
        } else {
            0.0
        };

        TypingStats {
            live_wpm: self.smoothed_wpm,
            peak_wpm: self.peak_wpm,
            avg_wpm,
            live_cpm,
            total_keys,
            backspace_count: self.backspace_keys,
            backspace_ratio,
            avg_inter_key_ms,
            active_seconds: self.active_seconds,
            is_typing,
            letters_count: self.letters,
            digits_count: self.digits,
            punctuation_count: self.punctuation,
            whitespace_count: self.whitespace,
            avg_burst_keys,
            longest_burst_keys: self.longest_burst_keys,
            pause_count: self.pause_count,
            shortcut_count: self.shortcut_count,
        }
    }

    pub fn reset(&mut self) {
        self.recent_timestamps.clear();
        self.smoothed_wpm = 0.0;
        self.peak_wpm = 0.0;
        self.forward_keys = 0;
        self.backspace_keys = 0;
        self.letters = 0;
        self.digits = 0;
        self.punctuation = 0;
        self.whitespace = 0;
        self.active_seconds = 0.0;
        self.inter_key_sum_seconds = 0.0;
        self.inter_key_samples = 0;
        self.last_key_timestamp = None;
        self.current_burst_keys = 0;
        self.completed_bursts = 0;
        self.completed_burst_key_sum = 0;
        self.longest_burst_keys = 0;
        self.pause_count = 0;
        self.shortcut_count = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    fn make_tracker() -> (TypingTracker, Arc<Mutex<f64>>) {
        let clock = Arc::new(Mutex::new(0.0));
        let c = Arc::clone(&clock);
        (TypingTracker::with_clock(move || *c.lock().unwrap()), clock)
    }

    #[test]
    fn live_wpm_stays_zero_on_fewer_than_three_keys() {
        let (mut tracker, clock) = make_tracker();
        *clock.lock().unwrap() = 10.0;
        tracker.record_keystroke(KeyCategory::Letter);
        *clock.lock().unwrap() += 0.15;
        tracker.record_keystroke(KeyCategory::Letter);

        let stats = tracker.get_stats();
        assert_eq!(stats.live_wpm, 0.0);
        assert_eq!(stats.total_keys, 2);
    }

    #[test]
    fn live_wpm_ramps_up_after_three_keys_and_updates_peak_at_five() {
        let (mut tracker, clock) = make_tracker();
        for _ in 0..6 {
            tracker.record_keystroke(KeyCategory::Letter);
            *clock.lock().unwrap() += 0.15;
        }
        let stats = tracker.get_stats();
        assert!(stats.live_wpm > 0.0);
        assert!(stats.peak_wpm > 0.0);
        assert!(stats.is_typing);
        assert_eq!(stats.letters_count, 6);
    }

    #[test]
    fn live_wpm_decays_to_zero_after_stop_delay() {
        let (mut tracker, clock) = make_tracker();
        for _ in 0..6 {
            tracker.record_keystroke(KeyCategory::Letter);
            *clock.lock().unwrap() += 0.12;
        }
        assert!(tracker.get_stats().live_wpm > 0.0);

        *clock.lock().unwrap() += 2.0;
        for _ in 0..15 {
            *clock.lock().unwrap() += 0.1;
            tracker.get_stats();
        }
        let settled = tracker.get_stats();
        assert!(!settled.is_typing);
        assert_eq!(settled.live_wpm, 0.0);
    }

    #[test]
    fn backspace_ratio_and_inter_key_cadence_are_tracked_accurately() {
        let (mut tracker, clock) = make_tracker();
        tracker.record_keystroke(KeyCategory::Letter);
        *clock.lock().unwrap() += 0.2;
        tracker.record_keystroke(KeyCategory::Letter);
        *clock.lock().unwrap() += 0.2;
        tracker.record_keystroke(KeyCategory::Backspace);
        *clock.lock().unwrap() += 0.2;
        tracker.record_keystroke(KeyCategory::Whitespace);

        let stats = tracker.get_stats();
        assert_eq!(stats.total_keys, 4);
        assert_eq!(stats.backspace_count, 1);
        assert!((stats.backspace_ratio - 25.0).abs() < 0.05);
        assert!((stats.avg_inter_key_ms - 200.0).abs() < 0.05);
        assert_eq!(stats.longest_burst_keys, 4);
    }

    #[test]
    fn bursts_and_pauses_are_tracked_across_idle_gaps() {
        let (mut tracker, clock) = make_tracker();
        for _ in 0..5 {
            tracker.record_keystroke(KeyCategory::Letter);
            *clock.lock().unwrap() += 0.1;
        }
        *clock.lock().unwrap() += 2.0;
        for _ in 0..3 {
            tracker.record_keystroke(KeyCategory::Letter);
            *clock.lock().unwrap() += 0.1;
        }
        let stats = tracker.get_stats();
        assert_eq!(stats.pause_count, 1);
        assert_eq!(stats.longest_burst_keys, 5);
        assert!((stats.avg_burst_keys - 4.0).abs() < 0.05);
    }
}
