## ControlTokenSanitizer

**Syntax:**
```rs
struct ControlTokenSanitizer {
    pending: String,
    suppress_channel: bool,
}
```

**Description:**
Manages the buffering and suppression of control tokens during stream processing for OpenAI-compatible interfaces.

**Parameters:**
- `pending` — A buffer containing characters or tokens awaiting sanitization.
- `suppress_channel` — A flag indicating whether token output should be suppressed for a specific channel.

**Example:**
```rs
let sanitizer = ControlTokenSanitizer {
    pending: String::from("<|endoftext|>"),
    suppress_channel: true,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [model_load_body](model_load_body.md)
- [ControlMarker](ControlMarker.md)
- [push](push.md)
- [finish](finish.md)
- [drain](drain.md)
- [find_next_control_marker](find_next_control_marker.md)
- [safe_control_prefix_end](safe_control_prefix_end.md)
- [read_control_marker](read_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
