## new

**Syntax:**
```rs
pub fn new() -> Self;
```

**Description:**
Creates and returns a new instance of the struct using its default values. This is the standard constructor for initializing a fresh layout object.

**Parameters:**
None.

**Returns:**
An initialized `Self` (the struct type) containing default configuration.

**Example:**
```rs
let layout = PaneLayout::new();
// Layout is now ready with default settings
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [PaneLayoutState](PaneLayoutState.md)
- [from_config](from_config.md)
<!-- OMEN:SEE_ALSO:END -->
