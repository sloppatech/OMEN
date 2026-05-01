## get_history_text

**Syntax:**
```rs
pub fn get_history_text(&self) -> String
```

**Description:**
Returns a cloned copy of the internal history text cache stored within the input pane state. This ensures the caller receives an independent string instance without modifying the source cache.

**Parameters:**
None.

**Returns:**
A `String` containing the current accumulated history text.

**Example:**
```rs
// Retrieve the cached history text from the input pane state
let history = input_state.get_history_text();
println!("Current history length: {}", history.len());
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
- [set_input](set_input.md)
<!-- OMEN:SEE_ALSO:END -->
