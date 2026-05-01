## find_next_control_marker

**Syntax:**
```rs
fn find_next_control_marker(input: &str, start: usize) -> Option<usize>
```

**Description:**
Searches the provided string for the earliest occurrence of any predefined control tokens (such as `<|`, `<start_`, or `</>`) starting from a given index.

**Parameters:**
- `input` — The source string to be scanned.
- `start` — The byte offset within the input string from which the search begins.

**Returns:**
An `Option<usize>` containing the absolute index of the first detected control marker, or `None` if no markers are found after the start position.

**Example:**
```rs
let text = "system message <|end|> user prompt";
let pos = find_next_control_marker(text, 0); 
// returns Some(14)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [model_load_body](model_load_body.md)
- [ControlTokenSanitizer](ControlTokenSanitizer.md)
- [ControlMarker](ControlMarker.md)
- [push](push.md)
- [finish](finish.md)
- [drain](drain.md)
- [safe_control_prefix_end](safe_control_prefix_end.md)
- [read_control_marker](read_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
