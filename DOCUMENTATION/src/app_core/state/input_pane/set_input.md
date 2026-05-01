## set_input

**Syntax:**
```rs
pub fn set_input(&mut self, text: String)
```

**Description:**
Replaces the current content of the input buffer with the specified string.

**Parameters:**
- `text` — The new string value to store in the input pane.

**Example:**
```rs
let mut state = InputPane::new();
state.set_input(String::from("New Value"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [clear_input](clear_input.md)
- [push_input](push_input.md)
- [pop_input](pop_input.md)
- [ensure_history_cache](ensure_history_cache.md)
<!-- OMEN:SEE_ALSO:END -->
