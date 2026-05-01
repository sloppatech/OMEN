## Preproc

**Syntax:**
```rs
pub struct Preproc {
    pub strip_blank_lines: bool,
    pub relative_indent: bool,
}
```

**Description:**
Configuration structure defining text preprocessing rules used during search and replace operations. Controls line handling and indentation adjustment behavior.

**Example:**
```rs
let config = Preproc {
    strip_blank_lines: true,
    relative_indent: false,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strip_blank_lines](strip_blank_lines.md)
- [flexible_search_replace](flexible_search_replace.md)
- [try_strategy](try_strategy.md)
- [ensure_trailing_newline](ensure_trailing_newline.md)
- [exact_search_and_replace](exact_search_and_replace.md)
- [fuzzy_block_replace](fuzzy_block_replace.md)
- [split_lines](split_lines.md)
- [score_window](score_window.md)
<!-- OMEN:SEE_ALSO:END -->
