## ApiToolCall

**Syntax:**
```rs
pub struct ApiToolCall {
    pub id: String,
    pub r#type: String,
    pub function: ApiFunction,
}
```

**Description:**
Represents a tool invocation request within the LLM API communication protocol. Used to define specific functions requested by the language model for execution.

**Parameters:**
- `id` — Unique identifier string for the call instance.
- `r#type` — Object type discriminator, typically "function".
- `function` — The ApiFunction definition details required for invocation.

**Example:**
```rs
let tool_call = ApiToolCall {
    id: "12345".to_string(),
    r#type: "function".to_string(),
    function: calculator_function,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ApiFunction](ApiFunction.md)
- [Message](Message.md)
<!-- OMEN:SEE_ALSO:END -->
