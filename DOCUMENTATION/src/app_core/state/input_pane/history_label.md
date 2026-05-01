## history_label

**Syntax:**
```rs
fn history_label(role: &str) -> String
```

**Description:**
Determines a standardized display label for a user role within chat history, applying specific formatting for the "assistant" role.

**Parameters:**
- `role` — The string identifier representing the user role (e.g., "user", "assistant").

**Returns:**
A `String` representing the formatted and capitalized label for the given role.

**Example:**
```rs
let assistant_label = history_label("assistant"); // Returns "OMEN"
let user_label = history_label("user");         // Returns "USER"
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
