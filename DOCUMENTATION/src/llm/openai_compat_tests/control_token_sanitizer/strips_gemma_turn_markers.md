## strips_gemma_turn_markers

**Syntax:**
```rs
fn strips_gemma_turn_markers()
```

**Description:**
A test function that verifies the `ControlTokenSanitizer` correctly identifies and removes Gemma-specific turn markers, such as `<start_of_turn>` and `<end_of_turn>`.

**Example:**
```rs
let mut sanitizer = ControlTokenSanitizer::default();

assert_eq!(
    sanitizer.push("<start_of_turn>model\nHello<end_of_turn>"),
    "Hello"
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strips_split_channel_thought_and_keeps_final_text](strips_split_channel_thought_and_keeps_final_text.md)
- [strips_harmony_markers_and_suppresses_analysis](strips_harmony_markers_and_suppresses_analysis.md)
- [strips_gemma4_turn_markers](strips_gemma4_turn_markers.md)
- [finish_drops_incomplete_control_marker](finish_drops_incomplete_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
