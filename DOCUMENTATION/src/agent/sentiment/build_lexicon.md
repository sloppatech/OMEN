## build_lexicon

**Syntax:**
```rs
fn build_lexicon() -> HashMap<&'static str, f32>
```

**Description:**
Constructs a sentiment lexicon mapping English words to their corresponding polarity scores. Entries are pre-tuned to approximate the `[-1, +1]` range, aligning with VADER reference values.

**Returns:**
A `HashMap` containing word-to-sentiment-score mappings, initialized with pre-tuned lexical entries for positive, neutral, and negative terms.

**Example:**
```rs
let lexicon = build_lexicon();
let score = lexicon.get("excellent").copied().unwrap_or(0.0);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SentimentScore](SentimentScore.md)
- [SentimentScorer](SentimentScorer.md)
- [new](new.md)
- [score](score.md)
- [tokenize](tokenize.md)
- [build_boosters](build_boosters.md)
- [test_strongly_positive](test_strongly_positive.md)
- [test_critical](test_critical.md)
<!-- OMEN:SEE_ALSO:END -->
