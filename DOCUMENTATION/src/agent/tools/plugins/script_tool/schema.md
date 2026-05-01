## schema

**Syntax:**
```rs
fn schema(&self) -> serde_json::Value;
```

**Description:**
Returns a clone of the internal JSON value representing the tool's configuration or capability schema. This method provides read access to the schema without modifying the instance state.

**Returns:**
A `serde_json::Value` containing the cloned schema definition, which can be used for serialization or introspection.

**Example:**
```rs
let tool_schema = my_tool.schema();
println!("{:?}", tool_schema);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScriptToolManifest](ScriptToolManifest.md)
- [ScriptTool](ScriptTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [load_script_tools](load_script_tools.md)
<!-- OMEN:SEE_ALSO:END -->
