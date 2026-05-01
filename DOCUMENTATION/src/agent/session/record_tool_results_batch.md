## record_tool_results_batch

**Syntax:**
```rs
pub fn record_tool_results_batch(
    &mut self,
    exchanges: Vec<(ToolCall, String)>,
) -> Vec<Message>
```

**Description:**
Records a batch of tool execution results into the session history and returns the generated messages. This function creates an assistant message containing the original tool calls followed by individual "tool" role messages for each result.

**Parameters:**
- `exchanges` — A vector of tuples where each pair contains the executed `ToolCall` and its corresponding stringified result.

**Returns:**
A vector of `Message` objects representing the assistant's batch call and all subsequent tool response messages added to the history.

**Example:**
```rs
let exchanges = vec![
    (tool_call_1, "success: 42".to_string()),
    (tool_call_2, "error: timeout".to_string()),
];
let new_messages = session.record_tool_results_batch(exchanges);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [apply_tool_result_guards](apply_tool_result_guards.md)
- [cap_history](cap_history.md)
- [Session](Session.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
