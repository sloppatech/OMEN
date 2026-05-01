## selfmod_plan_tool_schema

**Syntax:**
```rs
fn selfmod_plan_tool_schema(tool_schemas: &[Value]) -> Option<Value>
```

**Description:**
Searches a slice of tool schemas to locate the definition for the `selfmod_plan` function. Returns the complete schema value if found, or `None` otherwise.

**Parameters:**
- `tool_schemas` — A slice of JSON-like values (`Value`) representing available tool definitions.

**Returns:**
The full `Value` object containing the `selfmod_plan` schema if a matching entry exists; `None` if no such function is defined in the input slice.

**Example:**
```rs
// Assuming tool_schemas contains a list of functions including "selfmod_plan"
let result = selfmod_plan_tool_schema(&tool_schemas);

if let Some(schema) = result {
    // Process the found schema
} else {
    eprintln!("Self-modification plan tool not found.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MoaSelectionReport](MoaSelectionReport.md)
- [MoaCandidateOutcome](MoaCandidateOutcome.md)
- [Candidate](Candidate.md)
- [select_selfmod_plan_call](select_selfmod_plan_call.md)
- [moa_candidate_system_message](moa_candidate_system_message.md)
- [extract_tool_calls_from_chat_response](extract_tool_calls_from_chat_response.md)
- [estimate_change_size](estimate_change_size.md)
- [diff_delta_line_count](diff_delta_line_count.md)
<!-- OMEN:SEE_ALSO:END -->
