## increment_chunks

**Syntax:**
```rs
fn increment_chunks(&mut self);
```

**Description:**
Increments the internal counter tracking the number of pending chunks processed by the model. This method is used to update the state when a new chunk is queued for processing.

**Parameters:**
- None

**Returns:**
This function does not return a value (void).

**Example:**
```rs
// Assuming `model` is an instance of the struct containing this method:
let mut model = AppModel::new();
model.increment_chunks();
// model.pending_chunk_count is now incremented by 1
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIModelState](UIModelState.md)
- [default](default.md)
- [start_generating](start_generating.md)
- [stop_generating](stop_generating.md)
- [calculate_toks_per_sec](calculate_toks_per_sec.md)
<!-- OMEN:SEE_ALSO:END -->
