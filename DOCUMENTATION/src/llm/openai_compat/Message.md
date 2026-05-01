## Message

**Syntax:**
```rs
pub struct Message {
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ApiToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}
```

**Description:**
Represents a single message in an LLM conversation, including the speaker's role and content. It supports optional fields for naming the sender and handling structured tool interactions.

**Parameters:**
- `role` — The role of the message sender (e.g., "user", "assistant").
- `content` — The text or data payload of the message.
- `name` — Optional name identifier for the message sender.
- `tool_calls` — Optional list of tool calls embedded within this message.
- `tool_call_id` — Optional unique identifier associated with a specific tool call.

**Example:**
```rs
let msg = Message {
    role: "user".to_string(),
    content: "What is the weather?".to_string(),
    name: None,
    tool_calls: None,
    tool_call_id: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
