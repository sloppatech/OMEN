## get_online_color

**Syntax:**
```rs
pub fn get_online_color(&self) -> Color
```

**Description:**
Returns the color parsed from the current online status string.

**Returns:**
A `Color` value representing the state of the online indicator.

**Example:**
```rs
let theme: Theme = load_theme();
let color: Color = theme.get_online_color();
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
