## validate_args_basic

**Syntax:**
```rs
pub fn validate_args_basic(schema: &Value, args: &Value) -> Vec<String>
```

**Description:**
Validates input arguments against a JSON schema definition to ensure they meet required structure and type constraints. Returns a collection of error messages if validation fails or an empty vector on success.

**Parameters:**
- `schema` — The expected structure configuration, including types and required fields.
- `args` — The actual data values to be checked against the schema.

**Returns:**
A vector of strings containing specific error descriptions for invalid arguments; empty if valid.

**Example:**
```rs
let errors = validate_args_basic(&schema, &input);
if !errors.is_empty() {
    eprintln!("Validation failed: {:?}", errors);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepairReport](RepairReport.md)
- [ToolSchema](ToolSchema.md)
- [schema_map_by_tool_name](schema_map_by_tool_name.md)
- [extract_first_json_object](extract_first_json_object.md)
- [repair_tool_call_args_if_needed](repair_tool_call_args_if_needed.md)
- [repair_calls_if_needed](repair_calls_if_needed.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
<!-- OMEN:SEE_ALSO:END -->
