## record_tool_result_exchange

**Syntax:**
```rs
pub fn record_tool_result_exchange(&mut self, result: String, tool_call: &ToolCall) -> Vec<Message>
```

**Description:**
Records an LLM tool invocation and its execution result into the session history as paired assistant and tool messages. It wraps the tool output in XML tags and applies any configured guards before returning the generated messages.

**Parameters:**
- `result` — The string content returned by the executed external tool.
- `tool_call` — Reference to the original ToolCall object containing the ID, name, and arguments used for this invocation.

**Returns:**
A vector of two Message objects: the first representing the assistant's tool request, and the second containing the tool's response.

**Example:**
```rs
// Assuming 'session' is an instance and 'tool_call' is a ToolCall object
let messages = session.record_tool_result_exchange(
    "Success".to_string(), 
    &my_tool_call
);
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
