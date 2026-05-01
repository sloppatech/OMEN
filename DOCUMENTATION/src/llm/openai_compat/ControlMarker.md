## ControlMarker

**Syntax:**
```rs
enum ControlMarker {
    Channel,
    Start,
    Constrain,
    Other,
}
```

**Description:**
Defines the classification categories for control tokens used within OpenAI-compatible stream processing.

**Example:**
```rs
let marker = ControlMarker::Start;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [model_load_body](model_load_body.md)
- [ControlTokenSanitizer](ControlTokenSanitizer.md)
- [push](push.md)
- [finish](finish.md)
- [drain](drain.md)
- [find_next_control_marker](find_next_control_marker.md)
- [safe_control_prefix_end](safe_control_prefix_end.md)
- [read_control_marker](read_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
