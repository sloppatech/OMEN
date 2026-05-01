## border_active

**Syntax:**
```rs
pub fn border_active(&self) -> Style;
```

**Description:**
Returns a Style object configured with the active border color for UI elements.

**Returns:**
A Style instance with the foreground color set to the defined border active value.

**Example:**
```rs
let style = theme.border_active();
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
