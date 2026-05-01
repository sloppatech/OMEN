## apply_delta

**Syntax:**
```rs
fn apply_delta(&mut self, delta: &TextDelta)
```

**Description:**
Applies a text modification defined by a `TextDelta` to the buffer's internal state. It calculates the byte range in the current text representation and replaces it with new content before updating the line structure.

**Parameters:**
- `self` — The mutable editor instance containing the current text lines.
- `delta` — A reference to the `TextDelta` struct specifying the operation, including start position, deleted length, and inserted text.

**Returns:**
(None - this is a void procedure)

**Example:**
```rs
// Assuming an editor instance `editor` exists:
let new_delta = TextDelta {
    start: 0,
    deleted: "Old".len(), // or grapheme count
    inserted: "New".to_string(),
};
editor.apply_delta(&new_delta);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [to_text](to_text.md)
- [flatten_index](flatten_index.md)
- [advance_position](advance_position.md)
- [lines_from_text](lines_from_text.md)
- [grapheme_count](grapheme_count.md)
- [grapheme_byte_index](grapheme_byte_index.md)
- [from_text](from_text.md)
- [perform_action](perform_action.md)
<!-- OMEN:SEE_ALSO:END -->
