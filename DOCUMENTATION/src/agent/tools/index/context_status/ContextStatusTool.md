## ContextStatusTool

**Syntax:**
```rs
pub struct ContextStatusTool {
    tokens_used: Arc<AtomicUsize>,
}
```

**Description:**
Represents a tool that tracks the number of tokens consumed during context processing using an atomic counter. It provides thread-safe access to token usage statistics.

**Parameters:**
- `tokens_used` — An atomic reference-counted integer used to track the cumulative count of tokens processed by this tool instance.

**Example:**
```rs
let status_tool = ContextStatusTool {
    tokens_used: Arc::new(AtomicUsize::new(0)),
};
// Usage would involve incrementing tokens_used via load/store operations on the Arc
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
