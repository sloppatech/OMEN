## begin_user_turn

**Syntax:**
```rs
pub fn begin_user_turn(&mut self, input: String) -> Message
```

**Description:**
Initializes a new turn for the user by resetting internal loop mitigation states and history trackers. It creates a `Message` object containing the provided input and appends it to the conversation history.

**Parameters:**
- `input` — The text string representing the current user's message or command.

**Returns:**
The created `Message` structure with the role set to "user" and content populated from the `input` parameter.

**Example:**
```rs
let new_msg = session.begin_user_turn("Analyze this data".to_string());
// Returns a Message struct ready for processing or further history operations.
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
