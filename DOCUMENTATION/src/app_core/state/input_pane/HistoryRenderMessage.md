## HistoryRenderMessage

**Syntax:**
```rs
pub struct HistoryRenderMessage {
    pub is_user: bool,
    pub label: String,
    pub content: String,
    pub transcript_block: String,
    pub raw_start: usize,
    pub raw_end: usize,
}
```

**Description:**
A data structure used to hold all necessary components required for rendering a single message entry within the application's history pane.

**Parameters:**
- `is_user` — A boolean flag indicating whether the message originated from the current user (true) or another participant (false).
- `label` — A short descriptive title or label for the rendered message.
- `content` — The primary, formatted text content of the message.
- `transcript_block` — Contains the raw transcript block associated with this message.
- `raw_start` — The starting byte index (inclusive) of the message within the full raw input stream.
- `raw_end` — The ending byte index (exclusive) of the message within the full raw input stream.

**Example:**
```rs
let message = HistoryRenderMessage {
    is_user: true,
    label: String::from("My Comment"),
    content: String::from("Hello world."),
    transcript_block: String::from("[Raw transcript]"),
    raw_start: 100,
    raw_end: 120,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [char_to_byte](char_to_byte.md)
- [clamp_cursor](clamp_cursor.md)
- [insert_at_cursor](insert_at_cursor.md)
- [insert_str_at_cursor](insert_str_at_cursor.md)
<!-- OMEN:SEE_ALSO:END -->
