## consume_inline_whitespace

**Syntax:**
```rs
fn consume_inline_whitespace(input: &str) -> usize
```

**Description:**
Calculates the number of consecutive whitespace characters located at the start of a string slice.

**Parameters:**
- `input` — The string slice to be scanned for leading whitespace.

**Returns:**
The total count of leading bytes matching space, tab, carriage return, or line feed.

**Example:**
```rs
let input = "  \t\nhello";
let count = consume_inline_whitespace(input);
assert_eq!(count, 4);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [model_load_body](model_load_body.md)
- [ControlTokenSanitizer](ControlTokenSanitizer.md)
- [ControlMarker](ControlMarker.md)
- [push](push.md)
- [finish](finish.md)
- [drain](drain.md)
- [find_next_control_marker](find_next_control_marker.md)
- [safe_control_prefix_end](safe_control_prefix_end.md)
<!-- OMEN:SEE_ALSO:END -->
