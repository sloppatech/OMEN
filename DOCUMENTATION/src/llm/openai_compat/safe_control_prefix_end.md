## safe_control_prefix_end

**Syntax:**
```rs
fn safe_control_prefix_end(input: &str, start: usize) -> usize
```

**Description:**
Calculates a safe truncation index by identifying and removing any trailing characters at the end of the input string that match the beginning of known control tokens.

**Parameters:**
- `input` — The source string to be scanned for partial control prefixes.
- `start` — The starting position within `input` from which to begin evaluating the suffix.

**Returns:**
The adjusted index in `input` representing the end of the safe content, effectively stripping trailing characters that are part of a potential control token prefix.

**Example:**
```rs
let input = "text<|end";
// If "<|" is a known prefix, and the string ends with "<", 
// the function returns the index before the partial match.
let end_idx = safe_control_prefix_end(input, 0);
let safe_text = &input[..end_idx]; // "text<" -> "text"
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
- [read_control_marker](read_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
