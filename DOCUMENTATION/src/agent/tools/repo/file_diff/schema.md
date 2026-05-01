## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns a JSON schema object defining the expected input parameters for the file difference operation, including path, new content, and context lines.

**Parameters:**
- `path` — The location of the existing file to be compared.
- `new_content` — The proposed text content intended to replace or modify the current file.
- `context_lines` — The number of surrounding lines to include in the diff output (default is 3).

**Returns:**
A `serde_json::Value` containing a JSON object with "type", "properties", and "required" fields describing the schema structure.

**Example:**
```rs
let json_value = file_diff_tool.schema();
// Returns: {"type":"object","properties":{"path":{...},"new_content":{...},"context_lines":{...}},"required":["path","new_content"]}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileDiffTool](FileDiffTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [unified_diff_hunks](unified_diff_hunks.md)
- [Op](Op.md)
<!-- OMEN:SEE_ALSO:END -->
