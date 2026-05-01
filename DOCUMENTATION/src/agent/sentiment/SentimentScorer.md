## SentimentScorer

**Syntax:**
```rs
pub struct SentimentScorer {
    lexicon: HashMap<&'static str, f32>,
    boosters: HashMap<&'static str, f32>,
    negations: &'static [&'static str],
}
```

**Description:**
Aggregates lexical mappings and modifier arrays to compute numerical sentiment values for text analysis.

**Example:**
```rs
let scorer = SentimentScorer {
    lexicon: HashMap::new(),
    boosters: HashMap::new(),
    negations: &["not", "never"],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SentimentScore](SentimentScore.md)
- [new](new.md)
- [score](score.md)
- [tokenize](tokenize.md)
- [build_lexicon](build_lexicon.md)
- [build_boosters](build_boosters.md)
- [test_strongly_positive](test_strongly_positive.md)
- [test_critical](test_critical.md)
<!-- OMEN:SEE_ALSO:END -->
