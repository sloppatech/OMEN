## schema_map_by_tool_name

**Syntax:**
```rs
pub fn schema_map_by_tool_name(tool_schemas: &[Value]) -> std::collections::BTreeMap<String, ToolSchema>
```

**Description:**
Transforms a slice of JSON values containing tool definitions into an ordered map keyed by tool name. It extracts the function name, description, and parameters from each entry to construct `ToolSchema` structs.

**Parameters:**
- `tool_schemas` — A slice of `serde_json::Value` where each element represents a potential tool definition containing a "function" object.

**Returns:**
A `BTreeMap<String, ToolSchema>` mapping valid tool names to their corresponding schema details (description and parameters).

**Example:**
```rs
// Given input: [{"function": {"name": "search", "description": "Find items"}}]
let map = schema_map_by_tool_name(&[input_value]);
// Result contains one entry: "search" -> ToolSchema { description: "Find items", ... }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolSchema](ToolSchema.md)
- [RepairReport](RepairReport.md)
- [validate_args_basic](validate_args_basic.md)
- [extract_first_json_object](extract_first_json_object.md)
- [repair_tool_call_args_if_needed](repair_tool_call_args_if_needed.md)
- [repair_calls_if_needed](repair_calls_if_needed.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
<!-- OMEN:SEE_ALSO:END -->
