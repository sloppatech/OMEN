## disable_autoscroll

**Syntax:**
```rs
fn disable_autoscroll(&mut self)
```

**Description:**
Stops the automatic scrolling feature and resets the scroll position to zero if auto-scrolling was active.

**Parameters:**
None

**Returns:**
None

**Example:**
```rs
// Deactivates autoscroll and ensures the view is at the top.
state_manager.disable_autoscroll();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DebugState](DebugState.md)
- [default](default.md)
- [new](new.md)
- [reset](reset.md)
- [enable_autoscroll](enable_autoscroll.md)
- [scroll_up](scroll_up.md)
- [scroll_down](scroll_down.md)
- [cap_output](cap_output.md)
<!-- OMEN:SEE_ALSO:END -->
