## extract_first_json_object

**Syntax:**
```rs
fn extract_first_json_object(text: &str) -> Option<Value>
```

**Description:**
Extracts the first valid JSON object found within a given text string. It attempts to parse the entire trimmed string first; if that fails, it searches for the first '{' and last '}' characters to isolate and parse a potential substring.

**Parameters:**
- `text` — The input string to search for a JSON object.

**Returns:**
An `Option<Value>` containing the parsed JSON object if found, or `None` if no valid object exists in the text.

**Example:**
```rs
// Input: "Some prefix {\"key\": \"value\"} suffix"
// Returns: Some(Value::Object({ "key": String("value") }))
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepairReport](RepairReport.md)
- [ToolSchema](ToolSchema.md)
- [schema_map_by_tool_name](schema_map_by_tool_name.md)
- [validate_args_basic](validate_args_basic.md)
- [repair_tool_call_args_if_needed](repair_tool_call_args_if_needed.md)
- [repair_calls_if_needed](repair_calls_if_needed.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
<!-- OMEN:SEE_ALSO:END -->
