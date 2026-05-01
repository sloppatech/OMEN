## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value
```

**Description:**
Returns the JSON schema definition for the MCP tool. If no input schema is defined, it returns an empty object structure as a default.

**Parameters:**
- None

**Returns:**
`serde_json::Value`: A JSON value representing the tool's input schema (defaults to `{"type": "object", "properties": {}, "required": []}` if undefined).

**Example:**
```rs
let tool = MyTool::new();
if let Some(schema_val) = tool.schema().as_object() {
    println!("Properties: {:?}", schema_val.get("properties"));
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTool](McpTool.md)
- [qualified_name](qualified_name.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
