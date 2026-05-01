## tab_index

**Syntax:**
```rs
pub fn tab_index(&self) -> usize
```

**Description:**
Returns the integer index corresponding to the current `HealthTab` variant. This function is used to determine the active view's position within a tabbed interface.

**Parameters:**
None (instance method on `Self`).

**Returns:**
- `0` if the tab is `Summary`.
- `1` if the tab is `Events`.
- `2` if the tab is `Tools`.

**Example:**
```rs
let current_index = health_overlay.tab_index();
// If health_overlay.tab == HealthTab::Events, current_index will be 1.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HealthTab](HealthTab.md)
- [default](default.md)
- [HealthOverlayState](HealthOverlayState.md)
- [set_tab_index](set_tab_index.md)
<!-- OMEN:SEE_ALSO:END -->
