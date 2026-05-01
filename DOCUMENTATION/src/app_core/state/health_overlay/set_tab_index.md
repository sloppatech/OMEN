## set_tab_index

**Syntax:**
```rs
pub fn set_tab_index(&mut self, idx: usize)
```

**Description:**
Sets the active health overlay tab to a specific view and resets the scroll position. The function maps integer indices to `HealthTab` variants (Summary, Events, or Tools).

**Parameters:**
- `idx` — An integer indicating the desired tab: 1 for Events, 2 for Tools, or any other value (default) for Summary.

**Returns:**
This is a void method and does not return a value.

**Example:**
```rs
// Switch to the "Tools" view and reset scroll
health_overlay.set_tab_index(2);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HealthTab](HealthTab.md)
- [default](default.md)
- [HealthOverlayState](HealthOverlayState.md)
- [tab_index](tab_index.md)
<!-- OMEN:SEE_ALSO:END -->
