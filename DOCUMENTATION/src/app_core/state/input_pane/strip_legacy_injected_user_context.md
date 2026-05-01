## strip_legacy_injected_user_context

**Syntax:**
```rs
fn strip_legacy_injected_user_context(content: &str) -> String
```

**Description:**
Removes common, boilerplate prefixes injected into user content (such as "Relevant memory:" or "Relevant past context") to return a cleaner string. If no stripping occurs, the original content is returned.

**Parameters:**
- `content` — The input string potentially containing legacy context markers.

**Returns:**
A new `String` containing the cleaned version of the input content, or the original content if no prefixes were found and stripped.

**Example:**
```rs
let messy_content = "Relevant memory:\nSome data here.\n\nActual user text.";
let clean_text = strip_legacy_injected_user_context(messy_content); 
// clean_text is now "Actual user text."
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
