## description

**Syntax:**
```rs
pub fn description(&self) -> &str;
```

**Description:**
Returns the textual description of the MCP tool, or an empty string if no description is defined. This method provides safe access to the optional internal description field.

**Example:**
```rs
// Retrieve the tool's description, ensuring a non-panic result even if missing
let desc = my_tool.description();
if desc.is_empty() {
    println!("Tool has no specific description.");
} else {
    println!("Description: {}", desc);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTool](McpTool.md)
- [qualified_name](qualified_name.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
