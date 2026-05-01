## get_schemas

**Syntax:**
```rs
pub fn get_schemas(&self) -> Vec<serde_json::Value>
```

**Description:**
Retrieves the list of available schemas by delegating to the `schemas` module. It returns these schemas as a vector of JSON values for use by tools in the registry.

**Parameters:**
None (instance method).

**Returns:**
A `Vec<serde_json::Value>` containing all registered schema definitions.

**Example:**
```rs
// Retrieve and iterate over available schemas
let agent = Agent::new();
for schema in agent.get_schemas() {
    println!("Schema: {:?}", schema);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolRegistry](ToolRegistry.md)
- [new](new.md)
- [set_mcp_tools](set_mcp_tools.md)
- [current_mcp_version](current_mcp_version.md)
- [mcp_descriptions](mcp_descriptions.md)
- [call](call.md)
<!-- OMEN:SEE_ALSO:END -->
