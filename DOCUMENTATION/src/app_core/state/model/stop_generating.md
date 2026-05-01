## stop_generating

**Syntax:**
```rs
pub fn stop_generating(&mut self)
```

**Description:**
Stops the current generation process by clearing the timestamp that tracks when it started. This method is called to mark the termination of an active generation session.

**Parameters:**
- None

**Example:**
```rs
// Stops the generating state in the model instance
model.stop_generating();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIModelState](UIModelState.md)
- [default](default.md)
- [start_generating](start_generating.md)
- [increment_chunks](increment_chunks.md)
- [calculate_toks_per_sec](calculate_toks_per_sec.md)
<!-- OMEN:SEE_ALSO:END -->
