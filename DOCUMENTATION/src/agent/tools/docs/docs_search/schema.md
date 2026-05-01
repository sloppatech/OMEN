## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON schema object defining the parameters for the documentation search tool, including query requirements and optional scope and result limits.

**Parameters:**
None (instance method on `&self`).

**Example:**
```rs
let json_value = agent.schema();
// Returns: {"type":"object","properties":{"query":{...},"scope":{...},"max_results":{...}},"required":["query"]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsSearchTool](DocsSearchTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
