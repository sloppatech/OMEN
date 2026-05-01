## fuzzy_block_replace

**Syntax:**
```rs
fn fuzzy_block_replace(
    original: &str,
    search: &str,
    replace: &str,
    require_unique: bool,
    fuzzy_threshold: f32,
) -> Option<String>
```

**Description:**
Attempts to locate a block of lines in `original` matching the pattern defined by `search` and returns a new string with that block replaced by `replace`. It supports strict exact matching first, followed by a sliding-window similarity check using an anchor line for fuzzy detection.

**Parameters:**
- `original` — The source text to search within.
- `search` — The pattern of lines to find; must contain at least one non-empty line.
- `replace` — The replacement text (multi-line allowed) to insert upon a match.
- `require_unique` — If true, returns `None` if the exact `search` string appears multiple times in `original`.
- `fuzzy_threshold` — A similarity score between 0.5 and 0.99 required for a fuzzy block match; scores below this are ignored.

**Returns:**
The modified text with the matching block replaced, or `None` if no suitable match is found (e.g., invalid input, insufficient uniqueness, or low similarity score).

**Example:**
```rs
// Replaces an exact code block "fn main() {" ... }" with a new implementation.
let result = fuzzy_block_replace(
    original_code,
    "fn process_data() {",
    "fn process_data_v2() {",
    false, // allow non-unique matches for fuzzy logic if needed
    0.85   // require high similarity for fuzzy match
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [split_lines](split_lines.md)
- [score_window](score_window.md)
- [new](new.md)
- [Preproc](Preproc.md)
- [flexible_search_replace](flexible_search_replace.md)
- [try_strategy](try_strategy.md)
- [ensure_trailing_newline](ensure_trailing_newline.md)
- [strip_blank_lines](strip_blank_lines.md)
<!-- OMEN:SEE_ALSO:END -->
