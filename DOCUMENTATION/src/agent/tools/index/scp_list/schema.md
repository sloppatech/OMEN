## schema

**Syntax:**
```rs
pub fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object defining the expected parameters for the SCP list tool. The schema specifies an optional output directory and a maximum entry limit.

**Parameters:**
- `output_dir` — (string) Directory containing SCP JSON files. Defaults to './SCP'.
- `max` — (integer) Maximum number of entries to list. Defaults to 50.

**Returns:**
A `serde_json::Value` representing the JSON schema structure with type "object", properties, and an empty required array.

**Example:**
```rs
// Returns: {"type":"object","properties":{"output_dir":{"type":"string","description":"Directory containing SCP JSON files. Defaults to './SCP'."},"max":{"type":"integer","description":"Max entries to list (default 50)."}},"required":[]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpListTool](ScpListTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
