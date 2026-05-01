## name

**Syntax:**
```rs
fn name(&self) -> &str;
```

**Description:**
Returns the canonical identifier string for the current tool instance. For this specific implementation, it provides the label used to identify the SCP list capability within the agent's registry.

**Parameters:**
None (Instance method).

**Example:**
```rs
// Minimal usage example
let tool = scp_list_tool(); // Assume initialization
if tool.name() == "scp_list" {
    println!("Identified as SCP List Tool");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScpListTool](ScpListTool.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
