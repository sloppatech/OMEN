## history\_render\_messages

**Syntax:**
```rs
fn history_render_messages(&self) -> &[HistoryRenderMessage]
```

**Description:**
Returns an immutable reference to the internal list of messages used for rendering the history pane. This getter provides direct access to the state slice.

**Parameters:**
- `self` — Reference to the instance containing the message history data.

**Returns:**
A constant slice (`&[HistoryRenderMessage]`) pointing to all currently stored renderable history messages.

**Example:**
```rs
// Assuming 'instance' is an initialized struct containing history data
let messages: &[HistoryRenderMessage] = instance.history_render_messages();
for message in messages {
    println!("Message type: {}", message);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HistoryRenderMessage](HistoryRenderMessage.md)
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [char_to_byte](char_to_byte.md)
- [clamp_cursor](clamp_cursor.md)
- [insert_at_cursor](insert_at_cursor.md)
<!-- OMEN:SEE_ALSO:END -->
