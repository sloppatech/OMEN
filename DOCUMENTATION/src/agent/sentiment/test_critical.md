## test_critical

**Syntax:**
```rs
fn test_critical()
```

**Description:**
Unit test that verifies the sentiment scorer correctly identifies critical or negative text by asserting the compound score falls below zero.

**Example:**
```rs
fn test_critical() {
    let scorer = SentimentScorer::new();
    let s = scorer.score("This has serious flaws: the design is broken and the logic is incorrect.");
    assert!(s.compound < 0.0, "compound={}", s.compound);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SentimentScorer](SentimentScorer.md)
- [new](new.md)
- [score](score.md)
- [SentimentScore](SentimentScore.md)
- [tokenize](tokenize.md)
- [build_lexicon](build_lexicon.md)
- [build_boosters](build_boosters.md)
- [test_strongly_positive](test_strongly_positive.md)
<!-- OMEN:SEE_ALSO:END -->
