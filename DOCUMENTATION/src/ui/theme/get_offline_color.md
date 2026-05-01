## get_offline_color

**Syntax:**
```rs
pub fn get_offline_color(&self) -> Color
```

**Description:**
Retrieves the color value configured for the offline status indicator in the current UI theme by parsing its string representation.

**Returns:**
The `Color` parsed from the offline status configuration string.

**Example:**
```rs
let theme = Theme::default();
let color = theme.get_offline_color();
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
