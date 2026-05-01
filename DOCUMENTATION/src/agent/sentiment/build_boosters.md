## build_boosters

**Syntax:**
```rs
fn build_boosters() -> HashMap<&'static str, f32>
```

**Description:**
Constructs a dictionary of sentiment intensity modifiers. Each entry maps an adverb to a floating-point multiplier used to scale sentiment scores.

**Returns:**
A `HashMap` containing word-to-multiplier pairs, initialized with predefined intensity values ranging from 0.65 (weakening) to 1.35 (strengthening).

**Example:**
```rs
let boosters = build_boosters();
let multiplier = boosters.get("extremely").copied().unwrap_or(1.0);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SentimentScore](SentimentScore.md)
- [SentimentScorer](SentimentScorer.md)
- [new](new.md)
- [score](score.md)
- [tokenize](tokenize.md)
- [build_lexicon](build_lexicon.md)
- [test_strongly_positive](test_strongly_positive.md)
- [test_critical](test_critical.md)
<!-- OMEN:SEE_ALSO:END -->
