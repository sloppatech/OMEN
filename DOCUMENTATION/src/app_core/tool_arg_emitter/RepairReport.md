## RepairReport

**Syntax:**
```rs
pub struct RepairReport {
    pub repaired_count: usize,
}
```

**Description:**
Represents a report containing data regarding repair operations performed by the tool arg emitter.

**Example:**
```rs
let report = RepairReport {
    repaired_count: 5,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolSchema](ToolSchema.md)
- [schema_map_by_tool_name](schema_map_by_tool_name.md)
- [validate_args_basic](validate_args_basic.md)
- [extract_first_json_object](extract_first_json_object.md)
- [repair_tool_call_args_if_needed](repair_tool_call_args_if_needed.md)
- [repair_calls_if_needed](repair_calls_if_needed.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
<!-- OMEN:SEE_ALSO:END -->
