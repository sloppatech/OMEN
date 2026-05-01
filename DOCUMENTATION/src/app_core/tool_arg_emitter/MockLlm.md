## MockLlm

**Syntax:**
```rs
struct MockLlm {
    content: String,
}
```

**Description:**
A struct used to mock an LLM response by storing a pre-defined string. It serves as a test helper for simulating tool argument emission scenarios without calling real external APIs.

**Parameters:**
- `content` — The simulated text output that the mock LLM will return.

**Example:**
```rs
let mock = MockLlm { content: "This is a fake response.".to_string() };
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepairReport](RepairReport.md)
- [ToolSchema](ToolSchema.md)
- [schema_map_by_tool_name](schema_map_by_tool_name.md)
- [validate_args_basic](validate_args_basic.md)
- [extract_first_json_object](extract_first_json_object.md)
- [repair_tool_call_args_if_needed](repair_tool_call_args_if_needed.md)
- [repair_calls_if_needed](repair_calls_if_needed.md)
- [list_models](list_models.md)
<!-- OMEN:SEE_ALSO:END -->
