## estimate_message_tokens

**Syntax:**
```rs
pub(super) fn estimate_message_tokens(msg: &Message) -> usize
```

**Description:**
Calculates an estimated token count for a given message by summing the overhead, content tokens, and optional metadata fields (name, tool calls, and tool call ID). This function is used to approximate the size of a message in terms of LLM input tokens.

**Parameters:**
- `msg` — A reference to the `Message` struct containing role, framing overhead, content, name, tool calls, and tool call ID.

**Returns:**
A `usize` representing the total estimated number of tokens for the provided message.

**Example:**
```rs
// Estimate token usage for a complex message with tool calls
let msg = Message {
    role: Role::User,
    content: "What is the weather?".to_string(),
    name: None,
    tool_calls: Some(vec![ToolCall { id: "123".to_string(), .. }]),
    tool_call_id: Some("123".to_string()),
};

let tokens = estimate_message_tokens(&msg);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [estimate_tokens](estimate_tokens.md)
- [record_file_read](record_file_read.md)
- [record_file_modified](record_file_modified.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
- [clamp_message_content](clamp_message_content.md)
- [strip_context_boundary](strip_context_boundary.md)
- [render_context_boundary_block](render_context_boundary_block.md)
<!-- OMEN:SEE_ALSO:END -->
