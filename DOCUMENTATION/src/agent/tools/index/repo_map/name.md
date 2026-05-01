## name

**Syntax:**
```rs
fn name(&self) -> &str { "repo_map" }
```

**Description:**  
Returns the unique identifier string for this tool instance within the agent system.

**Returns:**
A static string slice containing the tool's registered name, permanently set to `"repo_map"`.

**Example:**
```rs
// Retrieve tool identification string
let identifier = repo_tool.name();
assert_eq!(identifier, "repo_map");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [RepoMapTool](RepoMapTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
