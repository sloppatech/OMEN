## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns the JSON schema defining the parameters required by the codebase symbol search tool. This schema specifies validation rules, data types, and descriptions for input arguments like `name`, `kind`, `exact`, and `max_results`.

**Parameters:**
- *None (Method takes no arguments)*

**Returns:**
A `serde_json::Value` containing a JSON object that defines the expected input structure, including required fields (`name`) and optional filters.

**Example:**
```rs
// Usage in a tool definition context:
let schema_value = agent_tools.codebase_search_symbol.schema();
// Returns: {"type":"object","properties":{...},"required":["name"]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodebaseSearchSymbolTool](CodebaseSearchSymbolTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
