## ScriptTool

**Syntax:**
```rs
pub struct ScriptTool {
    name: String,
    description: String,
    command: String,
    schema: serde_json::Value,
}
```

**Description:**
Represents a tool configuration used by the agent to execute script-based commands with defined input schemas.

**Example:**
```rs
let tool = ScriptTool {
    name: "execute".into(),
    description: "Runs an external script.".into(),
    command: "./run.sh".into(),
    schema: serde_json::json!({}),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [ScriptToolManifest](ScriptToolManifest.md)
- [execute](execute.md)
- [load_script_tools](load_script_tools.md)
<!-- OMEN:SEE_ALSO:END -->
