## ensure_trailing_newline

**Syntax:**
```rs
fn ensure_trailing_newline(s: &str) -> String;
```

**Description:**
Ensures that the provided string ends with a newline character. If the input already terminates with `\n`, it returns the string unchanged (converted to an owned `String`); otherwise, it appends a newline.

**Parameters:**
- `s` — The input string slice to check and potentially modify.

**Returns:**
A new `String` guaranteed to end with a newline character.

**Example:**
```rs
let result = ensure_trailing_newline("hello world"); 
// Result: "hello world\n"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Preproc](Preproc.md)
- [flexible_search_replace](flexible_search_replace.md)
- [try_strategy](try_strategy.md)
- [strip_blank_lines](strip_blank_lines.md)
- [exact_search_and_replace](exact_search_and_replace.md)
- [fuzzy_block_replace](fuzzy_block_replace.md)
- [split_lines](split_lines.md)
- [score_window](score_window.md)
<!-- OMEN:SEE_ALSO:END -->
