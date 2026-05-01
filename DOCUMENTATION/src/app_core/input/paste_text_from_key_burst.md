## paste_text_from_key_burst

**Syntax:**
```rs
fn paste_text_from_key_burst(keys: &[KeyEvent]) -> Option<String>
```

**Description:**
Analyzes a sequence of key events to determine if they likely represent pasted text, and if so, normalizes the resulting string.

**Parameters:**
- `keys` — A slice of `KeyEvent` structs representing the sequence of keys pressed or received.

**Returns:**
An `Option<String>` containing the normalized text if it appears to be a paste event; otherwise, it returns `None`.

**Example:**
```rs
// Assuming 'key_stream' is an array of KeyEvent objects:
let result = paste_text_from_key_burst(&key_stream);
if let Some(text) = result {
    println!("Pasted text detected: {}", text);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [normalize_pasted_text](normalize_pasted_text.md)
- [key_event_text_fragment_for_paste](key_event_text_fragment_for_paste.md)
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_visual_pos](get_visual_pos.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [update_picker_scroll](update_picker_scroll.md)
- [PickerNav](PickerNav.md)
- [update_picker_from_nav](update_picker_from_nav.md)
<!-- OMEN:SEE_ALSO:END -->
