## read_control_marker

**Syntax:**
```rs
fn read_control_marker(input: &str, start: usize) -> Option<(usize, ControlMarker)>
```

**Description:**
Parses the input string starting at a specified index to identify and extract special control tokens or markers.

**Parameters:**
- `input` — The string slice to be scanned for control markers.
- `start` — The byte index within the input string where scanning begins.

**Returns:**
An `Option` containing a tuple with the updated index (the position immediately following the detected marker) and the identified `ControlMarker` variant.

**Example:**
```rs
let text = "<|start|>hello";
let result = read_control_marker(text, 0);
// Returns: Some((9, ControlMarker::Start))
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ControlMarker](ControlMarker.md)
- [model_load_body](model_load_body.md)
- [ControlTokenSanitizer](ControlTokenSanitizer.md)
- [push](push.md)
- [finish](finish.md)
- [drain](drain.md)
- [find_next_control_marker](find_next_control_marker.md)
- [safe_control_prefix_end](safe_control_prefix_end.md)
<!-- OMEN:SEE_ALSO:END -->
