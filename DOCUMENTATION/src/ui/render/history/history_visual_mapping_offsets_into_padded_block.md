## history_visual_mapping_offsets_into_padded_block

**Syntax:**
```rs
fn history_visual_mapping_offsets_into_padded_block()
```

**Description:**
This function serves as an integration test example demonstrating how visual positions and character offsets are correctly mapped when calculating message display coordinates within a padded history block. It verifies the consistency between raw content offsets, visual column counts, and derived screen positions.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
// This function is typically run as a test case to validate offset logic.
fn history_visual_mapping_offsets_into_padded_block() {
    let messages = vec![make_message("USER", "hello", 0)];
    assert_eq!(get_history_visual_pos(&messages, 0, 40), (0, 1));

    let content_start = "USER:\n".chars().count();
    assert_eq!(get_history_visual_pos(&messages, content_start, 40), (1, 1));
    assert_eq!(
        get_history_raw_pos_from_visual(&messages, 1, 1, 40),
        content_start
    );
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [get_history_visual_pos](get_history_visual_pos.md)
- [get_history_raw_pos_from_visual](get_history_raw_pos_from_visual.md)
- [make_message](make_message.md)
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [history_body_width](history_body_width.md)
- [build_history_layout](build_history_layout.md)
- [total_visual_lines](total_visual_lines.md)
- [role_style](role_style.md)
<!-- OMEN:SEE_ALSO:END -->
