## StructuredContextState

**Syntax:**
```rs
pub struct StructuredContextState {
    pub scp_hash: String,
    pub file_count: usize,
    pub representation: String,
    pub supplement_blocks: usize,
}
```

**Description:**
Represents the state of a structured context within the Archon module. It tracks the SCP identifier hash, total file count, textual representation data, and the number of associated supplement blocks for context management operations.

**Example:**
```rs
let ctx = StructuredContextState {
    scp_hash: String::from("SCP-8921"),
    file_count: 42,
    representation: "Active".to_string(),
    supplement_blocks: 3,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArchonState](ArchonState.md)
- [ToolRouterState](ToolRouterState.md)
- [McpServerInfo](McpServerInfo.md)
- [DocProgressState](DocProgressState.md)
- [DocSummaryState](DocSummaryState.md)
- [ToolCallEntry](ToolCallEntry.md)
- [new](new.md)
- [apply](apply.md)
<!-- OMEN:SEE_ALSO:END -->
