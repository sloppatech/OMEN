[PROMPT INJECTION WARNING] Pattern detected: system_prompt



## repair_tool_call_args_if_needed

**Syntax:**
```rs
async fn repair_tool_call_args_if_needed(
    llm: &dyn LlmProvider,
    query: &str,
    tool_name: &str,
    tool_desc: &str,
    tool_schema: &Value,
    tool_args: &Value,
    errors: &[String],
) -> Result<Option<Value>, DomainError>
```

**Description:**
Invokes an LLM provider to generate a repaired JSON object for tool arguments based on validation errors and schema constraints. It constructs a system prompt enforcing strict JSON output rules and sends the query context to the model, returning the extracted valid JSON or `None` if no recovery is possible.

**Parameters:**
- `llm` — The LLM provider instance used to request argument repair.
- `query` — The original user query triggering the tool call.
- `tool_name` — The name of the tool requiring argument correction.
- `tool_desc` — A description of the tool's function.
- `tool_schema` — The JSON schema defining valid argument structures.
- `tool_args` — The current set of arguments that failed validation.
- `errors` — A slice of strings describing specific validation failures to address.

**Returns:**
`Result<Option<Value>, DomainError>` — On success, returns a `Value` containing the repaired JSON object if the LLM provides valid output, or `None` otherwise; on failure, returns a `DomainError`.

**Example:**
```rs
let result = repair_tool_call_args_if_needed(
    &llm_provider,
    "Open file 'data.txt'",
    "read_file",
    "Reads the content of a text file.",
    &schema_value,
    &args_value,
    &["file_path is absolute: 'C:/data.txt'"],
).await?;

if let Some(repaired_args) = result {
    println!("Repaired args: {}", repaired_args);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_first_json_object](extract_first_json_object.md)
- [chat_complete](chat_complete.md)
- [RepairReport](RepairReport.md)
- [ToolSchema](ToolSchema.md)
- [schema_map_by_tool_name](schema_map_by_tool_name.md)
- [validate_args_basic](validate_args_basic.md)
- [repair_calls_if_needed](repair_calls_if_needed.md)
- [MockLlm](MockLlm.md)
<!-- OMEN:SEE_ALSO:END -->
