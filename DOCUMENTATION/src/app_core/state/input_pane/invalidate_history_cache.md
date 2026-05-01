## invalidate_history_cache

**Syntax:**
```rs
pub fn invalidate_history_cache(&mut self)
```

**Description:**
Marks the internal history cache as dirty by setting the `history_dirty` flag to true, indicating that a refresh or update is required.

**Example:**
```rs
let mut pane = InputPane::new();
pane.invalidate_history_cache();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [clear_input](clear_input.md)
- [push_input](push_input.md)
- [pop_input](pop_input.md)
- [set_input](set_input.md)
- [ensure_history_cache](ensure_history_cache.md)
<!-- OMEN:SEE_ALSO:END -->
