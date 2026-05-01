## ToolSchema

**Syntax:**
```rs
pub struct ToolSchema {
    pub description: String,
    pub parameters: Value,
}
```

**Description:**
Represents the schema definition for a tool argument emitter, encapsulating the tool's purpose and its expected input structure.

**Parameters:**
- `description` — A string containing a human-readable explanation of the tool's function.
- `parameters` — A `Value` object defining the data types and requirements for input arguments.

**Example:**
```rs
let schema = ToolSchema {
    description: "Summarizes text".to_string(),
    parameters: Value::Object(params),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepairReport](RepairReport.md)
- [schema_map_by_tool_name](schema_map_by_tool_name.md)
- [validate_args_basic](validate_args_basic.md)
- [extract_first_json_object](extract_first_json_object.md)
- [repair_tool_call_args_if_needed](repair_tool_call_args_if_needed.md)
- [repair_calls_if_needed](repair_calls_if_needed.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
<!-- OMEN:SEE_ALSO:END -->
