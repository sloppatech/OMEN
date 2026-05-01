## ApiFunction

**Syntax:**
```rs
pub struct ApiFunction {
    pub name: String,
    pub arguments: String,
}
```

**Description:**
Represents a function definition in the LLM Studio API. It encapsulates the function's identifier and its JSON schema description for tool calling.

**Parameters:**
- `name` — The string identifier of the function.
- `arguments` — A JSON-formatted string describing the function's parameters (schema).

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
<!-- OMEN:SEE_ALSO:END -->
