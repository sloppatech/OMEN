## ScriptToolManifest

**Syntax:**
```rs
struct ScriptToolManifest {
    name: String,
    description: String,
    command: String,
    #[serde(default)]
    schema: serde_json::Value,
}
```

**Description:**
Represents the metadata and configuration for a script-based tool plugin. Used to describe available tools with their executable commands and input schemas.

**Parameters:**
- `name` — Unique identifier name of the tool
- `description` — Human-readable description explaining what the tool does
- `command` — The executable command or script path that runs when the tool is invoked
- `schema` — JSON schema defining expected input parameters (optional, defaults to empty)

**Returns:**
N/A (struct definition only)

**Example:**
```rs
let manifest = ScriptToolManifest {
    name: "calculator".to_string(),
    description: "Performs basic arithmetic operations".to_string(),
    command: "/usr/bin/calculator.py".to_string(),
    schema: serde_json::json!({}),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [ScriptTool](ScriptTool.md)
- [execute](execute.md)
- [load_script_tools](load_script_tools.md)
<!-- OMEN:SEE_ALSO:END -->
