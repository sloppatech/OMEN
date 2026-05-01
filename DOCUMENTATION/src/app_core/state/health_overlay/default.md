## default

**Syntax:**
```rust
fn default() -> Self
```

**Description:**
Implements the `Default` trait for the `HealthOverlay` type by returning the `Summary` variant as the default state.

**Example:**
```rust
let overlay = HealthOverlay::default();
// overlay is now HealthOverlay::Summary
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HealthTab](HealthTab.md)
- [HealthOverlayState](HealthOverlayState.md)
- [tab_index](tab_index.md)
- [set_tab_index](set_tab_index.md)
<!-- OMEN:SEE_ALSO:END -->
