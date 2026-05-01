## push_input

**Syntax:**
```rs
pub fn push_input(&mut self, c: char)
```

**Description:**  
Appends a character to the input buffer managed by the state object.

**Parameters:**  
- `c` — The character to add to the input buffer.

**Example:**  
```rs
state.push_input('a');
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [clear_input](clear_input.md)
- [pop_input](pop_input.md)
- [set_input](set_input.md)
- [ensure_history_cache](ensure_history_cache.md)
<!-- OMEN:SEE_ALSO:END -->
