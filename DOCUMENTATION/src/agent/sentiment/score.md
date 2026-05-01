## score

**Syntax:**
```rs
pub fn score(&self, text: &str) -> SentimentScore
```

**Description:**
Analyzes the sentiment of a given text string by evaluating tokenized words against a lexicon, applying contextual boosts and negations, and computing normalized sentiment scores.

**Parameters:**
- `text` — The input string to analyze for sentiment.

**Returns:**
A `SentimentScore` struct containing the compound score, positive/negative/neutral proportions, and the top five contributing positive and negative terms.

**Example:**
```rs
let analyzer = SentimentAnalyzer::new();
let result = analyzer.score("This movie was absolutely fantastic and not boring at all!");
println!("Compound: {}", result.compound);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SentimentScore](SentimentScore.md)
- [new](new.md)
- [tokenize](tokenize.md)
- [SentimentScorer](SentimentScorer.md)
- [build_lexicon](build_lexicon.md)
- [build_boosters](build_boosters.md)
- [test_strongly_positive](test_strongly_positive.md)
- [test_critical](test_critical.md)
<!-- OMEN:SEE_ALSO:END -->
