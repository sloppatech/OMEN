## response_with_tool_calls

**Syntax:**
```rs
fn response_with_tool_calls(tool_calls: Vec<Value>) -> Value;
```

**Description:**
Constructs a mock JSON value representing an agent response containing tool calls. It wraps the provided vector of tool call data into a standard choices structure expected by LLM parsing logic.

**Parameters:**
- `tool_calls` — A vector of JSON values (`Value`) where each element represents a single tool invocation to be included in the response.

**Returns:**
A `Value` containing a JSON object with a "choices" array, which includes an inner message object populated with the provided `tool_calls`.

**Example:**
```rs
let result = response_with_tool_calls(vec![json!({"name": "get_weather"}), json!({"name": "calculate_sum"})]);
// Result: {"choices":[{"message":{"tool_calls":[{...},{...}]}}]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [new](new.md)
- [sampling_temperature](sampling_temperature.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_with_sampling](chat_complete_with_sampling.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
