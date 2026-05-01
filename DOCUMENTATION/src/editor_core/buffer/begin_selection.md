## begin_selection

**Syntax:**
```rs
fn begin_selection(&mut self, selecting: bool)
```

**Description:**
Initializes or updates the selection anchor point within the editor buffer cursor. It records the current position when a new selection range is started if no anchor exists yet.

**Parameters:**
- `selecting` — Boolean flag indicating whether to initiate recording of a selection start point.

**Example:**
```rs
// Begin tracking a mouse drag for text selection
buffer.begin_selection(true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cursor_position](cursor_position.md)
- [cursor_position](cursor_position_2.md)
- [from_text](from_text.md)
- [to_text](to_text.md)
- [perform_action](perform_action.md)
- [selected_text](selected_text.md)
- [line_len](line_len.md)
- [selection_range](selection_range.md)
<!-- OMEN:SEE_ALSO:END -->
