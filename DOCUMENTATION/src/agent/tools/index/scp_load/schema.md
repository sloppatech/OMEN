## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns the JSON schema defining the parameters for the SCP load tool. This schema describes optional inputs such as hash, path, output directory, and processing mode.

**Parameters:**
None (this is a method returning a value).

**Returns:**
A `serde_json::Value` object representing an OpenAPI-compatible JSON schema with properties for "hash", "path", "output_dir", and "mode".

**Example:**
```rs
let val = tool.schema();
// Returns: {"type": "object", "properties": {...}, "required": []}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpLoadTool](ScpLoadTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [render_scp_summary](render_scp_summary.md)
- [render_scp_as_prompt](render_scp_as_prompt.md)
<!-- OMEN:SEE_ALSO:END -->
