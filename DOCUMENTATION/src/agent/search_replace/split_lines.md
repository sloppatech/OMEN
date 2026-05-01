## split_lines

**Syntax:**
```rs
fn split_lines(s: &str) -> Vec<&str>
```

**Description:**
Splits a string into a vector of line segments, preserving the newline characters (`\n`) within each segment. This behavior mimics Python's `splitlines(keepends=True)` logic but returns slices referencing the original string rather than owned strings.

**Parameters:**
- `s` — The input string slice to be split.

**Returns:**
A vector of string slices, where each element represents a line from the input. Lines retain their trailing newline characters if present; the final segment (if not empty) is returned without a trailing newline.

**Example:**
```rs
let text = "Line1\nLine2\n";
let lines = split_lines(text);
// Result: ["Line1\n", "Line2\n"]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [Preproc](Preproc.md)
- [flexible_search_replace](flexible_search_replace.md)
- [try_strategy](try_strategy.md)
- [ensure_trailing_newline](ensure_trailing_newline.md)
- [strip_blank_lines](strip_blank_lines.md)
- [exact_search_and_replace](exact_search_and_replace.md)
- [fuzzy_block_replace](fuzzy_block_replace.md)
<!-- OMEN:SEE_ALSO:END -->
