## apply_to_all_cursors

**Syntax:**
```rs
fn apply_to_all_cursors(buffer: &mut EditorBuffer, mut f: impl FnMut(&EditorBuffer, &mut Cursor))
```

**Description:**
Executes a provided closure `f` against the editor's primary cursor and all additional cursors. It ensures that the state passed to the closure for reading is a snapshot of the buffer, while allowing modifications to the cursors themselves within the original buffer instance.

**Parameters:**
- `buffer` — A mutable reference to the `EditorBuffer` containing the text lines, scroll position, and cursor states.
- `f` — A closure that takes an immutable reference to a snapshot of the `EditorBuffer` and a mutable reference to a specific `Cursor`. This closure is invoked for every active cursor in the buffer.

**Example:**
```rs
// Example: Apply uppercase transformation to text under all cursors
apply_to_all_cursors(&mut buffer, |snapshot, cursor| {
    let line = &snapshot.lines[cursor.line];
    if !line.is_empty() {
        // Modify cursor position or content logic here based on snapshot
        println!("Processing cursor at line {}", cursor.line);
    }
});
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
