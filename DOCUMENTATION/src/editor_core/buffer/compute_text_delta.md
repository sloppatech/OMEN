## compute_text_delta

**Syntax:**
```rs
fn compute_text_delta(before_text: &str, after_text: &str, before_lines: &[String]) -> TextDelta
```

**Description:**
Computes the minimal difference between two text states by comparing grapheme clusters to identify common prefixes and suffixes. It determines what content was deleted versus inserted relative to a calculated start position.

**Parameters:**
- `before_text` — The original text content as a string slice.
- `after_text` — The modified text content as a string slice.
- `before_lines` — Slice of strings representing line boundaries used to expand character indices to line positions.

**Returns:**
A `TextDelta` structure containing the calculated start position, the deleted substring, and the inserted substring.

**Example:**
```rs
// Calculate diff between two text versions
let delta = compute_text_delta(old_content, new_content, &line_map);
// delta.deleted contains text removed; delta.inserted contains text added
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [expand_index](expand_index.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
<!-- OMEN:SEE_ALSO:END -->
