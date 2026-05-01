## strip_blank_lines

**Syntax:**
```rs
fn strip_blank_lines(s: &str) -> String
```

**Description:**
Strips all leading and trailing newline characters from the input string, then appends a single newline character to ensure exactly one line terminator at the end. This mimics the behavior of Aider for consistent text formatting.

**Parameters:**
- `s` — The input string slice to be processed.

**Returns:**
A new `String` containing the trimmed content with exactly one trailing newline (`\n`).

**Example:**
```rs
let input = "Hello\nWorld\n\n";
let result = strip_blank_lines(input);
// Result: "Hello\nWorld\n"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Preproc](Preproc.md)
- [flexible_search_replace](flexible_search_replace.md)
- [try_strategy](try_strategy.md)
- [ensure_trailing_newline](ensure_trailing_newline.md)
- [exact_search_and_replace](exact_search_and_replace.md)
- [fuzzy_block_replace](fuzzy_block_replace.md)
- [split_lines](split_lines.md)
- [score_window](score_window.md)
<!-- OMEN:SEE_ALSO:END -->
