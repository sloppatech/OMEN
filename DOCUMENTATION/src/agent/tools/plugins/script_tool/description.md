## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a reference to the internal string field containing the tool's metadata description.

**Returns:**
A read-only string slice (`&str`) referencing the plugin's human-readable description text.

**Example:**
```rs
let desc = script_tool.description();
println!("Tool: {}", desc);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScriptToolManifest](ScriptToolManifest.md)
- [ScriptTool](ScriptTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
- [load_script_tools](load_script_tools.md)
<!-- OMEN:SEE_ALSO:END -->
