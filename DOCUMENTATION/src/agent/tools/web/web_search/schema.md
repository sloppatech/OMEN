## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object describing the parameters accepted by the web search tool. The schema defines required fields and optional configuration overrides for SearXNG.

**Parameters:**
- `&self` — The instance of the searcher calling this method.

**Returns:**
A `serde_json::Value` containing the JSON structure with `type`, `properties`, and `required` keys.

**Example:**
```rs
// Returns:
// {
//   "type": "object",
//   "properties": {
//     "query": { "type": "string" },
//     "max_results": { "type": "integer" }
//   },
//   "required": ["query"]
// }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearxngResponse](SearxngResponse.md)
- [SearxngResult](SearxngResult.md)
- [WebSearchTool](WebSearchTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
