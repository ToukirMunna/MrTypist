use super::models::TestContentType;
use std::time::{SystemTime, UNIX_EPOCH};

const COMMON_WORDS: &[&str] = &[
    "the", "be", "to", "of", "and", "a", "in", "that", "have", "it",
    "for", "not", "on", "with", "he", "as", "you", "do", "at", "this",
    "but", "his", "by", "from", "they", "we", "say", "her", "she", "or",
    "an", "will", "my", "one", "all", "would", "there", "their", "what", "so",
    "up", "out", "if", "about", "who", "get", "which", "go", "me", "when",
    "make", "can", "like", "time", "no", "just", "him", "know", "take", "people",
    "into", "year", "your", "good", "some", "could", "them", "see", "other", "than",
    "then", "now", "look", "only", "come", "its", "over", "think", "also", "back",
    "after", "use", "two", "how", "our", "work", "first", "well", "way", "even",
    "new", "want", "because", "any", "these", "give", "day", "most", "us", "great",
    "small", "between", "under", "never", "world", "still", "write", "while", "house", "place",
    "sound", "light", "right", "might", "point", "group", "large", "often", "every", "build",
    "clear", "quick", "focus", "flow", "speed", "clean", "track", "learn", "craft", "sharp",
];

const DRILL_WORDS: &[&str] = &[
    "above", "across", "active", "adjust", "always", "around", "author", "balance", "beyond", "branch",
    "bridge", "bright", "bronze", "budget", "butter", "carbon", "castle", "change", "charge", "circle",
    "clever", "column", "common", "complex", "config", "copper", "create", "cursor", "custom", "decode",
    "depend", "design", "detail", "device", "divide", "double", "drawer", "driven", "editor", "effect",
    "engine", "enough", "escape", "exact", "except", "excite", "expand", "expect", "expert", "export",
    "fabric", "factor", "filter", "finger", "flight", "follow", "format", "freeze", "future", "galaxy",
    "gather", "gentle", "global", "golden", "growth", "harbor", "hazard", "height", "impact", "inject",
    "inside", "invert", "jacket", "jigsaw", "jitter", "jockey", "joyful", "jungle", "kernel", "keypad",
    "knight", "launch", "layers", "legacy", "length", "liquid", "locker", "luxury", "magnet", "margin",
    "market", "matrix", "member", "memory", "method", "metric", "middle", "minute", "mirror", "modern",
    "module", "moment", "motion", "moving", "native", "nature", "nearby", "needle", "nested", "normal",
    "notice", "number", "object", "office", "offset", "opaque", "option", "orange", "origin", "output",
    "oxygen", "packet", "panels", "parent", "parsed", "path", "pattern", "pencil", "perfect", "period",
    "permit", "phrase", "pixels", "planet", "plasma", "player", "pocket", "polish", "portal", "powder",
    "prefix", "pretty", "prism", "profit", "prompt", "proper", "puzzle", "python", "quartz", "quench",
    "quiver", "quota", "quoted", "random", "reader", "record", "reduce", "refine", "reflex", "render",
    "repeat", "report", "rescue", "result", "return", "rhythm", "ribbon", "rocket", "rotate", "router",
    "safety", "sample", "schema", "screen", "scroll", "search", "second", "secure", "select", "sensor",
    "series", "server", "shadow", "shield", "signal", "silver", "simple", "single", "sketch", "smooth",
    "socket", "source", "sphere", "spiral", "splash", "spring", "square", "stable", "static", "steady",
    "stream", "strict", "string", "stroke", "studio", "submit", "suffix", "switch", "symbol", "syntax",
    "system", "tablet", "target", "thread", "ticket", "toggle", "topics", "toward", "travel", "typing",
    "unique", "unlock", "update", "upload", "useful", "valley", "values", "vector", "velvet", "verify",
    "vertex", "visual", "volume", "voyage", "wallet", "warmth", "window", "winter", "wisdom", "wizard",
    "wonder", "worker", "worthy", "wrench", "writer", "yellow", "zephyr", "zigzag", "zipper", "zodiac",
];

const QUOTES: &[&str] = &[
    "Simplicity is about subtracting the obvious and adding the meaningful.",
    "Programs must be written for people to read, and only incidentally for machines to execute.",
    "First, solve the problem. Then, write the code.",
    "Smooth is fast, and accuracy always beats raw speed over time.",
    "Discipline is choosing between what you want now and what you want most.",
    "Clean code always looks like it was written by someone who cares.",
    "Small daily improvements over time lead to remarkable results.",
    "Focus on rhythm first; speed naturally follows consistency.",
];

