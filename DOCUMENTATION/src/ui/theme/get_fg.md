## get_fg

**Syntax:**
```rs
pub fn get_fg(&self) -> Color
```

**Description:**
Retrieves and parses the foreground color defined within the theme instance.

**Returns:**
A `Color` value representing the resolved foreground configuration.

**Example:**
```rs
let fg_color = theme.get_fg();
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
