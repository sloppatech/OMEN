## tokenize

**Syntax:**
```rs
fn tokenize(text: &str) -> Vec<String>
```

**Description:**
Splits the input text into a vector of alphanumeric tokens, preserving apostrophes within words and discarding empty results.

**Parameters:**
- `text` — The input string to be tokenized.

**Returns:**
A `Vec<String>` containing the extracted tokens in their original order.

**Example:**
```rs
let tokens = tokenize("Hello, world! It's a test.");
// tokens: ["Hello", "world", "It's", "a", "test"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SentimentScore](SentimentScore.md)
- [SentimentScorer](SentimentScorer.md)
- [new](new.md)
- [score](score.md)
- [build_lexicon](build_lexicon.md)
- [build_boosters](build_boosters.md)
- [test_strongly_positive](test_strongly_positive.md)
- [test_critical](test_critical.md)
<!-- OMEN:SEE_ALSO:END -->
