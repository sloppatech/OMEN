## tool_schemas_for_llm

**Syntax:**
```rs
pub fn tool_schemas_for_llm(&self) -> Vec<serde_json::Value>
```

**Description:**
Returns a filtered list of JSON schemas for available tools, excluding all tools if `force_text_only` is enabled. If an allowlist (`tool_schema_allowlist`) exists, the method filters the result to include only tools whose names are present in that list; otherwise, it returns all registered tool schemas.

**Parameters:**
None (reads state from `self`).

**Returns:**
A vector of JSON values representing the filtered tool function definitions. If no tools match the criteria or if text-only mode is forced, an empty vector is returned.

**Example:**
```rs
// Retrieve schemas for LLM usage; respects text-only flag and allowlists
let schemas = session.tool_schemas_for_llm();
if !schemas.is_empty() {
    println!("Available tools: {}", schemas.len());
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [Session](Session.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [abort_generation](abort_generation.md)
<!-- OMEN:SEE_ALSO:END -->
