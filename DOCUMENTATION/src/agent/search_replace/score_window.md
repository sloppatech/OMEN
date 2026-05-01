## score_window

**Syntax:**
```rs
fn score_window(original_lines: &[&str], start: usize, search_lines: &[&str], slack: usize) -> f32
```

**Description:**
Calculates a normalized match score (0.0 to 1.0) representing the proportion of non-empty `search_lines` found as a subsequence within a sliding window of `original_lines`. The function uses a greedy matching approach and ignores empty lines during comparison.

**Parameters:**
- `original_lines` — The slice of original source code lines to search within.
- `start` — The starting index (inclusive) in `original_lines` where the match window begins.
- `search_lines` — The slice of target lines to find as a subsequence; empty lines are ignored.
- `slack` — An integer added to the start index to determine the maximum end of the search window (`start + search_lines.len() + slack`).

**Returns:**
The ratio of matched significant lines to the total count of significant lines in `search_lines`. Returns 0.0 if no target lines are provided or none match.

**Example:**
```rs
let original = ["line A", "line B", "line C"];
let search = ["line B", "line D"];
// Finds "line B" at index 1, returns 0.5 (1 match / 2 significant lines)
let score = score_window(original, 0, search, 0); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Preproc](Preproc.md)
- [flexible_search_replace](flexible_search_replace.md)
- [try_strategy](try_strategy.md)
- [ensure_trailing_newline](ensure_trailing_newline.md)
- [strip_blank_lines](strip_blank_lines.md)
- [exact_search_and_replace](exact_search_and_replace.md)
- [fuzzy_block_replace](fuzzy_block_replace.md)
- [split_lines](split_lines.md)
<!-- OMEN:SEE_ALSO:END -->
