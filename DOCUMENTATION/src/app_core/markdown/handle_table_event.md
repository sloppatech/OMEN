## handle_table_event

**Syntax:**
```rs
handle_table_event(&mut self, event: &Event<'_>, _start_char: usize) -> bool
```

**Description:**
Processes various markdown events when currently within a table structure, appending content or markers to the current cell. Returns `true` if the event was handled by the table logic, and `false` otherwise.

**Parameters:**
- `self` — A mutable reference to the object containing the table state.
- `event` — The markdown parsing event being processed (e.g., text, break, tag start/end).
- `_start_char` — The starting character index of the current token (unused in logic).

**Returns:**
A boolean indicating whether the event was consumed and handled by the table state machine (`true`), or if it should be passed on to other parsing stages (`false`).

**Example:**
```rs
// Example handling text content within a table cell.
if let Event::Text(text) = event {
    table.current_cell.push_str(text);
    return true;
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LineKind](LineKind.md)
- [StyledChar](StyledChar.md)
- [RenderLine](RenderLine.md)
- [plain_text](plain_text.md)
- [RenderModel](RenderModel.md)
- [StyleSet](StyleSet.md)
- [ListState](ListState.md)
- [ItemState](ItemState.md)
<!-- OMEN:SEE_ALSO:END -->
