## ibm_blue

**Syntax:**
```rs
pub fn ibm_blue() -> Self
```

**Description:**
Constructs a `Theme` instance configured with an IBM Blue color scheme, defining specific RGB values for backgrounds, foregrounds, borders, and syntax highlighting.

**Returns:**
A new `Self` (Theme) value populated with the default "IBM Blue" palette settings.

**Example:**
```rs
let theme = Theme::ibm_blue();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [border_active](border_active.md)
- [border_inactive](border_inactive.md)
- [user_msg_bg](user_msg_bg.md)
- [assistant_msg_bg](assistant_msg_bg.md)
- [ThemeKind](ThemeKind.md)
- [Theme](Theme.md)
- [parse_color](parse_color.md)
- [load_from_dir](load_from_dir.md)
<!-- OMEN:SEE_ALSO:END -->
