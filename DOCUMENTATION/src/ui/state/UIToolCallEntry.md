## UIToolCallEntry

**Syntax:**
```rs
pub struct UIToolCallEntry {
    pub name: String,
    pub status: String,
    pub elapsed_ms: Option<u64>,
}
```

**Description:**  
Represents a logged entry for UI tool calls containing identification details and performance metrics.

**Parameters:**
- `name` — Unique identifier of the called tool or operation
- `status` — Current state indicator (e.g., "success", "error")
- `elapsed_ms` — Optional duration in milliseconds since call initiation

**Example:**
```rs
let entry = UIToolCallEntry { 
    name: String::from("render"), 
    status: String::from("completed"), 
    elapsed_ms: Some(42) 
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIState](UIState.md)
- [UIMcpServer](UIMcpServer.md)
- [UIToolCall](UIToolCall.md)
- [new](new.md)
- [sync_from_archon](sync_from_archon.md)
<!-- OMEN:SEE_ALSO:END -->
