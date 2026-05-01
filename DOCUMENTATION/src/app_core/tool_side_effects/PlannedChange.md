## PlannedChange

**Syntax:**
```rs
struct PlannedChange {
    path: String,
}
```

**Description:**
Represents a pending modification operation tracked by the file or resource path for tool side effects handling.

**Example:**
```rs
let change = PlannedChange {
    path: "target/file.txt".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [after_tool_call](after_tool_call.md)
<!-- OMEN:SEE_ALSO:END -->
