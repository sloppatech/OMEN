## move_word_right_internal

**Syntax:**
```rs
fn move_word_right_internal(&mut self, selecting: bool)
```

**Description:**
Moves the cursor (and selection anchor if active) to the start of the next word by skipping current whitespace and then advancing over all subsequent word characters. This function operates on all cursors simultaneously within the buffer.

**Parameters:**
- `selecting` — If true, begins a new text selection from the current cursor position; otherwise, moves only the caret without extending a selection.

**Returns:**
This is a void method and does not return a value.

**Example:**
```rs
// Moves cursor to the start of the next word in the editor buffer
editor.move_word_right_internal(false); 

// Extends/starts a selection to the start of the next word
editor.move_word_right_internal(true);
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
