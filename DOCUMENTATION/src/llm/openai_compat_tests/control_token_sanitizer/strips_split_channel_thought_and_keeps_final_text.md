## strips_split_channel_thought_and_keeps_final_text

**Syntax:**
```rs
fn strips_split_channel_thought_and_keeps_final_text()
```

**Description:**
A test case that verifies the `ControlTokenSanitizer` correctly identifies and removes channel-specific thought delimiters while preserving any text following the closing tag.

**Returns:**
None

**Example:**
```rs
let mut sanitizer = ControlTokenSanitizer::default();

sanitizer.push("<|chan");
sanitizer.push("nel>_thought private notes ");
let result = sanitizer.push(">final Answer"); 

assert_eq!(result, "Answer");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strips_harmony_markers_and_suppresses_analysis](strips_harmony_markers_and_suppresses_analysis.md)
- [strips_gemma_turn_markers](strips_gemma_turn_markers.md)
- [strips_gemma4_turn_markers](strips_gemma4_turn_markers.md)
- [finish_drops_incomplete_control_marker](finish_drops_incomplete_control_marker.md)
<!-- OMEN:SEE_ALSO:END -->
