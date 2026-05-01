## paste_text_from_key_burst_does_not_swallow_short_manual_submit_sequences

**Syntax:**
```rs
fn paste_text_from_key_burst_does_not_swallow_short_manual_submit_sequences()
```

**Description:**
This function asserts that manually simulating a short key burst (e.g., 'hi' followed by Enter) using `paste_text_from_key_burst` does not incorrectly swallow the final submission action.

**Example:**
```rs
// Simulates typing 'h', then 'i', and finally pressing Enter, 
// ensuring the Enter key press is registered as a distinct event.
fn myTest() {
    let burst = vec![
        KeyEvent::new(KeyCode::Char('h'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE),
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
    ];

    assert_eq!(paste_text_from_key_burst(&burst), None);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [paste_text_from_key_burst](paste_text_from_key_burst.md)
- [handle_text_input_selection](handle_text_input_selection.md)
- [get_visual_pos](get_visual_pos.md)
- [get_raw_pos_from_visual](get_raw_pos_from_visual.md)
- [update_picker_scroll](update_picker_scroll.md)
- [PickerNav](PickerNav.md)
- [update_picker_from_nav](update_picker_from_nav.md)
- [handle_artifact_key](handle_artifact_key.md)
<!-- OMEN:SEE_ALSO:END -->
