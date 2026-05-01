## end_tool

**Syntax:**
```rs
pub fn end_tool(&mut self)
```

**Description:**
Clears the state of the currently executing tool by resetting internal tracking variables to None.

**Example:**
```rs
// Terminate the active tool session immediately
context.end_tool();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolState](ToolState.md)
- [default](default.md)
- [new](new.md)
- [push_to_log](push_to_log.md)
- [begin_tool](begin_tool.md)
<!-- OMEN:SEE_ALSO:END -->
