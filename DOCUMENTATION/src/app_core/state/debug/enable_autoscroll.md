## enable_autoscroll

**Syntax:**
```rs
enable_autoscroll(&mut self)
```

**Description:**
Activates automatic scrolling for the view component and resets the internal scroll position to maximum.

**Parameters:**
- `self` — Reference to the instance, allowing modification of its state variables (`autoscroll` and `scroll`).

**Returns:**
None

**Example:**
```rs
// Assuming 'widget' is an instance of the containing structure
widget.enable_autoscroll();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DebugState](DebugState.md)
- [default](default.md)
- [new](new.md)
- [reset](reset.md)
- [disable_autoscroll](disable_autoscroll.md)
- [scroll_up](scroll_up.md)
- [scroll_down](scroll_down.md)
- [cap_output](cap_output.md)
<!-- OMEN:SEE_ALSO:END -->
