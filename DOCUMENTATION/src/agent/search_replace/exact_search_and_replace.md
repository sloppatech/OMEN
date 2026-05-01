## exact_search_and_replace

**Syntax:**
```rs
fn exact_search_and_replace(
    original: &str,
    search: &str,
    replace: &str,
    require_unique: bool,
    _fuzzy_threshold: f32,
) -> Option<String>
```

**Description:**
Performs an exact string replacement of all occurrences of `search` within `original`. Returns the modified string only if at least one match is found and uniqueness constraints are met; otherwise returns `None`.

**Parameters:**
- `original` — The source string to be processed.
- `search` — The substring to locate and replace.
- `replace` — The string that will replace instances of the search term.
- `require_unique` — If true, the function returns `None` if multiple occurrences of `search` are found; allows only single-match replacements in this mode.
- `_fuzzy_threshold` — Reserved parameter for future fuzzy matching logic (currently unused).

**Returns:**
An `Option<String>` containing the result with replacements applied if successful, or `None` if no matches exist or uniqueness requirements fail.

**Example:**
```rs
let result = exact_search_and_replace("Hello World", "World", "Universe", true, 0.5);
// Result: Some("Hello Universe")
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Preproc](Preproc.md)
- [flexible_search_replace](flexible_search_replace.md)
- [try_strategy](try_strategy.md)
- [ensure_trailing_newline](ensure_trailing_newline.md)
- [strip_blank_lines](strip_blank_lines.md)
- [fuzzy_block_replace](fuzzy_block_replace.md)
- [split_lines](split_lines.md)
- [score_window](score_window.md)
<!-- OMEN:SEE_ALSO:END -->
