## get_bg

**Syntax:**
```rs
pub fn get_bg(&self) -> Color
```

**Description:**
Retrieves the current background color of the theme by parsing the internal `bg` string representation. This method provides a `Color` struct for use in rendering operations.

**Parameters:**
- None

**Returns:**
A `Color` value representing the parsed background color defined within the theme.

**Example:**
```rs
let bg_color = my_theme.get_bg();
// Use bg_color to set canvas or widget backgrounds
canvas.fill(bg_color);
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
- [get_fg](get_fg.md)
<!-- OMEN:SEE_ALSO:END -->
