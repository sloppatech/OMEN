## new

**Syntax:**
```rs
pub fn new() -> Self
```

**Description:**
Initializes a new instance of the sentiment analysis struct with default resources, including a compiled lexicon, sentiment boosters, and a predefined list of negation words.

**Returns:**
A newly constructed `Self` instance ready for sentiment evaluation.

**Example:**
```rs
let analyzer = Sentiment::new();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [build_lexicon](build_lexicon.md)
- [build_boosters](build_boosters.md)
- [SentimentScore](SentimentScore.md)
- [SentimentScorer](SentimentScorer.md)
- [score](score.md)
- [tokenize](tokenize.md)
- [test_strongly_positive](test_strongly_positive.md)
- [test_critical](test_critical.md)
<!-- OMEN:SEE_ALSO:END -->
