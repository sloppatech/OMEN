## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns the JSON Schema object defining the input parameters for the deep research tool, including topic requirements and optional overrides.

**Parameters:**
- None (this is a method taking only `&self` to access instance configuration).

**Returns:**
A `serde_json::Value` containing an object schema with:
- `topic`: A required string describing the research question.
- `max_sub_queries`: An optional integer to override the default sub-query count.
- `max_sources`: An optional integer to override the maximum number of sources to read.

**Example:**
```rs
// Usage in a tool registration or parameter extraction context
let schema_val = deep_research_tool.schema();
// Resulting JSON structure:
// {
//   "type": "object",
//   "properties": {
//     "topic": { "type": "string", "description": "The research topic..." },
//     "max_sub_queries": { "type": "integer", ... },
//     "max_sources": { "type": "integer", ... }
//   },
//   "required": ["topic"]
// }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [do_llm_complete](do_llm_complete.md)
- [research_llm_complete](research_llm_complete.md)
- [generate_sub_queries](generate_sub_queries.md)
- [summarize_source](summarize_source.md)
- [synthesize_report](synthesize_report.md)
- [DeepResearchTool](DeepResearchTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
