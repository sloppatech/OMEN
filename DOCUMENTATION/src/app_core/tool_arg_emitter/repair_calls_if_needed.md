## repair_calls_if_needed

**Syntax:**
```rs
pub async fn repair_calls_if_needed(
    llm: &dyn LlmProvider,
    query: &str,
    tool_schemas: &[Value],
    calls: Vec<ToolCall>,
) -> Result<(Vec<ToolCall>, RepairReport), DomainError>
```

**Description:**
Validates input tool call arguments against provided schemas and attempts to automatically repair invalid parameters using an LLM. Returns the corrected list of calls along with a report on how many were modified.

**Parameters:**
- `llm` — The LLM provider instance used for argument validation and repair logic.
- `query` — The original user query context provided to the repair function.
- `tool_schemas` — Collection of JSON schemas defining valid arguments for each tool name.
- `calls` — The vector of initial ToolCall objects to be processed.

**Returns:**
A Result tuple containing the validated/modified vector of calls and a RepairReport, or a DomainError if repair logic fails.

**Example:**
```rs
let (repaired_calls, report) = 
    repair_calls_if_needed(llm, query, &schemas, calls).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepairReport](RepairReport.md)
- [schema_map_by_tool_name](schema_map_by_tool_name.md)
- [validate_args_basic](validate_args_basic.md)
- [repair_tool_call_args_if_needed](repair_tool_call_args_if_needed.md)
- [ToolSchema](ToolSchema.md)
- [extract_first_json_object](extract_first_json_object.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
<!-- OMEN:SEE_ALSO:END -->
