## scroll_down

**Syntax:**
```rs
scroll_down(amount: u16)
```

**Description:**
Manually adjusts the internal scroll position downwards by the specified amount, temporarily disabling any automatic scrolling behavior during the adjustment.

**Parameters:**
- `amount` — The vertical distance (in arbitrary units) by which to increase the current scroll offset.

**Returns:**
None

**Example:**
```rs
// Scrolls down 50 units, ensuring autoscroll is disabled first.
self.scroll_down(50);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [disable_autoscroll](disable_autoscroll.md)
- [DebugState](DebugState.md)
- [default](default.md)
- [new](new.md)
- [reset](reset.md)
- [enable_autoscroll](enable_autoscroll.md)
- [scroll_up](scroll_up.md)
- [cap_output](cap_output.md)
<!-- OMEN:SEE_ALSO:END -->
