## move_word_left_internal

**Syntax:**
```rs
fn move_word_left_internal(&mut self, selecting: bool)
```

**Description:**
Moves the cursor to the start of the current word (or the previous non-whitespace character if already at a boundary) across all active cursors. It prepares or finalizes text selection based on the `selecting` flag.

**Parameters:**
- `selecting` — A boolean indicating whether the movement should extend an existing selection (`true`) or start a new one (`false`).

**Returns:**
This method returns nothing (void).

**Example:**
```rs
// Invoked when moving left to begin of word with active selection
editor.move_word_left_internal(true); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [to_text](to_text.md)
- [cursor_position](cursor_position.md)
- [begin_selection](begin_selection.md)
- [finish_selection](finish_selection.md)
- [apply_to_all_cursors](apply_to_all_cursors.md)
- [cursor_position](cursor_position_2.md)
- [flatten_index](flatten_index.md)
- [expand_index](expand_index.md)
<!-- OMEN:SEE_ALSO:END -->
