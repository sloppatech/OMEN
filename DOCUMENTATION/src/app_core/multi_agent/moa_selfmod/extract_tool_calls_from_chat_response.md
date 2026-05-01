## extract_tool_calls_from_chat_response

**Syntax:**
```rs
fn extract_tool_calls_from_chat_response(resp: &Value) -> Vec<ToolCall>
```

**Description:**
Extracts and converts tool call objects from a chat response JSON value into a vector of `ToolCall` instances. It handles parsing nested structures and normalizes function arguments to the application's `Value` type.

**Parameters:**
- `resp` — A reference to a `serde_json::Value` containing the LLM chat response.

**Returns:**
A vector of `ToolCall` objects extracted from the response, or an empty vector if no valid tool calls are found.

**Example:**
```rs
let json_response = serde_json::json!({
    "choices": [{
        "message": {
            "tool_calls": [
                {
                    "id": "call_123",
                    "function": {
                        "name": "get_weather",
                        "arguments": "{\"city\": \"London\"}"
                    }
                }
            ]
        }
    }]
});

let calls = extract_tool_calls_from_chat_response(&json_response);
// Result: Vec<ToolCall> containing one call for get_weather
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MoaSelectionReport](MoaSelectionReport.md)
- [MoaCandidateOutcome](MoaCandidateOutcome.md)
- [Candidate](Candidate.md)
- [select_selfmod_plan_call](select_selfmod_plan_call.md)
- [selfmod_plan_tool_schema](selfmod_plan_tool_schema.md)
- [moa_candidate_system_message](moa_candidate_system_message.md)
- [estimate_change_size](estimate_change_size.md)
- [diff_delta_line_count](diff_delta_line_count.md)
<!-- OMEN:SEE_ALSO:END -->
