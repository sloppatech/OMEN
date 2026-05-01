## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON schema definition describing the input parameters for the codebase indexing tool. It specifies optional fields for the root directory path and a force-rebuild flag.

**Parameters:**
- None (method takes `&self` to access internal state, but the returned schema describes external inputs).

**Example:**
```rs
let s = agent.schema();
// Returns: {"type":"object","properties":{"path":{...},"force":{...}},"required":[]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodebaseIndexTool](CodebaseIndexTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
