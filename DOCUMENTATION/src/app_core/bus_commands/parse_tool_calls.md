## parse_tool_calls

**Syntax:**
```rs
fn parse_tool_calls(content: &Option<String>) -> Vec<crate::agent::tools::ToolCall>
```

**Description:**
Parses a JSON-formatted LLM response string to extract and normalize tool call definitions. It returns a vector of `ToolCall` objects containing the function name, parsed arguments, and unique ID, or an empty vector if the input is invalid or lacks the expected structure.

**Parameters:**
- `content` — An optional string reference containing the JSON payload from an LLM response (specifically looking for "choices" -> "message" -> "tool_calls").

**Returns:**
A `Vec<crate::agent::tools::ToolCall>` containing the extracted and normalized tool calls, or an empty vector if parsing fails.

**Example:**
```rs
// Input: JSON string from LLM response with tool usage
let json_str = r#"{
  "choices": [{
    "message": {
      "tool_calls": [{
        "id": "call_123",
        "function": {"name": "get_weather", "arguments": "{\"city\": \"London\"}"}
      }]
    }
  }]
}"#;

let result = parse_tool_calls(&Some(json_str.to_string()));
// result contains one ToolCall: { name: "get_weather", arguments: Value::Object({ "city": "London" }), id: "call_123" }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [tools](tools.md)
- [CommandBus](CommandBus.md)
- [execute_tool_call](execute_tool_call.md)
- [set_session](set_session.md)
<!-- OMEN:SEE_ALSO:END -->
