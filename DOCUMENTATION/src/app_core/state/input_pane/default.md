## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Creates a new instance of `InputPane` with all fields initialized to their standard defaults. This includes an empty input buffer, zero scroll/cursor positions, and flags indicating the history is dirty.

**Parameters:**
None

**Returns:**
A fully constructed `InputPane` instance ready for use.

**Example:**
```rs
let pane = InputPane::default();
// pane.input_buffer is ""
// pane.chat_scroll is 0
// pane.history_dirty is true
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [InputPaneState](InputPaneState.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [clear_input](clear_input.md)
- [push_input](push_input.md)
- [pop_input](pop_input.md)
- [set_input](set_input.md)
- [ensure_history_cache](ensure_history_cache.md)
<!-- OMEN:SEE_ALSO:END -->
