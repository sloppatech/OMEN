## history_content

**Syntax:**
```rs
history_content(const msg: &Message): String
```

**Description:**
Processes and standardizes a message's content based on its defined role. It trims whitespace for assistant messages and applies specialized stripping logic for user messages.

**Parameters:**
- `msg` — A reference to the Message structure containing both the sender's role and their raw content string.

**Returns:**
The sanitized or processed content of the message as a standard Rust String.

**Example:**
```rs
// Example call demonstrating content sanitization based on role
let user_message = Message { role: "user".to_string(), content: "  Hello world \n".to_string() };
history_content(&user_message) // Applies stripping logic for 'user' role

let assistant_message = Message { role: "assistant".to_string(), content: "\r\nContent to keep.\n".to_string() };
history_content(&assistant_message) // Trims surrounding whitespace/newlines
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [strip_legacy_injected_user_context](strip_legacy_injected_user_context.md)
- [HistoryRenderMessage](HistoryRenderMessage.md)
- [InputPaneState](InputPaneState.md)
- [default](default.md)
- [new](new.md)
- [invalidate_history_cache](invalidate_history_cache.md)
- [char_to_byte](char_to_byte.md)
- [clamp_cursor](clamp_cursor.md)
<!-- OMEN:SEE_ALSO:END -->
