## push

**Syntax:**
```rs
fn push(&mut self, chunk: &str) -> String
```

**Description:**
Appends a string chunk to the internal pending buffer and returns the result of the drain operation.

**Parameters:**
- `chunk` — The string slice to append to the buffer.

**Returns:**
A `String` containing the content produced by the subsequent drain call.

**Example:**
```rs
let output = provider.push("new data");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [drain](drain.md)
- [model_load_body](model_load_body.md)
- [ControlTokenSanitizer](ControlTokenSanitizer.md)
- [ControlMarker](ControlMarker.md)
- [finish](finish.md)
- [find_next_control_marker](find_next_control_marker.md)
- [safe_control_prefix_end](safe_control_prefix_end.md)
- [read_control_marker](read_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
