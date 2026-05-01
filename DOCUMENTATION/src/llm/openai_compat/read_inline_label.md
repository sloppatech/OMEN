## read_inline_label

**Syntax:**
```rs
fn read_inline_label(input: &str) -> Option<(&str, usize)>
```

**Description:**
Parses a string slice to extract an inline label, optionally ignoring a leading underscore character.

**Parameters:**
- `input` — The input string slice to be parsed.

**Returns:**
An `Option` containing a tuple of the extracted label substring and the index of the first character following the label.

**Example:**
```rs
let result = read_inline_label("_test");
// Returns Some(("test", 5))
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [is_inline_label_char](is_inline_label_char.md)
- [model_load_body](model_load_body.md)
- [ControlTokenSanitizer](ControlTokenSanitizer.md)
- [ControlMarker](ControlMarker.md)
- [push](push.md)
- [finish](finish.md)
- [drain](drain.md)
- [find_next_control_marker](find_next_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
