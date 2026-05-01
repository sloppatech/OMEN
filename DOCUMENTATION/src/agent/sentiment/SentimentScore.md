## SentimentScore

**Syntax:**
```rs
pub struct SentimentScore {
    pub compound: f32,
    pub positive: f32,
    pub neutral: f32,
    pub negative: f32,
    pub top_positive_terms: Vec<String>,
    pub top_negative_terms: Vec<String>,
}
```

**Description:**
Represents the output of a sentiment analysis operation, containing normalized scores for overall, positive, neutral, and negative sentiment, along with the most influential terms driving each polarity.

**Example:**
```rs
let score = SentimentScore {
    compound: 0.85,
    positive: 0.6,
    neutral: 0.3,
    negative: 0.1,
    top_positive_terms: vec!["great".into(), "excellent".into()],
    top_negative_terms: vec![],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SentimentScorer](SentimentScorer.md)
- [new](new.md)
- [score](score.md)
- [tokenize](tokenize.md)
- [build_lexicon](build_lexicon.md)
- [build_boosters](build_boosters.md)
- [test_strongly_positive](test_strongly_positive.md)
- [test_critical](test_critical.md)
<!-- OMEN:SEE_ALSO:END -->
