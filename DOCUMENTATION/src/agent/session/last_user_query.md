## last_user_query

**Syntax:**
```rs
pub fn last_user_query(&self) -> Option<String>
```

**Description:**
Retrieves the content of the most recent message sent by a user from the session history. If no user messages exist in the history, it returns `None`.

**Parameters:**
- None

**Returns:**
An optional string containing the text of the last user query, or `None` if the history is empty or contains only non-user messages.

**Example:**
```rs
// Assuming 'session' has a history with at least one user message:
match session.last_user_query() {
    Some(query) => println!("Last query was: {}", query),
    None => println!("No previous user queries found."),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Session](Session.md)
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [abort_generation](abort_generation.md)
<!-- OMEN:SEE_ALSO:END -->
