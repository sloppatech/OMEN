## calculate_toks_per_sec

**Syntax:**
```rs
pub fn calculate_toks_per_sec(&mut self)
```

**Description:**
Calculates the current tokens per second (TPS) based on the number of pending chunks and the elapsed time since generation started. Updates `last_toks_per_sec` only if enough time has passed and there are pending chunks to ensure accuracy.

**Parameters:**
- None (operates on the instance's internal state).

**Returns:**
None.

**Example:**
```rs
// Assuming 'self' is a valid generator state with generating_since set:
state.calculate_toks_per_sec();
// state.last_toks_per_sec now holds the calculated rate if conditions are met.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIModelState](UIModelState.md)
- [default](default.md)
- [start_generating](start_generating.md)
- [stop_generating](stop_generating.md)
- [increment_chunks](increment_chunks.md)
<!-- OMEN:SEE_ALSO:END -->
