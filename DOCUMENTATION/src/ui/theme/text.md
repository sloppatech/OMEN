## text

**Syntax:**
```rs
pub fn text(&self) -> Style
```

**Description:**
Creates a new Style object configured with the current foreground color from the theme.

**Returns:**
A Style instance containing the parsed foreground color for text rendering.

**Example:**
```rs
let style = theme.text();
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
