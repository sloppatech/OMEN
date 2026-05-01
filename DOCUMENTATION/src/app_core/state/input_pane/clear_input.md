## clear_input

**Syntax:**
```rs
pub fn clear_input(&mut self);
```

**Description:**
Clears the input buffer associated with this state instance, removing all stored content. This method is used to reset the current input pane to an empty state.

**Parameters:**
- `&mut self` — The mutable reference to the state object containing the input buffer.

**Example:**
```rs
// Resetting the input pane before starting a new command entry
state.clear_input();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [push_input](push_input.md)
- [pop_input](pop_input.md)
- [set_input](set_input.md)
- [ensure_history_cache](ensure_history_cache.md)
<!-- OMEN:SEE_ALSO:END -->