const CODE_SNIPPETS: &[&str] = &[
    "public static double CalcWpm(int chars, double seconds) => (chars / 5.0) / (seconds / 60.0);",
    "var active = items.Where(x => x.IsReady && x.Count > 0).Select(x => x.Name).ToList();",
    "if (response.IsSuccessStatusCode) { return await response.Content.ReadAsStringAsync(); }",
    "const debounce = (fn, ms) => { let t; return (...args) => { clearTimeout(t); t = setTimeout(() => fn(...args), ms); }; };",
    "def binary_search(arr, target): lo, hi = 0, len(arr) - 1; return lo if lo <= hi else -1",
    "for (int i = 0; i < buffer.Length; i++) { sum += buffer[i] * weight[i]; }",
];

struct XorShift64(u64);

impl XorShift64 {
    fn from_clock() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        Self(nanos.max(1))
    }

    fn next_usize(&mut self, bound: usize) -> usize {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x.max(1);
        (x as usize) % bound.max(1)
    }
}

pub struct WordBank;

impl WordBank {
    pub fn generate(content_type: TestContentType, word_count: usize) -> String {
        let mut rng = XorShift64::from_clock();
        match content_type {
            TestContentType::Quotes => Self::join_until_words(QUOTES, word_count, &mut rng),
            TestContentType::Code => Self::join_until_words(CODE_SNIPPETS, word_count, &mut rng),
            TestContentType::Words | TestContentType::WeakKeys | TestContentType::Custom => {
                let mut words = Vec::with_capacity(word_count);
                for _ in 0..word_count {
                    words.push(COMMON_WORDS[rng.next_usize(COMMON_WORDS.len())]);
                }
                words.join(" ")
            }
        }
    }

    pub fn generate_words_with_options(
        word_count: usize,
        include_punctuation: bool,
        include_numbers: bool,
    ) -> String {
        let mut rng = XorShift64::from_clock();
        let puncts = [",", ".", ".", ";", "!", "?"];
        let mut words: Vec<String> = Vec::with_capacity(word_count);
        let mut capitalize_next = include_punctuation;

        for _ in 0..word_count {
            if include_numbers && rng.next_usize(10) == 0 {
                let len = 1 + rng.next_usize(4);
                let mut num = String::with_capacity(len);
                for _ in 0..len {
                    let d = (b'0' + (rng.next_usize(10) as u8)) as char;
                    num.push(d);
                }
                words.push(num);
                continue;
            }

            let raw = COMMON_WORDS[rng.next_usize(COMMON_WORDS.len())];
            let mut w = if capitalize_next {
                let mut chars = raw.chars();
                match chars.next() {
                    Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                    None => String::new(),
                }
            } else {
                raw.to_string()
            };
            capitalize_next = false;

            if include_punctuation && rng.next_usize(5) == 0 {
                let p = puncts[rng.next_usize(puncts.len())];
                w.push_str(p);
                if p == "." || p == "!" || p == "?" {
                    capitalize_next = true;
                }
            }
            words.push(w);
        }
        words.join(" ")
    }

    pub fn generate_weak_keys(weak_chars: &[char], word_count: usize) -> String {
        let targets: Vec<char> = weak_chars
            .iter()
            .copied()
            .filter(|c| !c.is_whitespace())
            .map(|c| c.to_ascii_lowercase())
            .collect();
        if targets.is_empty() {
            return Self::generate(TestContentType::Words, word_count);
        }

        let mut weighted: Vec<&str> = Vec::new();
        for &w in COMMON_WORDS.iter().chain(DRILL_WORDS.iter()) {
            let hits = w
                .chars()
                .filter(|ch| targets.contains(&ch.to_ascii_lowercase()))
                .count();
            if hits > 0 {
                // Repeat words with more target-character hits so practice stays focused.
                for _ in 0..hits.min(3) {
                    weighted.push(w);
                }
            }
        }

        if weighted.len() < 4 {
            return Self::generate(TestContentType::Words, word_count);
        }

        let mut rng = XorShift64::from_clock();
        let mut words = Vec::with_capacity(word_count);
        for _ in 0..word_count {
            words.push(weighted[rng.next_usize(weighted.len())]);
        }
        words.join(" ")
    }

    fn join_until_words(pool: &[&str], target_words: usize, rng: &mut XorShift64) -> String {
        let mut parts: Vec<&str> = Vec::new();
        let mut count = 0usize;
        while count < target_words {
            let pick = pool[rng.next_usize(pool.len())];
            count += pick.split(' ').count();
            parts.push(pick);
        }
        parts.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weak_key_generator_targets_requested_letters() {
        let text = WordBank::generate_weak_keys(&['z', 'q'], 25);
        let words: Vec<&str> = text.split_whitespace().collect();
        assert_eq!(words.len(), 25);
        assert!(words.iter().all(|w| w.contains('z') || w.contains('q')));
    }

    #[test]
    fn weak_key_generator_falls_back_when_empty() {
        let text = WordBank::generate_weak_keys(&[], 10);
        assert_eq!(text.split_whitespace().count(), 10);
    }

    #[test]
    fn words_with_options_generates_requested_count() {
        let text = WordBank::generate_words_with_options(40, true, true);
        assert_eq!(text.split_whitespace().count(), 40);
    }
}
