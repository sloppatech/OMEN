## menubar_bg

**Syntax:**
```rs
pub fn menubar_bg(&self) -> Style;
```

**Description:**
Returns a `Style` object configured with the foreground and background colors derived from the current menu settings. This style is used to define the visual appearance of the menubar.

**Parameters:**
- None

**Returns:**
A `Style` instance containing parsed foreground (`menu_fg`) and background (`menu_bg`) color values, initialized with default settings.

**Example:**
```rs
// Retrieve the configured style for the menubar
let menu_style = ui.menubar_bg();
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
