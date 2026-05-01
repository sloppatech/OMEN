## is_hidden_channel

**Syntax:**
```rs
fn is_hidden_channel(label: &str) -> bool
```

**Description:**
Determines whether a specific channel label refers to an internal reasoning or thought process stream.

**Parameters:**
- `label` — A string slice representing the name of the channel to check.

**Returns:**
`true` if the label matches "analysis", "thought", or "reasoning" (case-insensitive); otherwise, `false`.

**Example:**
```rs
let hidden = is_hidden_channel("Thought"); // true
let visible = is_hidden_channel("user");    // false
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
