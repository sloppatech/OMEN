## statusbar

**Syntax:**
```rs
pub fn statusbar(&self) -> Style
```

**Description:**
Creates and returns a `Style` object configured with the foreground and background colors parsed from the instance's status color fields. This style is used to render the application's status bar components.

**Parameters:**
None (Method on self).

**Returns:**
A `Style` struct initialized with default styling, overridden by the foreground (`fg`) and background (`bg`) colors derived from `status_fg` and `status_bg`.

**Example:**
```rs
// Retrieve the style for the status bar to apply it during rendering
let sbar_style = my_status_view.statusbar();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_color](parse_color.md)
- [ThemeKind](ThemeKind.md)
- [Theme](Theme.md)
- [load_from_dir](load_from_dir.md)
- [load](load.md)
- [corporate_amber](corporate_amber.md)
- [ibm_blue](ibm_blue.md)
- [get_bg](get_bg.md)
<!-- OMEN:SEE_ALSO:END -->
