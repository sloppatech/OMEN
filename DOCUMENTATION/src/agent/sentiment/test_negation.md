## test_negation

**Syntax:**
```rs
fn test_negation();
```

**Description:**
Unit test that verifies the `SentimentScorer` correctly reduces the compound sentiment score when a sentence contains a negation.

**Example:**
```rs
let scorer = SentimentScorer::new();
let s = scorer.score("This is not excellent.");
let s2 = scorer.score("This is excellent.");
assert!(s.compound < s2.compound, "negation should reduce score");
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
