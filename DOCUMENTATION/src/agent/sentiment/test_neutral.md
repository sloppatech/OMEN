## test_neutral

**Syntax:**
```rs
fn test_neutral();
```

**Description:**
Unit test that verifies the sentiment scorer correctly identifies neutral text by asserting the compound score falls within the neutral threshold.

**Example:**
```rs
fn test_neutral() {
    let scorer = SentimentScorer::new();
    let s = scorer.score("The function processes inputs and returns outputs.");
    assert!(s.compound.abs() < 0.3, "compound={}", s.compound);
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
