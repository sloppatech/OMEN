## finish_selection

**Syntax:**
```rs
pub fn finish_selection(&mut self, selecting: bool)
```

**Description:**
Finalizes the current text selection state based on whether a selection operation is ongoing. If `selecting` is false, it clears the selection anchor to prepare for new input or navigation.

**Parameters:**
- `selecting` — Indicates if the user is currently in the process of making a selection (`true`) or has finished (`false`).

**Example:**
```rs
// Call this when the mouse button is released after dragging a selection
editor.finish_selection(false); 

// Call this when starting a new drag selection
editor.finish_selection(true); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [cursor_position](cursor_position.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
- [visible_lines](visible_lines.md)
<!-- OMEN:SEE_ALSO:END -->
