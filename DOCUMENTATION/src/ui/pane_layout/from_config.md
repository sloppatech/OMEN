## from_config

**Syntax:**
```rs
pub fn from_config(config: &crate::Config) -> Self
```

**Description:**
Constructs a new `PaneLayout` instance by initializing its visibility flags based on the corresponding settings in the provided configuration.

**Parameters:**
- `config` — A reference to the application's `Config`, containing user-defined UI preferences.

**Returns:**
A fully initialized `PaneLayout` struct with fields like `show_terminal`, `show_artifacts`, `show_tree`, `show_debug`, and `show_host` populated from `config.ui`.

**Example:**
```rs
let layout = PaneLayout::from_config(&app_config);
if !layout.show_terminal {
    println!("Terminal pane is hidden");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [PaneLayoutState](PaneLayoutState.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
