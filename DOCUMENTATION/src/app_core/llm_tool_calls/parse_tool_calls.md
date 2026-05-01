## parse_tool_calls

**Syntax:**
```rs
pub fn parse_tool_calls(content: &Option<String>) -> Vec<ToolCall>
```

**Description:**
Extracts and parses LLM tool call data from an optional JSON response string, returning a vector of structured `ToolCall` objects. It safely handles missing content or malformed JSON by returning an empty vector.

**Parameters:**
- `content` — An optional reference to the raw JSON string containing the LLM response payload (expected to follow OpenAI-compatible structure).

**Returns:**
A `Vec<ToolCall>` containing parsed tool invocations, or an empty vector if parsing fails at any stage.

**Example:**
```rs
// Minimal usage example: parse a valid tool call response
let json_str = r#"{"choices":[{"message":{"tool_calls":[{"id":"call_1","function":{"name":"get_weather","arguments":"{\"city\":\"NYC\"}"}}]}}]}"#;
let calls: Vec<ToolCall> = parse_tool_calls(&Some(json_str.to_string()));
```
