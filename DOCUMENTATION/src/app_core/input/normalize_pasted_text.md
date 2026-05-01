## normalize_pasted_text

**Syntax:**
```rs
normalize_pasted_text(text: &str) -> String
```

**Description:**
Normalizes a string by converting various newline sequences (`\r\n` or standalone `\r`) into the standard Unix newline character (`\n`). This ensures consistent handling of pasted text regardless of the source operating system.

**Parameters:**
- `text`: The input string potentially containing mixed newline characters that need standardization.

**Returns:**
A new `String` where all carriage returns and line feeds have been uniformly replaced with a single line feed character (`\n`).

**Example:**
```rs
// Standardizes text pasted from Windows (CRLF) or classic Mac (CR).
let windows_text = "Line1\r\nLine2";
let normalized = normalize_pasted_text(windows_text); // Result: "Line1\nLine2"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_visual_pos](get_visual_pos.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [update_picker_scroll](update_picker_scroll.md)
- [PickerNav](PickerNav.md)
- [update_picker_from_nav](update_picker_from_nav.md)
- [handle_artifact_key](handle_artifact_key.md)
- [OverlayAction](OverlayAction.md)
<!-- OMEN:SEE_ALSO:END -->
