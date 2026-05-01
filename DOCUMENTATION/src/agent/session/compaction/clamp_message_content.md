## clamp_message_content

**Syntax:**
```rs
fn clamp_message_content(mut msg: Message) -> Message
```

**Description:**
Ensures a message's content does not exceed the context window limits by truncating it if necessary. It replaces excessive text with a truncated prefix and an explicit warning label.

**Parameters:**
- `msg` — The input `Message` to be checked and potentially modified.

**Returns:**
The resulting `Message`, containing either the original content or a truncated version capped at 24,000 characters.

**Example:**
```rs
// Assuming 'large_msg' has over 24,000 characters:
let safe_msg = clamp_message_content(large_msg);
// safe_msg.content will now end with "…\n\n[TRUNCATED: message exceeded 24000 chars]"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [record_file_read](record_file_read.md)
- [record_file_modified](record_file_modified.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
- [estimate_tokens](estimate_tokens.md)
- [estimate_message_tokens](estimate_message_tokens.md)
- [strip_context_boundary](strip_context_boundary.md)
- [render_context_boundary_block](render_context_boundary_block.md)
<!-- OMEN:SEE_ALSO:END -->
