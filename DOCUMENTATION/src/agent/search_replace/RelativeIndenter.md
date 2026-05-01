## RelativeIndenter

**Syntax:**
```rs
struct RelativeIndenter {
    marker: char,
}
```

**Description:**
A data structure used to store a specific character marker for managing relative indentation levels during search and replace operations.

**Example:**
```rs
let indenter = RelativeIndenter { marker: '#' };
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
