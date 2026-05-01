## McpServerInfo

**Syntax:**
```rs
pub struct McpServerInfo {
    pub name: String,
    pub status: String,
    pub tools: Vec<String>,
    pub error: Option<String>,
}
```

**Description:**
Represents the current state and configuration details of an MCP server instance within the application core. Includes identification, operational status, available tool definitions, and any active error states.

**Example:**
```rs
// Initialize a new server info record
let info = McpServerInfo {
    name: "Archon Server".to_string(),
    status: "running".to_string(),
    tools: vec!["read_file", "write_data".to_string()],
    error: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonState](ArchonState.md)
- [StructuredContextState](StructuredContextState.md)
- [ToolRouterState](ToolRouterState.md)
- [DocProgressState](DocProgressState.md)
- [DocSummaryState](DocSummaryState.md)
- [ToolCallEntry](ToolCallEntry.md)
- [new](new.md)
- [apply](apply.md)
<!-- OMEN:SEE_ALSO:END -->
