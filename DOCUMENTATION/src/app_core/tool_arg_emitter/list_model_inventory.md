## list_model_inventory

**Syntax:**
```rs
async fn list_model_inventory(&self) -> Result<Vec<LlmModelInfo>, DomainError>
```

**Description:**
Queries the available inventory of Large Language Model (LLM) configurations for tool argument processing.

**Returns:**
A `Result` containing a vector of `LlmModelInfo` objects on success, or a `DomainError` if retrieval fails.

**Example:**
```rs
// minimal usage example
let models = emitter.list_model_inventory().await?;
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
- [MockLlm](MockLlm.md)
<!-- OMEN:SEE_ALSO:END -->
