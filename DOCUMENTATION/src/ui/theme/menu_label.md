## menu_label

**Syntax:**
```rs
pub fn menu_label(&self) -> Style
```

**Description:**
Returns a `Style` object configured with the foreground and background colors defined in this theme instance, specifically intended for rendering menu label elements.

**Returns:**
A `Style` instance where the foreground (`fg`) and background (`bg`) properties are set to parsed values of the theme's color settings.

**Example:**
```rs
// Retrieve styling configuration for a menu item
let style = theme.menu_label();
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
