## UIMcpServer

**Syntax:**
```rs
pub struct UIMcpServer {
    pub name: String,
    pub status: String,
    pub tools: Vec<String>,
    pub error: Option<String>,
}
```

**Description:**
Represents the current state and metadata of an MCP server within the UI. Contains identification information, operational status, available tool lists, and any active error messages.

**Example:**
```rs
let server = UIMcpServer {
    name: "Default".to_string(),
    status: "Running".to_string(),
    tools: vec!["tool1".to_string()],
    error: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIState](UIState.md)
- [UIToolCallEntry](UIToolCallEntry.md)
- [UIToolCall](UIToolCall.md)
- [new](new.md)
- [sync_from_archon](sync_from_archon.md)
<!-- OMEN:SEE_ALSO:END -->
