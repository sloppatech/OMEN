## strips_harmony_markers_and_suppresses_analysis

**Syntax:**
```rs
fn strips_harmony_markers_and_suppresses_analysis()
```

**Description:**
A test function that verifies the removal of harmony control markers and the suppression of analysis-related content during the sanitization process.

**Example:**
```rs
// Demonstrates the stripping of <|channel|>analysis segments
let mut sanitizer = ControlTokenSanitizer::default();
let clean = sanitizer.push("<|channel|>analysis<|message|>hidden<|end|><|start|>assistant<|channel|>final<|message|>Visible");

assert_eq!(clean, "Visible");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strips_split_channel_thought_and_keeps_final_text](strips_split_channel_thought_and_keeps_final_text.md)
- [strips_gemma_turn_markers](strips_gemma_turn_markers.md)
- [strips_gemma4_turn_markers](strips_gemma4_turn_markers.md)
- [finish_drops_incomplete_control_marker](finish_drops_incomplete_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
