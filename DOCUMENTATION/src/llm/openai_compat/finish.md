## finish

**Syntax:**
```rs
fn finish(&mut self) -> String
```

**Description:**
Finalizes the current session and returns the accumulated buffer content by draining it.

**Returns:**
A `String` containing the drained contents of the internal buffer.

**Example:**
```rs
let output = client.finish();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [drain](drain.md)
- [model_load_body](model_load_body.md)
- [ControlTokenSanitizer](ControlTokenSanitizer.md)
- [ControlMarker](ControlMarker.md)
- [push](push.md)
- [find_next_control_marker](find_next_control_marker.md)
- [safe_control_prefix_end](safe_control_prefix_end.md)
- [read_control_marker](read_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
