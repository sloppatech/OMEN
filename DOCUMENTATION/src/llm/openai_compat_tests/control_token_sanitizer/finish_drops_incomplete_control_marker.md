## finish_drops_incomplete_control_marker

**Syntax:**
```rs
fn finish_drops_incomplete_control_marker()
```

**Description:**
A test function that verifies the `ControlTokenSanitizer` correctly discards incomplete control tokens from the buffer when the finish method is called.

**Example:**
```rs
fn finish_drops_incomplete_control_marker() {
    let mut sanitizer = ControlTokenSanitizer::default();

    assert_eq!(sanitizer.push("Visible <|chan"), "Visible ");
    assert_eq!(sanitizer.finish(), "");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strips_split_channel_thought_and_keeps_final_text](strips_split_channel_thought_and_keeps_final_text.md)
- [strips_harmony_markers_and_suppresses_analysis](strips_harmony_markers_and_suppresses_analysis.md)
- [strips_gemma_turn_markers](strips_gemma_turn_markers.md)
- [strips_gemma4_turn_markers](strips_gemma4_turn_markers.md)
<!-- OMEN:SEE_ALSO:END -->
