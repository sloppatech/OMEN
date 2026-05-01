## menu_label_active

**Syntax:**
```rs
pub fn menu_label_active(&self) -> Style
```

**Description:**
Returns a `Style` configuration for active menu labels, applying the specified highlight foreground and background colors with bold formatting.

**Parameters:**
- None

**Example:**
```rs
let style = my_menu.menu_label_active();
// Use 'style' to render text in the active state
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
