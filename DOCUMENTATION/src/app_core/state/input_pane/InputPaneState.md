## InputPaneState

**Syntax:**
```rs
pub struct InputPaneState {
    pub input_buffer: String,
    pub chat_scroll: u16,
    pub chat_cursor: usize,
    pub chat_selection: Option<(usize, usize)>,
    pub chat_auto_scroll: bool,
    pub history_text_cache: String,
    pub history_char_count: usize,
    pub history_message_ranges: Vec<(bool, usize, usize)>,
    pub history_dirty: bool,
}
```

**Description:**
Represents the complete state of the input and chat pane within the application. It tracks user input, selection cursors, scroll positions, and cached message history data for rendering efficiency.

**Parameters:**
- `input_buffer` — The current text content typed by the user in the active input field.
- `chat_scroll` — The vertical scroll offset for the chat display area (16-bit unsigned).
- `chat_cursor` — The position of the caret within the chat history or input context.
- `chat_selection` — Optional range of selected characters in the chat text, defined by start and end indices.
- `chat_auto_scroll` — Flag indicating whether the view should automatically scroll to the latest message on new input.
- `history_text_cache` — A cached string copy of the entire chat history for rapid rendering or manipulation.
- `history_char_count` — The total number of characters contained within the history cache.
- `history_message_ranges` — A vector defining byte offsets and flags (e.g., sender ownership) for individual messages in the cache.
- `history_dirty` — Boolean flag indicating whether the cached message data has been modified since the last render or sync.

**Returns:**
N/A (This symbol represents a struct definition, not a function).

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [clear_input](clear_input.md)
- [push_input](push_input.md)
- [pop_input](pop_input.md)
- [set_input](set_input.md)
- [ensure_history_cache](ensure_history_cache.md)
<!-- OMEN:SEE_ALSO:END -->
