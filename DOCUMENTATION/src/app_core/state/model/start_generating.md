## start_generating

**Syntax:**
```rs
pub fn start_generating(&mut self)
```

**Description:**
Initializes a new generation cycle by recording the current timestamp and resetting the pending chunk counter to zero.

**Example:**
```rs
model.start_generating();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIModelState](UIModelState.md)
- [default](default.md)
- [stop_generating](stop_generating.md)
- [increment_chunks](increment_chunks.md)
- [calculate_toks_per_sec](calculate_toks_per_sec.md)
<!-- OMEN:SEE_ALSO:END -->
