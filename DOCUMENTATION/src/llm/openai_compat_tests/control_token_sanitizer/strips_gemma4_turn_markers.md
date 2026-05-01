## strips_gemma4_turn_markers

**Syntax:**
```rs
fn strips_gemma4_turn_markers()
```

**Description:**
A test function that validates the ability of `ControlTokenSanitizer` to identify and remove Gemma 4-specific turn markers from input streams.

**Example:**
```rs
let mut sanitizer = ControlTokenSanitizer::default();

assert_eq!(sanitizer.push("model\nHello"), "Hello");
assert_eq!(sanitizer.finish(), "");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strips_split_channel_thought_and_keeps_final_text](strips_split_channel_thought_and_keeps_final_text.md)
- [strips_harmony_markers_and_suppresses_analysis](strips_harmony_markers_and_suppresses_analysis.md)
- [strips_gemma_turn_markers](strips_gemma_turn_markers.md)
- [finish_drops_incomplete_control_marker](finish_drops_incomplete_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
