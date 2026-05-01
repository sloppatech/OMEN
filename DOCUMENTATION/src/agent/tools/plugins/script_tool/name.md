## name

**Syntax:**
```rs
pub fn name(&self) -> &str;
```

**Description:**
Returns the identifier or label associated with the script tool instance. This property provides access to the internal `name` field as a string slice.

**Parameters:**
None

**Example:**
```rs
let script_tool = ScriptTool::new("MyScript");
let tool_name: &str = script_tool.name();
println!("Running {}", tool_name);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScriptToolManifest](ScriptToolManifest.md)
- [ScriptTool](ScriptTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [load_script_tools](load_script_tools.md)
<!-- OMEN:SEE_ALSO:END -->
