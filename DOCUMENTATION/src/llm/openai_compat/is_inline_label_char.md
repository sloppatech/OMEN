## is_inline_label_char

**Syntax:**
```rs
fn is_inline_label_char(byte: u8) -> bool
```

**Description:**
Determines whether a byte is a valid character for an inline label by checking if it is an ASCII alphanumeric character or an underscore.

**Parameters:**
- `byte` — The ASCII byte to evaluate.

**Returns:**
`true` if the byte is alphanumeric or an underscore; otherwise, `false`.

**Example:**
```rs
let valid = is_inline_label_char(b'A'); // true
let invalid = is_inline_label_char(b'!'); // false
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
