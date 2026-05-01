## record_assistant_message

**Syntax:**
```rs
pub fn record_assistant_message(&mut self, content: String) -> Message;
```

**Description:**
Creates a new message with the role "assistant" and stores it in the session history. The method automatically manages history capacity after insertion and returns the created message instance.

**Parameters:**
- `content` — The text content of the assistant's response to be recorded.

**Returns:**
A `Message` struct containing the newly created assistant message with role, content, and standard null fields for tools and names.

**Example:**
```rs
let session = &mut Session::new();
let msg = session.record_assistant_message("Hello! How can I help you?".into());
// msg is now added to session.history as an Assistant message
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cap_history](cap_history.md)
- [Session](Session.md)
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
