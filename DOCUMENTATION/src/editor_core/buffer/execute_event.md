## execute_event

**Syntax:**
```rs
fn execute_event(&mut self, event: EditEvent) -> EditOutcome;
```

**Description:**
Dispatches the provided `EditEvent` to its corresponding internal handler method within the buffer editor. It executes the specific editing logic required for the event and returns the resulting state outcome.

**Parameters:**
- `self` — The mutable instance of the editor buffer context.
- `event` — The `EditEvent` variant describing the user action (e.g., InsertChar, Backspace, DeleteWordLeft).

**Returns:**
`EditOutcome` — Describes the result of the operation, such as whether the edit was successful or if a change occurred in the buffer state.

**Example:**
```rs
// Example usage within an editor loop
let outcome = self.execute_event(EditEvent::InsertChar('\n'));
if matches!(outcome, EditOutcome::Modified) {
    // Update UI to reflect changes
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [do_insert_char](do_insert_char.md)
- [do_insert_tab](do_insert_tab.md)
- [do_insert_newline](do_insert_newline.md)
- [do_backspace](do_backspace.md)
- [do_delete](do_delete.md)
- [do_delete_word_left](do_delete_word_left.md)
- [do_delete_word_right](do_delete_word_right.md)
- [do_cut_line](do_cut_line.md)
<!-- OMEN:SEE_ALSO:END -->
