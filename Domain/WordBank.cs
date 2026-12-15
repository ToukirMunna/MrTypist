namespace MrTypist.Domain;

public static class WordBank
{
    private static readonly string[] CommonWords =
    [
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
        "clear", "quick", "focus", "flow", "speed", "clean", "track", "learn", "craft", "sharp"
    ];

    private static readonly string[] Quotes =
    [
        "Simplicity is about subtracting the obvious and adding the meaningful.",
        "Programs must be written for people to read, and only incidentally for machines to execute.",
        "First, solve the problem. Then, write the code.",
        "Smooth is fast, and accuracy always beats raw speed over time.",
        "Discipline is choosing between what you want now and what you want most.",
        "Clean code always looks like it was written by someone who cares.",
        "Small daily improvements over time lead to remarkable results.",
        "Focus on rhythm first; speed naturally follows consistency."
    ];

    private static readonly string[] CodeSnippets =
    [
        "public static double CalcWpm(int chars, double seconds) => (chars / 5.0) / (seconds / 60.0);",
        "var active = items.Where(x => x.IsReady && x.Count > 0).Select(x => x.Name).ToList();",
        "if (response.IsSuccessStatusCode) { return await response.Content.ReadAsStringAsync(); }",
        "const debounce = (fn, ms) => { let t; return (...args) => { clearTimeout(t); t = setTimeout(() => fn(...args), ms); }; };",
        "def binary_search(arr, target): lo, hi = 0, len(arr) - 1; return lo if lo <= hi else -1",
        "for (int i = 0; i < buffer.Length; i++) { sum += buffer[i] * weight[i]; }"
    ];

    public static string Generate(TestContentType type, int wordCount, Random? rng = null)
    {
        rng ??= Random.Shared;

        if (type == TestContentType.Quotes)
        {
            var parts = new List<string>();
            while (parts.Sum(p => p.Split(' ').Length) < wordCount)
            {
                parts.Add(Quotes[rng.Next(Quotes.Length)]);
            }
            return string.Join(" ", parts);
        }

        if (type == TestContentType.Code)
        {
            var parts = new List<string>();
            while (parts.Sum(p => p.Split(' ').Length) < wordCount)
            {
                parts.Add(CodeSnippets[rng.Next(CodeSnippets.Length)]);
            }
            return string.Join(" ", parts);
        }

        var words = new string[wordCount];
        for (int i = 0; i < wordCount; i++)
        {
            words[i] = CommonWords[rng.Next(CommonWords.Length)];
        }
        return string.Join(" ", words);
    }
}
