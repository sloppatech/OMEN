## new

**Syntax:**
```rs
fn new(texts: &[&str]) -> Result<Self>
```

**Description:**
Constructs a new instance by determining an available character to serve as the internal outdent marker, ensuring it does not conflict with existing text content.

**Parameters:**
- `texts` — Slice of string slices containing the source material used to identify characters that are already in use.

**Returns:**
The initialized instance if a unique marker is found; otherwise returns an error indicating no suitable character exists.

**Example:**
```rs
let agent = Agent::new(&["existing", "content"])?;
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
