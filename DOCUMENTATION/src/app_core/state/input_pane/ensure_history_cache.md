## ensure_history_cache

**Syntax:**
```rs
pub fn ensure_history_cache(&mut self, chat_history: &[Message]) { ... }
```

**Description:**
Reconstructs the cached chat transcript and associated metadata if the history has been marked as dirty. This process filters out system/tool messages and assistant protocol markers, normalizes whitespace in assistant responses, and calculates character offsets for message ranges within the combined text.

**Parameters:**
- `chat_history` — A slice of `Message` structs representing the current conversation log to be processed.

**Example:**
```rs
// Assuming `self.history_dirty` is true and chat_history contains mixed roles:
input_pane.ensure_history_cache(&new_messages);
// After call, self.history_text_cache holds the formatted string, 
// and self.history_message_ranges maps logical message blocks to character positions.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [clear_input](clear_input.md)
- [push_input](push_input.md)
- [pop_input](pop_input.md)
- [set_input](set_input.md)
<!-- OMEN:SEE_ALSO:END -->
