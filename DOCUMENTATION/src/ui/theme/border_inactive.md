## border_inactive

**Syntax:**
```rs
pub fn border_inactive(&self) -> Style
```

**Description:**
Returns a style configuration for inactive borders using default settings and the parsed foreground color from the theme.

**Returns:**
A `Style` object with the foreground color set to the inactive border value.

**Example:**
```rs
let active_style = theme.border_inactive();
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
