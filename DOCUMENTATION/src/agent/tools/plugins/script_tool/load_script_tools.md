## load_script_tools

**Syntax:**
```rs
fn load_script_tools(plugins_dir: &std::path::Path) -> Vec<Box<dyn Tool>>
```

**Description:**
Scans a specified directory for YAML files, parses their manifests to extract tool definitions, and returns a vector of initialized `ScriptTool` instances. It automatically handles missing or empty schema fields by providing a default object structure.

**Parameters:**
- `plugins_dir` — A path reference to the directory containing script plugin configuration files.

**Returns:**
A vector of boxed trait objects (`Vec<Box<dyn Tool>>`) representing the loaded tools; returns an empty vector if the directory cannot be read or contains no valid YAML manifests.

**Example:**
```rs
// Load all tool definitions from a local plugins folder
let tools: Vec<Box<dyn Tool>> = load_script_tools(&Path::new("./scripts"));
for tool in tools {
    println!("Loaded tool: {}", tool.name());
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScriptToolManifest](ScriptToolManifest.md)
- [ScriptTool](ScriptTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
