## cap_output

**Syntax:**
```rs
pub fn cap_output(&mut self)
```

**Description:**
Ensures the internal output buffer does not exceed `MAX` bytes (100 KB). If the limit is exceeded, it truncates the oldest data while preserving at least `KEEP` bytes (80 KB) of recent history ending with a newline.

**Parameters:**
None.

**Example:**
```rs
// Ensures output buffer stays within memory limits during long-running logging sessions.
debug_state.cap_output();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DebugState](DebugState.md)
- [default](default.md)
- [new](new.md)
- [append](append.md)
<!-- OMEN:SEE_ALSO:END -->
