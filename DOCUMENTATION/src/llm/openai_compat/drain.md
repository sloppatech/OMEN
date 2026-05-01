## drain

**Syntax:**
```rs
fn drain(&mut self, flush: bool) -> String
```

**Description:**
Processes and extracts text from the internal pending buffer while handling control markers and channel suppression. The method can either consume the entire buffer or stop at safe boundaries to preserve incomplete sequences for subsequent calls.

**Parameters:**
- `flush` — If `true`, processes the buffer until a marker or the end of the string is reached; if `false`, stops at safe boundaries to ensure partial markers remain in the pending buffer.

**Returns:**
A `String` containing the processed text extracted from the buffer.

**Example:**
```rs
// Process all available text, ensuring all markers are handled
let text = stream.drain(true);

// Process available text but keep trailing partial markers in the buffer
let text = stream.drain(false);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ControlMarker](ControlMarker.md)
- [find_next_control_marker](find_next_control_marker.md)
- [safe_control_prefix_end](safe_control_prefix_end.md)
- [read_control_marker](read_control_marker.md)
- [read_inline_label](read_inline_label.md)
- [is_hidden_channel](is_hidden_channel.md)
- [consume_inline_whitespace](consume_inline_whitespace.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
