## pop_input

**Syntax:**
```rs
pub fn pop_input(&mut self);
```

**Description:**
Removes the last item from the internal input buffer. This method is used to discard the most recently entered input character or sequence.

**Parameters:**
- `self` — A mutable reference to the `InputPane` instance containing the buffer.

**Example:**
```rs
// Removes the last entry from the pane's input history
pane.pop_input();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [clear_input](clear_input.md)
- [push_input](push_input.md)
- [set_input](set_input.md)
- [ensure_history_cache](ensure_history_cache.md)
<!-- OMEN:SEE_ALSO:END -->
