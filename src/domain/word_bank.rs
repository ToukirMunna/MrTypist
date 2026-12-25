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
            TestContentType::Words => {
                let mut words = Vec::with_capacity(word_count);
                for _ in 0..word_count {
                    words.push(COMMON_WORDS[rng.next_usize(COMMON_WORDS.len())]);
                }
                words.join(" ")
            }
        }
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
