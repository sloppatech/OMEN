## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns a JSON Schema object describing the parameters required for reading file contents via the `read_file` tool. It defines the structure, types, and optional constraints for the path and line range arguments.

**Parameters:**
- None (method takes `&self`)

**Schema Properties:**
- `path` (string) — The absolute or relative path to the file to read (Required).
- `start_line` (integer, optional) — The first line number to read (1-indexed); defaults to 1.
- `end_line` (integer, optional) — The last line number to read inclusive (1-indexed); defaults to end of file.

**Returns:**
A `serde_json::Value` containing the schema definition with type "object", property definitions, and a list of required fields.

**Example:**
```rs
let value = tool.schema();
// Resulting JSON:
// {
//   "type": "object",
//   "properties": {
//     "path": {"type": "string", "description": "..."},
//     "start_line": {...},
//     "end_line": {...}
//   },
//   "required": ["path"]
// }
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileReadTool](FileReadTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
