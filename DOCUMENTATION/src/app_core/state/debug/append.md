## append

**Syntax:**
```rs
pub fn append(&mut self, text: &str)
```

**Description:**
Appends the specified text to the current output buffer and then triggers a cap operation to manage buffer size. This method is used within the debug state module to accumulate log data dynamically.

**Parameters:**
- `text` — The string slice to be appended to the internal output buffer.

**Example:**
```rs
// minimal usage example
let mut debug_state = DebugState::new();
debug_state.append("Error occurred: ");
debug_state.append("null pointer");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cap_output](cap_output.md)
- [DebugState](DebugState.md)
- [default](default.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
