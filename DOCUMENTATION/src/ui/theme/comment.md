## comment

**Syntax:**
```rs
pub fn comment(&self) -> Style
```

**Description:**
Returns a default style object with the foreground color set to the theme's comment syntax value.

**Returns:**
A `Style` configured for comment text rendering.

**Example:**
```rs
let comment_style = theme.comment();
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
