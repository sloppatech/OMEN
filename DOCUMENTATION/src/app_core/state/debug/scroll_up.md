## scroll_up

**Syntax:**
```rs
scroll_up(amount: u16)
```

**Description:**
Manually adjusts the vertical scroll position upward by a specified amount, temporarily disabling auto-scrolling during the transition.

**Parameters:**
- `amount` — The number of units to move the scroll position up (must be greater than or equal to zero).

**Example:**
```rs
// Move the view up by 50 pixels
self.scroll_up(50);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [disable_autoscroll](disable_autoscroll.md)
- [DebugState](DebugState.md)
- [default](default.md)
- [new](new.md)
- [reset](reset.md)
- [enable_autoscroll](enable_autoscroll.md)
- [scroll_down](scroll_down.md)
- [cap_output](cap_output.md)
<!-- OMEN:SEE_ALSO:END -->
