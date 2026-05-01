## new

**Syntax:**
```rs
pub fn new() -> Self
```

**Description:**
Creates a new instance of the tool state by delegating to the `Default` trait implementation. This is the standard constructor for initializing a fresh state object.

**Parameters:**
None

**Returns:**
A new instance of the type (Self) initialized with default values.

**Example:**
```rs
let tool_state = ToolState::new();
// Equivalent to: let tool_state = ToolState::default();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [ToolState](ToolState.md)
- [push_to_log](push_to_log.md)
- [begin_tool](begin_tool.md)
- [end_tool](end_tool.md)
<!-- OMEN:SEE_ALSO:END -->
